//! `<ViewTransition>` of `@react-native-loom/transitions`: a name on both sides of
//! an update moves from its old place to its new one, a new name fades in and an
//! old one fades out where it was.

mod easing;

use gpui::{AnyElement, App, Window};
use react_native_gpui::extensions::{
    hold_view, on_main_thread, place_view, refresh_surface_layers, register_surface_layer,
    view_bounds, HeldView, Placement, SurfaceLayer,
};
use rn_gpui_sys::ffi::RectF;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[repr(C)]
struct RawEntry {
    name: *const u8,
    name_length: usize,
    tag: i32,
    duration: f64,
    delay: f64,
    easing: [f64; 4],
}

type Step = extern "C" fn(u64, *const RawEntry, usize);

unsafe extern "C" {
    fn rn_gpui_loom_transitions_install(capture: Step, animate: Step, drop: extern "C" fn(u64));
}

#[derive(Clone, Copy, Debug)]
struct Timing {
    duration: f64,
    delay: f64,
    easing: [f64; 4],
}

impl Timing {
    /// How far along, and whether that is the end.
    fn at(&self, elapsed: Duration) -> (f32, bool) {
        let elapsed = elapsed.as_secs_f64() - self.delay;
        let progress = if self.duration > 0.0 {
            elapsed / self.duration
        } else if elapsed >= 0.0 {
            1.0
        } else {
            0.0
        };
        (easing::ease(self.easing, progress) as f32, progress >= 1.0)
    }
}

struct Entry {
    name: String,
    tag: i32,
    timing: Timing,
}

/// # Safety
/// `entries` points at `count` entries whose names are UTF-8 of their length.
unsafe fn entries_of(entries: *const RawEntry, count: usize) -> Vec<Entry> {
    if count == 0 {
        return Vec::new();
    }
    unsafe { std::slice::from_raw_parts(entries, count) }
        .iter()
        .map(|entry| Entry {
            name: if entry.name_length == 0 {
                String::new()
            } else {
                let name = unsafe { std::slice::from_raw_parts(entry.name, entry.name_length) };
                String::from_utf8_lossy(name).into_owned()
            },
            tag: entry.tag,
            timing: Timing {
                duration: entry.duration,
                delay: entry.delay,
                easing: entry.easing,
            },
        })
        .collect()
}

struct Old {
    name: String,
    view: HeldView,
    timing: Timing,
}

/// A mounted view on its way to where it is.
struct Moving {
    tag: i32,
    surface_id: i32,
    from: Placement,
    timing: Timing,
    started: Instant,
}

/// A view React removed, on its way out.
struct Leaving {
    view: HeldView,
    to: RectF,
    timing: Timing,
    started: Instant,
}

#[derive(Default)]
struct State {
    captured: HashMap<u64, Vec<Old>>,
    moving: Vec<Moving>,
    leaving: Vec<Leaving>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

// The three steps run on Loom's mount thread. The main thread gets them in order
// with the batch they surround: what is captured is still mounted, and what is
// animated has just been.

extern "C" fn capture(id: u64, entries: *const RawEntry, count: usize) {
    // SAFETY: the C++ side passes entries that live for this call.
    let entries = unsafe { entries_of(entries, count) };
    on_main_thread(move |cx| {
        let old: Vec<Old> = entries
            .into_iter()
            .filter_map(|entry| {
                let view = hold_view(entry.tag, cx)?;
                (view.bounds.w > 0.0 && view.bounds.h > 0.0).then_some(Old {
                    name: entry.name,
                    view,
                    timing: entry.timing,
                })
            })
            .collect();
        STATE.with_borrow_mut(|state| state.captured.insert(id, old));
    });
}

extern "C" fn drop_captured(id: u64) {
    on_main_thread(move |_| {
        let _old = STATE.with_borrow_mut(|state| state.captured.remove(&id));
    });
}

extern "C" fn animate(id: u64, entries: *const RawEntry, count: usize) {
    // SAFETY: as in `capture`.
    let entries = unsafe { entries_of(entries, count) };
    on_main_thread(move |cx| {
        let old = STATE.with_borrow_mut(|state| state.captured.remove(&id));
        if let Some(old) = old.filter(|_| !cx.reduce_motion()) {
            start(old, entries, cx);
        }
    });
}

fn start(mut old: Vec<Old>, entries: Vec<Entry>, cx: &mut App) {
    let started = Instant::now();
    let mut moving = Vec::new();
    let mut leaving = Vec::new();
    for Entry { name, tag, timing } in entries {
        let Some((surface_id, next)) = view_bounds(tag, cx) else {
            continue;
        };
        let was = old
            .iter()
            .position(|old| old.name == name)
            .map(|index| old.swap_remove(index));
        let from = match &was {
            None => Placement {
                opacity: 0.0,
                ..Default::default()
            },
            Some(was) => {
                let shared = was.view.tag != tag;
                let bounds = was.view.bounds;
                if (!shared && same(&bounds, &next)) || !(next.w > 0.0 && next.h > 0.0) {
                    continue;
                }
                Placement {
                    offset: (
                        bounds.x + bounds.w / 2.0 - next.x - next.w / 2.0,
                        bounds.y + bounds.h / 2.0 - next.y - next.h / 2.0,
                    ),
                    scale: (bounds.w / next.w, bounds.h / next.h),
                    // One view takes over from another by fading in over it.
                    opacity: if shared { 0.0 } else { 1.0 },
                    raised: false,
                }
            }
        };
        moving.push(Moving {
            tag,
            surface_id,
            from,
            timing,
            started,
        });
        if let Some(was) = was.filter(|was| was.view.tag != tag) {
            leaving.push(Leaving {
                view: was.view,
                to: next,
                timing,
                started,
            });
        }
    }
    leaving.extend(old.into_iter().map(|old| Leaving {
        to: old.view.bounds,
        view: old.view,
        timing: old.timing,
        started,
    }));
    // A view that is still mounted is painted in its place.
    leaving.retain(|leaving| !leaving.view.is_mounted(cx));

    let mut surfaces: Vec<i32> = moving
        .iter()
        .map(|moving| moving.surface_id)
        .chain(leaving.iter().map(|leaving| leaving.view.surface_id))
        .collect();
    surfaces.sort_unstable();
    surfaces.dedup();
    for moving in &moving {
        place_view(moving.tag, Some(moving.from), cx);
    }
    STATE.with_borrow_mut(|state| {
        // A view caught on its way starts again from where the new update has it.
        state
            .moving
            .retain(|other| moving.iter().all(|moving| moving.tag != other.tag));
        state.moving.extend(moving);
        state.leaving.extend(leaving);
    });
    for surface_id in surfaces {
        refresh_surface_layers(surface_id, cx);
    }
}

fn same(a: &RectF, b: &RectF) -> bool {
    [a.x - b.x, a.y - b.y, a.w - b.w, a.h - b.h]
        .iter()
        .all(|difference| difference.abs() < 0.5)
}

fn between(from: f32, to: f32, along: f32) -> f32 {
    from + (to - from) * along
}

struct Layer;

impl SurfaceLayer for Layer {
    fn advance(&self, surface_id: i32, cx: &mut App) -> bool {
        let now = Instant::now();
        STATE.with_borrow_mut(|state| {
            let mut changed = false;
            state.moving.retain(|moving| {
                if moving.surface_id != surface_id {
                    return true;
                }
                changed = true;
                let (along, done) = moving.timing.at(now - moving.started);
                let from = moving.from;
                let placement = (!done).then(|| Placement {
                    offset: (
                        between(from.offset.0, 0.0, along),
                        between(from.offset.1, 0.0, along),
                    ),
                    scale: (
                        between(from.scale.0, 1.0, along),
                        between(from.scale.1, 1.0, along),
                    ),
                    opacity: between(from.opacity, 1.0, along),
                    raised: false,
                });
                place_view(moving.tag, placement, cx);
                !done
            });
            state.leaving.retain(|leaving| {
                if leaving.view.surface_id != surface_id {
                    return true;
                }
                changed = true;
                !leaving.timing.at(now - leaving.started).1
            });
            changed
        })
    }

    fn elements(&self, surface_id: i32, _window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let now = Instant::now();
        STATE.with_borrow(|state| {
            let mut elements = Vec::new();
            for leaving in &state.leaving {
                if leaving.view.surface_id != surface_id {
                    continue;
                }
                let (along, _) = leaving.timing.at(now - leaving.started);
                let (from, to) = (leaving.view.bounds, leaving.to);
                let bounds = RectF {
                    x: between(from.x, to.x, along),
                    y: between(from.y, to.y, along),
                    w: between(from.w, to.w, along),
                    h: between(from.h, to.h, along),
                };
                elements.push(leaving.view.element(bounds, 1.0 - along, cx));
            }
            elements
        })
    }
}

pub fn rn_gpui_register() {
    // SAFETY: the functions live as long as the process.
    unsafe { rn_gpui_loom_transitions_install(capture, animate, drop_captured) };
    register_surface_layer(Arc::new(Layer));
}
