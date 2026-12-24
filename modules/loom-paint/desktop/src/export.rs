//! Renders a frame into an image file. A frame has no window to be drawn in, so
//! it is written as an SVG document and rasterised the way gpui rasterises one.

use crate::frame::{
    fit_radii, Align, Blend, Cap, Colors, Frame, Geometry, Join, Op, Paint, Rgba, Segment, Shape,
    Stop, Text,
};
use gpui::{DevicePixels, SvgRenderer, SvgSize};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU32, Ordering};

const MAX_PIXELS: f64 = 64.0 * 1024.0 * 1024.0;
/// What gpui rasterises at most, on either side.
const MAX_SIDE: f64 = 8192.0;

pub struct Request {
    pub frame: Vec<f32>,
    pub width: f64,
    pub height: f64,
    pub scale: f64,
    pub jpeg: bool,
    pub quality: f64,
}

/// The file's URI, or why there is none.
pub fn render(request: &Request, renderer: &SvgRenderer) -> Result<String, String> {
    let frame = Frame::read(&request.frame).ok_or("invalid frame")?;
    let scale = if request.scale > 0.0 && request.scale.is_finite() {
        request.scale
    } else {
        1.0
    };
    let [top, right, bottom, left] = frame.bleed.map(f64::from);
    let (width, height) = (request.width + left + right, request.height + top + bottom);
    let (w, h) = ((width * scale).round(), (height * scale).round());
    if !(w >= 1.0 && h >= 1.0 && w <= MAX_SIDE && h <= MAX_SIDE && w * h <= MAX_PIXELS) {
        return Err(format!("invalid image size {w}x{h}"));
    }
    let mut document = Document::default();
    if request.jpeg {
        let _ = write!(
            document.body,
            "<rect x=\"{}\" y=\"{}\" width=\"{width}\" height=\"{height}\" fill=\"#fff\"/>",
            -left, -top
        );
    }
    document.ops(&frame.below);
    document.ops(&frame.above);
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"{} {} {width} {height}\"><defs>{}</defs>{}</svg>",
        -left, -top, document.defs, document.body
    );
    let parsed = renderer
        .parse_svg(svg.as_bytes())
        .map_err(|error| error.to_string())?;
    let size = gpui::size(DevicePixels(w as i32), DevicePixels(h as i32));
    let image = renderer
        .render_parsed(&parsed, SvgSize::ExactSize(size))
        .map_err(|error| error.to_string())?;
    let pixels = image.as_bytes(0).ok_or("nothing was drawn")?;
    write_file(pixels, w as u32, h as u32, request)
}

fn write_file(bgra: &[u8], w: u32, h: u32, request: &Request) -> Result<String, String> {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let path = std::env::temp_dir().join(format!(
        "loom-paint-{}-{}.{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
        if request.jpeg { "jpg" } else { "png" }
    ));
    let file = std::fs::File::create(&path).map_err(|error| error.to_string())?;
    let mut file = std::io::BufWriter::new(file);
    let encoded = if request.jpeg {
        let rgb: Vec<u8> = bgra
            .chunks_exact(4)
            .flat_map(|pixel| [pixel[2], pixel[1], pixel[0]])
            .collect();
        let quality = (request.quality.clamp(0.0, 1.0) * 100.0).round().max(1.0) as u8;
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut file, quality).encode(
            &rgb,
            w,
            h,
            image::ExtendedColorType::Rgb8,
        )
    } else {
        let rgba: Vec<u8> = bgra
            .chunks_exact(4)
            .flat_map(|pixel| [pixel[2], pixel[1], pixel[0], pixel[3]])
            .collect();
        image::ImageEncoder::write_image(
            image::codecs::png::PngEncoder::new(&mut file),
            &rgba,
            w,
            h,
            image::ExtendedColorType::Rgba8,
        )
    };
    encoded.map_err(|error| error.to_string())?;
    std::io::Write::flush(&mut file).map_err(|error| error.to_string())?;
    Ok(file_uri(&path.to_string_lossy()))
}

fn file_uri(path: &str) -> String {
    let mut uri = String::from("file://");
    let path = path.replace('\\', "/");
    if !path.starts_with('/') {
        uri.push('/');
    }
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b':' | b'-' | b'.' | b'_' | b'~' => {
                uri.push(byte as char)
            }
            _ => {
                let _ = write!(uri, "%{byte:02X}");
            }
        }
    }
    uri
}

#[derive(Default)]
struct Document {
    defs: String,
    body: String,
    ids: usize,
}

impl Document {
    fn id(&mut self) -> usize {
        self.ids += 1;
        self.ids
    }

    fn ops(&mut self, ops: &[Op]) {
        for (index, op) in ops.iter().enumerate() {
            match op {
                Op::Shape(shape) => self.shape(shape),
                Op::Group { alpha, matrix, ops } => {
                    let [a, b, c, d, tx, ty] = matrix;
                    let _ = write!(
                        self.body,
                        "<g opacity=\"{alpha}\" transform=\"matrix({a} {b} {c} {d} {tx} {ty})\">"
                    );
                    self.ops(ops);
                    self.body.push_str("</g>");
                }
                Op::Clip { rect, radii } => {
                    let id = self.id();
                    let clip = Geometry::RoundRect {
                        rect: *rect,
                        radii: fit_radii(*radii, rect[2], rect[3]),
                    };
                    let _ = write!(
                        self.defs,
                        "<clipPath id=\"c{id}\"><path d=\"{}\"/></clipPath>",
                        path_data(&clip.outline().unwrap_or_default())
                    );
                    let _ = write!(self.body, "<g clip-path=\"url(#c{id})\">");
                    self.ops(&ops[index + 1..]);
                    self.body.push_str("</g>");
                    return;
                }
            }
        }
    }

    fn shape(&mut self, shape: &Shape) {
        if shape.fill.is_none() && shape.stroke.is_none() {
            return;
        }
        // SVG has no blend mode that adds; the nearest one is screen.
        let blend = match shape.blend {
            Blend::Normal => "normal",
            Blend::Plus | Blend::Screen => "screen",
            Blend::Multiply => "multiply",
        };
        let _ = write!(
            self.body,
            "<g opacity=\"{}\" style=\"mix-blend-mode:{blend}\">",
            shape.opacity
        );
        let area = area_of(shape);
        if let Some(shadow) = shape.shadow {
            let id = self.id();
            let reach = shadow.sigma * 3.0 + 1.0;
            let [x, y, w, h] = area;
            let _ = write!(
                self.defs,
                "<filter id=\"f{id}\" filterUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" \
                 width=\"{}\" height=\"{}\" color-interpolation-filters=\"sRGB\">\
                 <feGaussianBlur stdDeviation=\"{}\"/></filter>",
                x - reach,
                y - reach,
                w + reach * 2.0,
                h + reach * 2.0,
                shadow.sigma
            );
            let [dx, dy] = shadow.offset;
            let _ = write!(
                self.body,
                "<g transform=\"translate({dx} {dy})\"><g filter=\"url(#f{id})\">"
            );
            let color = Paint::Solid(shadow.color);
            self.piece(shape, shape.fill.is_none(), &color, area);
            self.body.push_str("</g></g>");
        }
        if let Some(fill) = &shape.fill {
            self.piece(shape, false, fill, area);
        }
        if let Some(stroke) = &shape.stroke {
            self.piece(shape, true, &stroke.paint, area);
        }
        self.body.push_str("</g>");
    }

    /// The shape's fill or its stroke, in `paint`.
    fn piece(&mut self, shape: &Shape, stroked: bool, paint: &Paint, area: [f32; 4]) {
        if let Paint::Gradient {
            colors: Colors::Sweep { center, start },
            stops,
        } = paint
        {
            // SVG has no sweep: wedges of it show through the shape.
            let id = self.id();
            let outer = std::mem::take(&mut self.body);
            self.element(shape, stroked, "#fff", 1.0);
            let mask = std::mem::replace(&mut self.body, outer);
            let [x, y, w, h] = area;
            let _ = write!(
                self.defs,
                "<mask id=\"m{id}\" maskUnits=\"userSpaceOnUse\" x=\"{x}\" y=\"{y}\" \
                 width=\"{w}\" height=\"{h}\">{mask}</mask>"
            );
            let _ = write!(self.body, "<g mask=\"url(#m{id})\">");
            self.wedges(*center, *start, stops, area);
            self.body.push_str("</g>");
            return;
        }
        let (color, alpha) = match paint {
            Paint::Solid([r, g, b, a]) => (rgb([*r, *g, *b, *a]), *a),
            Paint::Gradient { colors, stops } => {
                let id = self.id();
                let units = "gradientUnits=\"userSpaceOnUse\"";
                let (open, close) = match colors {
                    Colors::Radial {
                        center: [x, y],
                        radius,
                    } => (
                        format!(
                            "<radialGradient id=\"g{id}\" {units} cx=\"{x}\" cy=\"{y}\" r=\"{radius}\">"
                        ),
                        "</radialGradient>",
                    ),
                    Colors::Linear {
                        from: [x1, y1],
                        to: [x2, y2],
                    } => (
                        format!(
                            "<linearGradient id=\"g{id}\" {units} x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\">"
                        ),
                        "</linearGradient>",
                    ),
                    Colors::Sweep { .. } => return,
                };
                self.defs.push_str(&open);
                for Stop { position, color } in stops {
                    let _ = write!(
                        self.defs,
                        "<stop offset=\"{position}\" stop-color=\"{}\" stop-opacity=\"{}\"/>",
                        rgb(*color),
                        color[3]
                    );
                }
                self.defs.push_str(close);
                (format!("url(#g{id})"), 1.0)
            }
        };
        self.element(shape, stroked, &color, alpha);
    }

    fn element(&mut self, shape: &Shape, stroked: bool, color: &str, alpha: f32) {
        let style = match shape.stroke.as_ref().filter(|_| stroked) {
            Some(stroke) => format!(
                "fill=\"none\" stroke=\"{color}\" stroke-opacity=\"{alpha}\" \
                 stroke-width=\"{}\" stroke-linecap=\"{}\" stroke-linejoin=\"{}\"",
                stroke.width,
                match stroke.cap {
                    Cap::Butt => "butt",
                    Cap::Round => "round",
                    Cap::Square => "square",
                },
                match stroke.join {
                    Join::Miter => "miter",
                    Join::Round => "round",
                    Join::Bevel => "bevel",
                }
            ),
            None => format!("fill=\"{color}\" fill-opacity=\"{alpha}\""),
        };
        if let Geometry::Text(text) = &shape.geometry {
            self.text(text, &style);
            return;
        }
        let rule = match shape.geometry {
            Geometry::Path { even_odd: true, .. } => "evenodd",
            _ => "nonzero",
        };
        if let Some(outline) = shape.geometry.outline() {
            let _ = write!(
                self.body,
                "<path d=\"{}\" fill-rule=\"{rule}\" {style}/>",
                path_data(&outline)
            );
        }
    }

    fn text(&mut self, text: &Text, style: &str) {
        let anchor = match text.align {
            Align::Left => "start",
            Align::Center => "middle",
            Align::Right => "end",
        };
        let family = if text.family.is_empty() {
            "sans-serif"
        } else {
            &text.family
        };
        let _ = write!(
            self.body,
            "<text x=\"{}\" y=\"{}\" font-size=\"{}\" font-weight=\"{}\" text-anchor=\"{anchor}\" \
             font-family=\"{}\" xml:space=\"preserve\" {style}>{}</text>",
            text.at[0],
            text.at[1],
            text.size,
            text.weight.clamp(1.0, 1000.0).round(),
            escape(family),
            escape(&text.text)
        );
    }

    fn wedges(&mut self, center: [f32; 2], start: f32, stops: &[Stop], area: [f32; 4]) {
        const COUNT: usize = 360;
        let [x, y, w, h] = area;
        let radius = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)]
            .iter()
            .map(|(x, y)| (x - center[0]).hypot(y - center[1]))
            .fold(1.0, f32::max)
            * 1.01;
        let turn = 360.0 / COUNT as f32;
        for index in 0..COUNT {
            let color = color_at(stops, (index as f32 + 0.5) / COUNT as f32);
            // Each reaches a little under the next, so no seam shows.
            let wedge = Geometry::Arc {
                center,
                radius,
                start: start + turn * index as f32,
                sweep: turn * if index + 1 == COUNT { 1.0 } else { 1.5 },
                pie: true,
            };
            let _ = write!(
                self.body,
                "<path d=\"{}\" fill=\"{}\" fill-opacity=\"{}\"/>",
                path_data(&wedge.outline().unwrap_or_default()),
                rgb(color),
                color[3]
            );
        }
    }
}

fn color_at(stops: &[Stop], position: f32) -> Rgba {
    let next = stops.iter().position(|stop| stop.position >= position);
    match next {
        Some(0) => stops[0].color,
        None => stops[stops.len() - 1].color,
        Some(next) => {
            let (from, to) = (stops[next - 1], stops[next]);
            let along =
                (position - from.position) / (to.position - from.position).max(f32::EPSILON);
            std::array::from_fn(|k| from.color[k] + (to.color[k] - from.color[k]) * along)
        }
    }
}

/// `[x, y, w, h]` around everything the shape draws but its shadow.
fn area_of(shape: &Shape) -> [f32; 4] {
    let (mut low, mut high) = ([f32::MAX; 2], [f32::MIN; 2]);
    let mut add = |[x, y]: [f32; 2]| {
        low = [low[0].min(x), low[1].min(y)];
        high = [high[0].max(x), high[1].max(y)];
    };
    if let Geometry::Text(text) = &shape.geometry {
        let reach = text.size * text.text.chars().count() as f32 * 1.5;
        add([text.at[0] - reach, text.at[1] - text.size * 1.5]);
        add([text.at[0] + reach, text.at[1] + text.size]);
    }
    for segment in shape.geometry.outline().unwrap_or_default() {
        match segment {
            Segment::Move(to) | Segment::Line(to) => add(to),
            Segment::Quad(a, to) => {
                add(a);
                add(to);
            }
            Segment::Cubic(a, b, to) => {
                add(a);
                add(b);
                add(to);
            }
            Segment::Close => {}
        }
    }
    if low[0] > high[0] {
        return [0.0; 4];
    }
    // A mitred corner reaches four half widths out at most.
    let grow = shape.stroke.as_ref().map_or(0.0, |it| it.width * 2.0) + 1.0;
    [
        low[0] - grow,
        low[1] - grow,
        high[0] - low[0] + grow * 2.0,
        high[1] - low[1] + grow * 2.0,
    ]
}

fn path_data(segments: &[Segment]) -> String {
    let mut data = String::new();
    for segment in segments {
        let _ = match segment {
            Segment::Move([x, y]) => write!(data, "M{x} {y}"),
            Segment::Line([x, y]) => write!(data, "L{x} {y}"),
            Segment::Quad([a, b], [x, y]) => write!(data, "Q{a} {b} {x} {y}"),
            Segment::Cubic([a, b], [c, d], [x, y]) => write!(data, "C{a} {b} {c} {d} {x} {y}"),
            Segment::Close => write!(data, "Z"),
        };
    }
    data
}

fn rgb([r, g, b, _]: Rgba) -> String {
    let byte = |value: f32| (value * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(r), byte(g), byte(b))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sweep_takes_the_colour_between_two_stops() {
        let stops = [
            Stop {
                position: 0.0,
                color: [0.0, 0.0, 0.0, 1.0],
            },
            Stop {
                position: 0.5,
                color: [1.0, 0.0, 0.0, 1.0],
            },
        ];
        assert_eq!(color_at(&stops, 0.25), [0.5, 0.0, 0.0, 1.0]);
        assert_eq!(color_at(&stops, 0.9), [1.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn a_file_uri_is_encoded() {
        assert_eq!(file_uri("/tmp/a b.png"), "file:///tmp/a%20b.png");
        assert_eq!(file_uri("C:\\Temp\\a.png"), "file:///C:/Temp/a.png");
    }
}
