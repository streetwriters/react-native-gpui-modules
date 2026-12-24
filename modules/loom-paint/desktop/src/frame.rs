//! The list of floats `LoomPaint` evaluates a drawing into, read into shapes.
//!
//! Reading stops at the first thing that is not well formed, and what came
//! before it is kept.

const HEADER: usize = 12;
const MAX_BLEED: f32 = 1024.0;
const MAX_STOPS: usize = 256;

pub type Rgba = [f32; 4];

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Shape(Box<Shape>),
    Group {
        alpha: f32,
        /// `x' = a x + c y + tx`, `y' = b x + d y + ty`, in that order.
        matrix: [f32; 6],
        ops: Vec<Op>,
    },
    /// Clips the rest of the group to a rounded rectangle.
    Clip {
        rect: [f32; 4],
        radii: [f32; 4],
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub geometry: Geometry,
    pub opacity: f32,
    pub blend: Blend,
    pub fill: Option<Paint>,
    pub stroke: Option<Stroke>,
    pub shadow: Option<Shadow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Normal,
    Plus,
    Screen,
    Multiply,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub width: f32,
    pub cap: Cap,
    pub join: Join,
    pub paint: Paint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Butt,
    Round,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    Miter,
    Round,
    Bevel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub sigma: f32,
    pub offset: [f32; 2],
    pub color: Rgba,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Geometry {
    /// `[x, y, w, h]`, and the radii from the top left corner on, clockwise.
    RoundRect {
        rect: [f32; 4],
        radii: [f32; 4],
    },
    Circle {
        center: [f32; 2],
        radius: f32,
    },
    Oval {
        rect: [f32; 4],
    },
    Line {
        from: [f32; 2],
        to: [f32; 2],
    },
    /// Angles in degrees, clockwise.
    Arc {
        center: [f32; 2],
        radius: f32,
        start: f32,
        sweep: f32,
        pie: bool,
    },
    Path {
        even_odd: bool,
        segments: Vec<Segment>,
    },
    Text(Text),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    Move([f32; 2]),
    Line([f32; 2]),
    Quad([f32; 2], [f32; 2]),
    Cubic([f32; 2], [f32; 2], [f32; 2]),
    Close,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    /// Where the text is held, on its baseline.
    pub at: [f32; 2],
    pub size: f32,
    pub weight: f32,
    pub align: Align,
    pub family: String,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    Solid(Rgba),
    Gradient { colors: Colors, stops: Vec<Stop> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Colors {
    Linear {
        from: [f32; 2],
        to: [f32; 2],
    },
    Radial {
        center: [f32; 2],
        radius: f32,
    },
    /// The start in degrees, clockwise from three o'clock.
    Sweep {
        center: [f32; 2],
        start: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub position: f32,
    pub color: Rgba,
}

/// One evaluated drawing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    /// How far it reaches past the view: top, right, bottom, left.
    pub bleed: [f32; 4],
    /// Behind the children, and in front of them.
    pub below: Vec<Op>,
    pub above: Vec<Op>,
}

impl Frame {
    pub fn read(values: &[f32]) -> Option<Self> {
        if values.len() < HEADER || values[0] != 1.0 {
            return None;
        }
        let total = values[6];
        if !(total >= HEADER as f32 && total <= values.len() as f32) {
            return None;
        }
        let total = total as usize;
        let above = values[5];
        let above = if above >= HEADER as f32 && above <= total as f32 {
            above as usize
        } else {
            total
        };
        let bleed = |side: usize| match values[side] {
            value if value > 0.0 => value.min(MAX_BLEED),
            _ => 0.0,
        };
        Some(Self {
            bleed: [bleed(1), bleed(2), bleed(3), bleed(4)],
            below: Reader(&values[HEADER..above]).ops(false),
            above: Reader(&values[above..total]).ops(false),
        })
    }
}

struct Reader<'a>(&'a [f32]);

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[f32; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }

    fn one(&mut self) -> Option<f32> {
        self.take::<1>().map(|[value]| value)
    }

    fn count(&mut self) -> Option<usize> {
        let value = self.one()?;
        (value >= 0.0 && value <= self.0.len() as f32).then_some(value as usize)
    }

    fn string(&mut self, length: usize) -> Option<String> {
        if length > self.0.len() {
            return None;
        }
        let (head, rest) = self.0.split_at(length);
        self.0 = rest;
        Some(
            head.iter()
                .filter_map(|code| char::from_u32(*code as u32))
                .collect(),
        )
    }

    fn ops(&mut self, in_group: bool) -> Vec<Op> {
        let mut ops = Vec::new();
        while let Some(code) = self.one() {
            let op = match code as i32 {
                10 => self.group(),
                11 if in_group => return ops,
                11 => continue,
                12 => match self.take::<8>() {
                    // Only a group ends a clip.
                    Some(_) if !in_group => continue,
                    Some([x, y, w, h, tl, tr, br, bl]) => Some(Op::Clip {
                        rect: [x, y, w, h],
                        radii: [tl, tr, br, bl],
                    }),
                    None => None,
                },
                code => self.shape(code).map(|shape| Op::Shape(Box::new(shape))),
            };
            match op {
                Some(op) => ops.push(op),
                None => {
                    self.0 = &[];
                }
            }
        }
        ops
    }

    fn group(&mut self) -> Option<Op> {
        let [alpha, matrix @ ..] = self.take::<7>()?;
        Some(Op::Group {
            alpha: clamp(alpha),
            matrix,
            ops: self.ops(true),
        })
    }

    fn shape(&mut self, code: i32) -> Option<Shape> {
        let geometry = self.geometry(code)?;
        let [opacity, blend] = self.take()?;
        let fill = self.paint()?;
        let width = self.one()?;
        let stroke = if width > 0.0 {
            let [cap, join] = self.take()?;
            self.paint()?.map(|paint| Stroke {
                width,
                cap: match cap as i32 {
                    1 => Cap::Round,
                    2 => Cap::Square,
                    _ => Cap::Butt,
                },
                join: match join as i32 {
                    1 => Join::Round,
                    2 => Join::Bevel,
                    _ => Join::Miter,
                },
                paint,
            })
        } else {
            None
        };
        let blur = self.one()?;
        let shadow = if blur > 0.0 {
            let [dx, dy, color @ ..] = self.take::<6>()?;
            Some(Shadow {
                sigma: (blur / 2.0).min(500.0),
                offset: [dx, dy],
                color: color.map(clamp),
            })
        } else {
            None
        };
        Some(Shape {
            fill: fill.filter(|_| !matches!(geometry, Geometry::Line { .. })),
            geometry,
            opacity: clamp(opacity),
            blend: match blend as i32 {
                1 => Blend::Plus,
                2 => Blend::Screen,
                3 => Blend::Multiply,
                _ => Blend::Normal,
            },
            stroke,
            shadow: shadow.filter(|shadow| shadow.color[3] > 0.0),
        })
    }

    fn geometry(&mut self, code: i32) -> Option<Geometry> {
        Some(match code {
            1 => {
                let [x, y, w, h, tl, tr, br, bl] = self.take()?;
                Geometry::RoundRect {
                    rect: [x, y, w, h],
                    radii: [tl, tr, br, bl],
                }
            }
            2 => {
                let [x, y, radius] = self.take()?;
                Geometry::Circle {
                    center: [x, y],
                    radius,
                }
            }
            3 => Geometry::Oval { rect: self.take()? },
            4 => {
                let [x1, y1, x2, y2] = self.take()?;
                Geometry::Line {
                    from: [x1, y1],
                    to: [x2, y2],
                }
            }
            5 => {
                let [x, y, radius, start, sweep, pie] = self.take()?;
                Geometry::Arc {
                    center: [x, y],
                    radius,
                    start,
                    sweep,
                    pie: pie != 0.0,
                }
            }
            6 => {
                let even_odd = self.one()? != 0.0;
                let count = self.count()?;
                let mut segments = Vec::with_capacity(count);
                for _ in 0..count {
                    segments.push(self.segment()?);
                }
                Geometry::Path { even_odd, segments }
            }
            7 => {
                let [x, y, size, weight, align] = self.take()?;
                let family = self.count()?;
                let family = self.string(family)?;
                let text = self.count()?;
                let text = self.string(text)?;
                Geometry::Text(Text {
                    at: [x, y],
                    size,
                    weight,
                    align: match align as i32 {
                        1 => Align::Center,
                        2 => Align::Right,
                        _ => Align::Left,
                    },
                    family,
                    text: text.replace(['\n', '\r'], " "),
                })
            }
            _ => return None,
        })
    }

    fn segment(&mut self) -> Option<Segment> {
        Some(match self.one()? as i32 {
            0 => Segment::Move(self.take()?),
            1 => Segment::Line(self.take()?),
            2 => Segment::Quad(self.take()?, self.take()?),
            3 => Segment::Cubic(self.take()?, self.take()?, self.take()?),
            4 => Segment::Close,
            _ => return None,
        })
    }

    /// The outer `None` is a list that ends or makes no sense, the inner one no
    /// paint.
    fn paint(&mut self) -> Option<Option<Paint>> {
        let colors = match self.one()? as i32 {
            0 => return Some(None),
            1 => return Some(Some(Paint::Solid(self.take::<4>()?.map(clamp)))),
            2 => Colors::Linear {
                from: self.take()?,
                to: self.take()?,
            },
            3 => Colors::Radial {
                center: self.take()?,
                radius: self.one()?,
            },
            4 => Colors::Sweep {
                center: self.take()?,
                start: self.one()?,
            },
            _ => return None,
        };
        let count = self.count()?;
        if count > MAX_STOPS {
            return None;
        }
        let mut stops = Vec::with_capacity(count);
        let mut last = 0f32;
        for _ in 0..count {
            let [position, color @ ..] = self.take::<5>()?;
            last = last.max(clamp(position));
            stops.push(Stop {
                position: last,
                color: color.map(clamp),
            });
        }
        Some(match (stops.len(), colors) {
            (0, _) => None,
            (1, _) => Some(Paint::Solid(stops[0].color)),
            (_, Colors::Radial { radius, .. }) if !(radius > 0.0) => None,
            _ => Some(Paint::Gradient { colors, stops }),
        })
    }
}

fn clamp(value: f32) -> f32 {
    if value > 0.0 {
        value.min(1.0)
    } else {
        0.0
    }
}

impl Geometry {
    /// The shape as a path; `None` for text and for a shape with no size.
    pub fn outline(&self) -> Option<Vec<Segment>> {
        let mut path = Vec::new();
        match self {
            Geometry::RoundRect {
                rect: [x, y, w, h],
                radii,
            } => {
                if !(*w > 0.0 && *h > 0.0) {
                    return None;
                }
                let [tl, tr, br, bl] = fit_radii(*radii, *w, *h);
                path.push(Segment::Move([x + tl, *y]));
                path.push(Segment::Line([x + w - tr, *y]));
                arc(&mut path, [x + w - tr, y + tr], [tr, tr], 270.0, 90.0);
                path.push(Segment::Line([x + w, y + h - br]));
                arc(&mut path, [x + w - br, y + h - br], [br, br], 0.0, 90.0);
                path.push(Segment::Line([x + bl, y + h]));
                arc(&mut path, [x + bl, y + h - bl], [bl, bl], 90.0, 90.0);
                path.push(Segment::Line([*x, y + tl]));
                arc(&mut path, [x + tl, y + tl], [tl, tl], 180.0, 90.0);
                path.push(Segment::Close);
            }
            Geometry::Circle { center, radius } => {
                if !(*radius > 0.0) {
                    return None;
                }
                ellipse(&mut path, *center, [*radius, *radius]);
            }
            Geometry::Oval { rect: [x, y, w, h] } => {
                if !(*w > 0.0 && *h > 0.0) {
                    return None;
                }
                ellipse(&mut path, [x + w / 2.0, y + h / 2.0], [w / 2.0, h / 2.0]);
            }
            Geometry::Line { from, to } => {
                path.push(Segment::Move(*from));
                path.push(Segment::Line(*to));
            }
            Geometry::Arc {
                center,
                radius,
                start,
                sweep,
                pie,
            } => {
                if !(*radius > 0.0) || !sweep.is_finite() || !start.is_finite() {
                    return None;
                }
                if sweep.abs() >= 360.0 {
                    ellipse(&mut path, *center, [*radius, *radius]);
                    return Some(path);
                }
                let (sin, cos) = start.to_radians().sin_cos();
                let first = [center[0] + radius * cos, center[1] + radius * sin];
                if *pie {
                    path.push(Segment::Move(*center));
                    path.push(Segment::Line(first));
                } else {
                    path.push(Segment::Move(first));
                }
                arc(&mut path, *center, [*radius, *radius], *start, *sweep);
                if *pie {
                    path.push(Segment::Close);
                }
            }
            Geometry::Path { segments, .. } => return Some(segments.clone()),
            Geometry::Text(_) => return None,
        }
        Some(path)
    }
}

/// Radii that are too large for a side are all made smaller by one factor.
pub fn fit_radii(radii: [f32; 4], w: f32, h: f32) -> [f32; 4] {
    let [tl, tr, br, bl] = radii.map(|radius| radius.max(0.0));
    let mut factor = 1f32;
    for (sum, side) in [(tl + tr, w), (tr + br, h), (br + bl, w), (bl + tl, h)] {
        if sum > side {
            factor = factor.min(side / sum);
        }
    }
    [tl, tr, br, bl].map(|radius| radius * factor)
}

fn ellipse(path: &mut Vec<Segment>, center: [f32; 2], radii: [f32; 2]) {
    path.push(Segment::Move([center[0] + radii[0], center[1]]));
    arc(path, center, radii, 0.0, 360.0);
    path.push(Segment::Close);
}

/// Adds an arc that begins at the path's current point.
fn arc(path: &mut Vec<Segment>, center: [f32; 2], radii: [f32; 2], start: f32, sweep: f32) {
    if radii[0] <= 0.0 || radii[1] <= 0.0 || sweep == 0.0 {
        return;
    }
    let pieces = (sweep.abs() / 90.0).ceil().max(1.0) as usize;
    let step = sweep.to_radians() / pieces as f32;
    let reach = 4.0 / 3.0 * (step / 4.0).tan();
    let on = |angle: f32, along: f32| {
        let (sin, cos) = angle.sin_cos();
        [
            center[0] + radii[0] * (cos - along * sin),
            center[1] + radii[1] * (sin + along * cos),
        ]
    };
    for piece in 0..pieces {
        let from = start.to_radians() + step * piece as f32;
        let to = from + step;
        path.push(Segment::Cubic(on(from, reach), on(to, -reach), on(to, 0.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(ops: &[f32]) -> Vec<f32> {
        let total = (HEADER + ops.len()) as f32;
        let mut values = vec![
            1.0, 4.0, 0.0, -2.0, 9000.0, total, total, 12.0, 12.0, 0.0, 0.0, 1.0,
        ];
        values.extend(ops);
        values
    }

    #[test]
    fn a_group_holds_its_shapes_and_clips() {
        let read = Frame::read(&frame(&[
            10.0, 0.5, 1.0, 0.0, 0.0, 1.0, 7.0, 8.0, // a group
            12.0, 0.0, 0.0, 10.0, 10.0, 2.0, 2.0, 2.0, 2.0, // a clip
            2.0, 5.0, 5.0, 3.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0,  // a circle
            11.0, //
            4.0, 0.0, 0.0, 9.0, 9.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, // a line,
            2.0, 1.0, 2.0, 1.0, 0.0, 0.0, 0.0, 1.0, 8.0, 1.0, 2.0, 0.0, 0.0, 0.0, 0.5,
        ]))
        .unwrap();
        assert_eq!(read.bleed, [4.0, 0.0, 0.0, 1024.0]);
        assert!(read.above.is_empty());
        let [Op::Group { alpha, ops, .. }, Op::Shape(line)] = &read.below[..] else {
            panic!("{:?}", read.below);
        };
        assert_eq!(*alpha, 0.5);
        assert!(matches!(ops[..], [Op::Clip { .. }, Op::Shape(_)]));
        assert_eq!(line.fill, None);
        assert_eq!(line.blend, Blend::Plus);
        assert_eq!(line.stroke.as_ref().unwrap().join, Join::Bevel);
        assert_eq!(line.shadow.unwrap().sigma, 4.0);
    }

    #[test]
    fn reading_stops_at_a_list_that_ends_early() {
        let read = Frame::read(&frame(&[
            2.0, 5.0, 5.0, 3.0, 1.0, 0.0, 0.0, 0.0, 0.0, // a circle
            2.0, 5.0, 5.0,
        ]))
        .unwrap();
        assert_eq!(read.below.len(), 1);
        assert_eq!(Frame::read(&[2.0; 20]), None);
    }

    #[test]
    fn an_arc_ends_where_its_sweep_does() {
        let path = Geometry::Arc {
            center: [10.0, 10.0],
            radius: 5.0,
            start: 0.0,
            sweep: 180.0,
            pie: false,
        }
        .outline()
        .unwrap();
        let Some(Segment::Cubic(_, _, end)) = path.last() else {
            panic!("{path:?}");
        };
        assert!((end[0] - 5.0).abs() < 1e-3 && (end[1] - 10.0).abs() < 1e-3);
    }
}
