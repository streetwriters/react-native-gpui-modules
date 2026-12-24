//! Pull to refresh: two fingers on a touchpad pull a list past its start, and a
//! disc comes down over it. It turns while the app refreshes.

use crate::native;
use gpui::{
    point, px, rgb, size, App, BorderStyle, Bounds, Corners, Edges, Hsla, PaintQuad, PathBuilder,
    Pixels, Rgba, Window,
};
use react_native_gpui::extensions::{
    invalidate_view, refresh_surface_layers, view_bounds, ComponentNode, DecorationArea,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// How far a pull has to go, and how far it can.
const THRESHOLD: f32 = 80.0;
const FURTHEST: f32 = 140.0;
const DISC: f32 = 40.0;
/// Where the disc rests, below the start of its way.
const TRAVEL: f32 = 64.0;
/// How fast the disc goes back, in points a second.
const FALL: f32 = 500.0;
/// How long after a pull the app has to say that it refreshes.
const ANSWER: Duration = Duration::from_secs(1);

#[derive(Default)]
struct Refresh {
    enabled: bool,
    /// What the app says.
    refreshing: bool,
    /// When a pull was completed that the app has not answered.
    asked: Option<Instant>,
    pull: f32,
    held: bool,
    offset: f32,
    tint: Option<u32>,
    background: Option<u32>,
    turning_since: Option<Instant>,
    ticked: Option<Instant>,
}

thread_local! {
    static LISTS: RefCell<HashMap<i32, Refresh>> = RefCell::default();
}

fn color(props: &Value, name: &str) -> Option<u32> {
    props.get(name).and_then(Value::as_i64).map(|it| it as u32)
}

impl Refresh {
    fn turning(&self) -> bool {
        self.refreshing || self.asked.is_some()
    }

    fn shown(&self) -> bool {
        self.pull > 0.0 || self.turning()
    }
}

pub fn update(node: &ComponentNode, cx: &mut App) {
    let props = &*node.props;
    let flag = |name: &str| props.get(name).and_then(Value::as_bool).unwrap_or(false);
    let changed = LISTS.with_borrow_mut(|lists| {
        if !flag("refresh") {
            return lists.remove(&node.tag).is_some_and(|it| it.shown());
        }
        let refresh = lists.entry(node.tag).or_default();
        refresh.enabled = true;
        refresh.offset = props
            .get("refreshOffset")
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as f32;
        refresh.tint = color(props, "refreshTint");
        refresh.background = color(props, "refreshBackground");
        let refreshing = flag("refreshing");
        if refresh.refreshing == refreshing {
            return false;
        }
        refresh.refreshing = refreshing;
        refresh.asked = None;
        if refreshing {
            refresh.pull = THRESHOLD;
            refresh.turning_since.get_or_insert_with(Instant::now);
        } else {
            refresh.turning_since = None;
        }
        true
    });
    if changed {
        redraw(node.tag, cx);
    }
}

pub fn remove(tag: i32) {
    LISTS.with_borrow_mut(|lists| lists.remove(&tag));
}

pub fn shown(tag: i32) -> bool {
    LISTS.with_borrow(|lists| lists.get(&tag).is_some_and(Refresh::shown))
}

fn redraw(tag: i32, cx: &mut App) {
    invalidate_view(tag);
    // The surface and its views may be in use here.
    cx.defer(move |cx| {
        if let Some((surface, _)) = view_bounds(tag, cx) {
            refresh_surface_layers(surface, cx);
        }
    });
}

pub fn pulled(tag: i32, distance: f32, cx: &mut App) {
    let pulled = LISTS.with_borrow_mut(|lists| {
        let refresh = lists.get_mut(&tag)?;
        if !refresh.enabled || refresh.turning() {
            return None;
        }
        refresh.held = true;
        refresh.pull = (refresh.pull + distance).min(FURTHEST);
        Some(())
    });
    if pulled.is_some() {
        redraw(tag, cx);
    }
}

pub fn released(tag: i32, cx: &mut App) {
    let released = LISTS.with_borrow_mut(|lists| {
        let refresh = lists.get_mut(&tag)?;
        if !std::mem::take(&mut refresh.held) {
            return None;
        }
        if refresh.pull >= THRESHOLD {
            refresh.pull = THRESHOLD;
            refresh.asked = Some(Instant::now());
            refresh.turning_since = refresh.asked;
            native::refresh(tag);
        }
        Some(())
    });
    if released.is_some() {
        redraw(tag, cx);
    }
}

/// Moves the discs on; whether any of them still moves.
pub fn frame() -> bool {
    let now = Instant::now();
    let moving: Vec<i32> = LISTS.with_borrow_mut(|lists| {
        lists
            .iter_mut()
            .filter_map(|(tag, refresh)| {
                let elapsed = refresh
                    .ticked
                    .replace(now)
                    .map_or(0.0, |at| (now - at).as_secs_f32().min(0.05));
                if refresh.asked.is_some_and(|at| now - at > ANSWER) {
                    refresh.asked = None;
                    refresh.turning_since = None;
                }
                if refresh.turning() {
                    return Some(*tag);
                }
                if refresh.held || refresh.pull <= 0.0 {
                    refresh.ticked = None;
                    return None;
                }
                refresh.pull = (refresh.pull - FALL * elapsed).max(0.0);
                Some(*tag)
            })
            .collect()
    });
    for tag in &moving {
        invalidate_view(*tag);
    }
    !moving.is_empty()
}

pub fn paint(tag: i32, area: &DecorationArea, window: &mut Window) {
    let Some((top, sweep, turn, tint, background)) = LISTS.with_borrow(|lists| {
        let refresh = lists.get(&tag).filter(|refresh| refresh.shown())?;
        let pulled = refresh.pull / THRESHOLD;
        let progress = pulled.clamp(0.0, 1.0);
        // Past the threshold the disc holds back.
        let way = progress + 0.25 * (pulled - 1.0).max(0.0);
        let turning = refresh.turning_since.map(|at| at.elapsed().as_secs_f32());
        Some((
            refresh.offset - DISC + way * (TRAVEL + DISC),
            0.8 * if turning.is_some() { 0.9 } else { progress },
            turning.unwrap_or(way * 0.5),
            refresh.tint,
            refresh.background,
        ))
    }) else {
        return;
    };
    let argb = |color: Option<u32>, otherwise: u32| -> Hsla {
        match color {
            Some(color) => {
                let mut opaque: Rgba = rgb(color & 0xff_ffff);
                opaque.a = (color >> 24) as f32 / 255.0;
                opaque.into()
            }
            None => rgb(otherwise).into(),
        }
    };
    let width = area.size().0;
    area.in_view_space(window, |window| {
        let left = (width - DISC) / 2.0;
        window.paint_quad(PaintQuad {
            bounds: Bounds::new(point(px(left), px(top)), size(px(DISC), px(DISC))),
            corner_radii: Corners::all(px(DISC / 2.0)),
            background: argb(background, 0xffffff).into(),
            border_widths: Edges::all(px(0.5)),
            border_color: gpui::black().opacity(0.15),
            border_style: BorderStyle::Solid,
        });
        if sweep <= 0.0 {
            return;
        }
        const RADIUS: f32 = 8.0;
        const PIECES: usize = 24;
        let on = |part: f32| -> gpui::Point<Pixels> {
            let angle = (turn + sweep * part) * std::f32::consts::TAU;
            point(
                px(left + DISC / 2.0 + RADIUS * angle.cos()),
                px(top + DISC / 2.0 + RADIUS * angle.sin()),
            )
        };
        let mut ring = PathBuilder::stroke(px(2.5));
        ring.move_to(on(0.0));
        for piece in 1..=PIECES {
            ring.line_to(on(piece as f32 / PIECES as f32));
        }
        if let Ok(ring) = ring.build() {
            window.paint_path(ring, argb(tint, 0x000000));
        }
    });
}
