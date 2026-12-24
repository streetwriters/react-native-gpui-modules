//! Draws the shapes of a frame with gpui.

use crate::frame::{
    fit_radii, Align, Blend, Cap, Colors, Geometry, Join, Op, Paint, Rgba, Segment, Shape, Stop,
    Stroke, Text,
};
use gpui::{
    point, px, size, App, BlendMode, BorderStyle, Bounds, ClipMask, Corners, Edges, FillOptions,
    FillRule, Font, FontWeight, Gradient, GradientShape, GradientStop, GroupEffect, Hsla,
    PaintQuad, PathBuilder, PathStyle, Pixels, StrokeOptions, TextAlign, TextRun,
    TransformationMatrix, Window,
};
use lyon::path::{LineCap, LineJoin};

/// Draws `ops` in the current space, whose unit is a point of the view.
pub fn draw(ops: &[Op], window: &mut Window, cx: &mut App) {
    for (index, op) in ops.iter().enumerate() {
        match op {
            Op::Shape(shape) => draw_shape(shape, window, cx),
            Op::Group { alpha, matrix, ops } => {
                if *alpha <= 0.0 {
                    continue;
                }
                let [a, b, c, d, tx, ty] = *matrix;
                let matrix = TransformationMatrix {
                    rotation_scale: [[a, c], [b, d]],
                    translation: [tx, ty],
                };
                window.with_transformation(matrix, |window| {
                    window.with_effect_group(*alpha, |window| draw(ops, window, cx))
                });
            }
            Op::Clip { rect, radii } => {
                let bounds = bounds_of(*rect);
                let mask = ClipMask {
                    bounds,
                    rounded_bounds: bounds,
                    corner_radii: corners(fit_radii(*radii, rect[2], rect[3])),
                };
                window.with_clip_mask(Some(mask), |window| draw(&ops[index + 1..], window, cx));
                return;
            }
        }
    }
}

fn draw_shape(shape: &Shape, window: &mut Window, cx: &mut App) {
    let casts = shape.fill.is_some() || shape.stroke.is_some();
    if !casts || shape.opacity <= 0.0 {
        return;
    }
    let shadow = shape.shadow;
    let pieces = usize::from(shadow.is_some())
        + usize::from(shape.fill.is_some())
        + usize::from(shape.stroke.is_some());
    let blend = match shape.blend {
        Blend::Normal => BlendMode::Normal,
        Blend::Plus => BlendMode::PlusLighter,
        Blend::Screen => BlendMode::Screen,
        Blend::Multiply => BlendMode::Multiply,
    };
    // Pieces that lie over each other fade and blend as one.
    let grouped = blend != BlendMode::Normal || (pieces > 1 && shape.opacity < 1.0);
    let (group, alpha) = if grouped {
        (shape.opacity, 1.0)
    } else {
        (1.0, shape.opacity)
    };
    window.with_blended_group(group, GroupEffect::None, blend, |window| {
        if let Some(shadow) = shadow {
            let effect = GroupEffect::Blur {
                sigma: shadow.sigma * device_scale(window),
            };
            let mut color = shadow.color;
            color[3] *= alpha;
            window.with_group_effect(1.0, effect, |window| {
                let moved = TransformationMatrix {
                    rotation_scale: [[1.0, 0.0], [0.0, 1.0]],
                    translation: shadow.offset,
                };
                window.with_transformation(moved, |window| match (&shape.fill, &shape.stroke) {
                    (None, Some(stroke)) => draw_stroke(&shape.geometry, stroke, color, window),
                    _ => draw_fill(&shape.geometry, color, window, cx),
                });
            });
        }
        if let Some(fill) = &shape.fill {
            with_paint(fill, alpha, window, |color, window| {
                draw_fill(&shape.geometry, color, window, cx)
            });
        }
        if let Some(stroke) = &shape.stroke {
            with_paint(&stroke.paint, alpha, window, |color, window| {
                draw_stroke(&shape.geometry, stroke, color, window)
            });
        }
    });
}

/// How many device pixels a unit of the current space is.
fn device_scale(window: &Window) -> f32 {
    let [[a, b], [c, d]] = window.transformation().rotation_scale;
    (a * d - b * c).abs().sqrt() * window.scale_factor()
}

/// Runs `paint` with the colour to use, in a group that a gradient then colours.
fn with_paint(
    paint: &Paint,
    alpha: f32,
    window: &mut Window,
    draw: impl FnOnce(Rgba, &mut Window),
) {
    let faded = |[r, g, b, a]: Rgba| [r, g, b, a * alpha];
    match paint {
        Paint::Solid(color) => draw(faded(*color), window),
        Paint::Gradient { stops, .. } if !window.paints_effect_groups() => {
            draw(faded(stops[0].color), window)
        }
        Paint::Gradient { colors, stops } => {
            let shape = match *colors {
                Colors::Linear { from, to } => GradientShape::Linear { from, to },
                Colors::Radial { center, radius } => GradientShape::Radial { center, radius },
                Colors::Sweep { center, start } => GradientShape::Sweep {
                    center,
                    start: start.to_radians(),
                },
            };
            let gradient = Gradient {
                shape,
                stops: stops
                    .iter()
                    .map(|Stop { position, color }| GradientStop {
                        position: *position,
                        color: faded(*color),
                    })
                    .collect(),
            };
            window.with_gradient(gradient, point(px(0.0), px(0.0)), |window| {
                draw([1.0; 4], window)
            });
        }
    }
}

fn hsla([r, g, b, a]: Rgba) -> Hsla {
    gpui::Rgba { r, g, b, a }.into()
}

fn bounds_of([x, y, w, h]: [f32; 4]) -> Bounds<Pixels> {
    Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
}

fn corners([tl, tr, br, bl]: [f32; 4]) -> Corners<Pixels> {
    Corners {
        top_left: px(tl),
        top_right: px(tr),
        bottom_right: px(br),
        bottom_left: px(bl),
    }
}

/// The shape as a rounded rectangle, which gpui draws without a path.
fn as_quad(geometry: &Geometry) -> Option<([f32; 4], [f32; 4])> {
    match *geometry {
        Geometry::RoundRect { rect, radii } => {
            (rect[2] > 0.0 && rect[3] > 0.0).then(|| (rect, fit_radii(radii, rect[2], rect[3])))
        }
        Geometry::Circle {
            center: [x, y],
            radius,
        } => (radius > 0.0).then_some((
            [x - radius, y - radius, radius * 2.0, radius * 2.0],
            [radius; 4],
        )),
        _ => None,
    }
}

fn draw_fill(geometry: &Geometry, color: Rgba, window: &mut Window, cx: &mut App) {
    if let Geometry::Text(text) = geometry {
        draw_text(text, color, window, cx);
        return;
    }
    if let Some((rect, radii)) = as_quad(geometry) {
        window.paint_quad(PaintQuad {
            bounds: bounds_of(rect),
            corner_radii: corners(radii),
            background: hsla(color).into(),
            border_widths: Edges::default(),
            border_color: gpui::transparent_black(),
            border_style: BorderStyle::Solid,
        });
        return;
    }
    let rule = match geometry {
        Geometry::Path { even_odd: true, .. } => FillRule::EvenOdd,
        _ => FillRule::NonZero,
    };
    let options = FillOptions::default()
        .with_fill_rule(rule)
        .with_tolerance(tolerance(window));
    draw_path(geometry, PathStyle::Fill(options), color, window);
}

fn draw_stroke(geometry: &Geometry, stroke: &Stroke, color: Rgba, window: &mut Window) {
    let half = stroke.width / 2.0;
    if let Some(([x, y, w, h], radii)) = as_quad(geometry) {
        let rounded = radii.iter().all(|radius| *radius >= half);
        let sharp = radii == [0.0; 4] && stroke.join == Join::Miter;
        if rounded || sharp {
            window.paint_quad(PaintQuad {
                bounds: bounds_of([x - half, y - half, w + stroke.width, h + stroke.width]),
                corner_radii: corners(if sharp {
                    radii
                } else {
                    radii.map(|radius| radius + half)
                }),
                background: gpui::transparent_black().into(),
                border_widths: Edges::all(px(stroke.width)),
                border_color: hsla(color),
                border_style: BorderStyle::Solid,
            });
            return;
        }
    }
    let cap = match stroke.cap {
        Cap::Butt => LineCap::Butt,
        Cap::Round => LineCap::Round,
        Cap::Square => LineCap::Square,
    };
    let options = StrokeOptions::default()
        .with_line_width(stroke.width)
        .with_line_cap(cap)
        .with_line_join(match stroke.join {
            Join::Miter => LineJoin::Miter,
            Join::Round => LineJoin::Round,
            Join::Bevel => LineJoin::Bevel,
        })
        .with_tolerance(tolerance(window));
    draw_path(geometry, PathStyle::Stroke(options), color, window);
}

/// A fifth of a device pixel, in the current space.
fn tolerance(window: &Window) -> f32 {
    (0.2 / device_scale(window).max(0.01)).clamp(0.005, 1.0)
}

fn draw_path(geometry: &Geometry, style: PathStyle, color: Rgba, window: &mut Window) {
    let Some(segments) = geometry.outline() else {
        return;
    };
    let mut builder = PathBuilder::default().with_style(style);
    let at = |[x, y]: [f32; 2]| point(px(x), px(y));
    for segment in segments {
        match segment {
            Segment::Move(to) => builder.move_to(at(to)),
            Segment::Line(to) => builder.line_to(at(to)),
            Segment::Quad(control, to) => builder.curve_to(at(to), at(control)),
            Segment::Cubic(a, b, to) => builder.cubic_bezier_to(at(to), at(a), at(b)),
            Segment::Close => builder.close(),
        }
    }
    match builder.build() {
        Ok(path) => window.paint_path(path, hsla(color)),
        Err(error) => log::debug!("[loom-paint] a path could not be drawn: {error}"),
    }
}

fn draw_text(text: &Text, color: Rgba, window: &mut Window, cx: &mut App) {
    if text.text.is_empty() || !(text.size > 0.0) {
        return;
    }
    let mut font: Font = window.text_style().font();
    if !text.family.is_empty() {
        font.family = text.family.clone().into();
    }
    font.weight = FontWeight(text.weight.clamp(1.0, 1000.0));
    let run = TextRun {
        len: text.text.len(),
        font,
        color: hsla(color),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line =
        window
            .text_system()
            .shape_line(text.text.clone().into(), px(text.size), &[run], None);
    let [x, baseline] = text.at;
    let width = f32::from(line.width);
    let left = match text.align {
        Align::Left => x,
        Align::Center => x - width / 2.0,
        Align::Right => x - width,
    };
    // A line as high as its glyphs has its baseline their ascent below its top.
    let origin = point(px(left), px(baseline) - line.ascent);
    let height = line.ascent + line.descent;
    if let Err(error) = line.paint(origin, height, TextAlign::Left, None, window, cx) {
        log::debug!("[loom-paint] a text could not be drawn: {error}");
    }
}
