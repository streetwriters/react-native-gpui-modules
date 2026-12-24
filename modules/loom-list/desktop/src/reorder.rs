//! Dragging a row to another place, in its list or in one of its group. The row
//! follows the pointer here; the core is told where its middle is and moves the
//! other rows.

use crate::list::{self, List};
use crate::native::{self, Drag, DragStatus, Foreign};
use gpui::{
    div, px, rgba, AnyElement, App, InteractiveElement as _, IntoElement as _, Styled as _,
};
use react_native_gpui::extensions::{
    place_view, refresh_surface_layers, scroll_view, store_handle, view_bounds, Placement,
    PressPhase, TreeView,
};
use rn_gpui_sys::ffi::RectF;
use std::cell::RefCell;
use std::time::{Duration, Instant};

/// How far the pointer moves before a press is a drag.
const SLOP: f32 = 4.0;
/// How long the core may take to say whether the row can be lifted.
const PATIENCE: Duration = Duration::from_secs(2);
const SETTLE: f32 = 0.16;
const LIFTED: f32 = 1.04;
/// The part of a viewport near each end that scrolls it, and how fast at most.
const EDGE: f32 = 0.15;
const EDGE_SPEED: f32 = 1080.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// The button is down.
    Pressed,
    /// The core was asked for the row.
    Asked(Instant),
    Lifted {
        free: bool,
    },
}

struct Dragged {
    list: i32,
    horizontal: bool,
    surface: i32,
    state: State,
    /// The pointer in the list's viewport: where it went down, with how far the
    /// list was scrolled then, and where it is.
    pressed: (f32, f32),
    pressed_scroll: f32,
    pointer: (f32, f32),
    row: i32,
    /// The row's frame when it was pressed.
    origin: RectF,
    /// The list the row is over, when it is not its own.
    over: Option<i32>,
    ticked: Instant,
}

/// A row that was let go, on its way to its place.
struct Settling {
    row: i32,
    surface: i32,
    from: Placement,
    started: Instant,
}

thread_local! {
    static DRAGGED: RefCell<Option<Dragged>> = const { RefCell::new(None) };
    static SETTLING: RefCell<Vec<Settling>> = const { RefCell::new(Vec::new()) };
}

impl Dragged {
    /// Where the row is drawn in its list's content, scrolled as it is.
    fn place(&self, list: &List) -> (f32, f32) {
        let scroll = list.axis(list.scrolled - self.pressed_scroll);
        (
            self.origin.x + self.pointer.0 - self.pressed.0 + scroll.0,
            self.origin.y + self.pointer.1 - self.pressed.1 + scroll.1,
        )
    }

    fn placement(&self, list: &List, frame: &RectF) -> Placement {
        let free = self.state == State::Lifted { free: true };
        let (x, y) = self.place(list);
        Placement {
            offset: (
                if free || list.horizontal {
                    x - frame.x
                } else {
                    0.0
                },
                if free || !list.horizontal {
                    y - frame.y
                } else {
                    0.0
                },
            ),
            scale: (LIFTED, LIFTED),
            opacity: 1.0,
            raised: true,
        }
    }
}

/// The middle of a `size` box at `at`, along the list and across it.
fn middle(list: &List, at: (f32, f32), size: (f32, f32)) -> (f32, f32) {
    let (x, y) = (at.0 + size.0 / 2.0, at.1 + size.1 / 2.0);
    if list.horizontal {
        (list.along(x), y)
    } else {
        (y, x)
    }
}

fn frame_of(row: i32, tree: &TreeView) -> Option<RectF> {
    tree.node(row).map(|node| node.frame)
}

fn with_tree<R>(cx: &App, f: impl FnOnce(&TreeView) -> Option<R>) -> Option<R> {
    let mut found = None;
    store_handle(cx)?.with_tree(cx, |tree| found = f(tree));
    found
}

/// A press on a list that can be reordered. Returns whether the list keeps it.
pub fn press(tag: i32, phase: PressPhase, pointer: (f32, f32), cx: &mut App) -> bool {
    if matches!(phase, PressPhase::Start) {
        return begin(tag, pointer, cx).is_some_and(|()| false);
    }
    let held = DRAGGED.with_borrow_mut(|dragged| {
        let dragged = dragged.as_mut().filter(|dragged| dragged.list == tag)?;
        dragged.pointer = pointer;
        Some(dragged.state)
    });
    match (held, phase) {
        (None, _) => false,
        (Some(state), PressPhase::End | PressPhase::Cancel) => {
            finish(matches!(phase, PressPhase::Cancel), cx);
            state != State::Pressed
        }
        (Some(State::Pressed), _) => lift(cx),
        (Some(_), _) => {
            follow(cx);
            true
        }
    }
}

fn begin(tag: i32, pointer: (f32, f32), cx: &mut App) -> Option<()> {
    finish(true, cx);
    let (horizontal, scrolled, at) = list::with(tag, |list| {
        let (x, y) = list.axis(list.scrolled);
        (
            list.horizontal,
            list.scrolled,
            (pointer.0 + x, pointer.1 + y),
        )
    })?;
    let (row, origin) = with_tree(cx, |tree| {
        tree.children(tag).into_iter().rev().find_map(|row| {
            let frame = frame_of(row, tree)?;
            let inside = at.0 >= frame.x
                && at.0 <= frame.x + frame.w
                && at.1 >= frame.y
                && at.1 <= frame.y + frame.h;
            inside.then_some((row, frame))
        })
    })?;
    let (surface, _) = view_bounds(tag, cx)?;
    DRAGGED.set(Some(Dragged {
        list: tag,
        horizontal,
        surface,
        state: State::Pressed,
        pressed: pointer,
        pressed_scroll: scrolled,
        pointer,
        row,
        origin,
        over: None,
        ticked: Instant::now(),
    }));
    Some(())
}

/// Asks the core for the pressed row once the pointer has moved far enough.
fn lift(cx: &mut App) -> bool {
    let asked = DRAGGED.with_borrow_mut(|dragged| {
        let dragged = dragged.as_mut()?;
        let (dx, dy) = (
            dragged.pointer.0 - dragged.pressed.0,
            dragged.pointer.1 - dragged.pressed.1,
        );
        if dx.hypot(dy) < SLOP {
            return None;
        }
        dragged.state = State::Asked(Instant::now());
        dragged.ticked = Instant::now();
        native::drag(dragged.list, Drag::Begin, dragged.row, 0.0, 0.0);
        Some(dragged.surface)
    });
    if let Some(surface) = asked {
        refresh_surface_layers(surface, cx);
    }
    asked.is_some()
}

/// Draws the lifted row under the pointer and tells the core where it is.
fn follow(cx: &mut App) {
    let Some((tag, row, lifted)) = DRAGGED.with_borrow(|dragged| {
        dragged.as_ref().map(|dragged| {
            (
                dragged.list,
                dragged.row,
                matches!(dragged.state, State::Lifted { .. }),
            )
        })
    }) else {
        return;
    };
    if !lifted {
        return;
    }
    let Some(home) = view_bounds(tag, cx).map(|(_, bounds)| bounds) else {
        return;
    };
    let page = DRAGGED
        .with_borrow(|dragged| {
            let pointer = dragged.as_ref()?.pointer;
            Some((home.x + pointer.0, home.y + pointer.1))
        })
        .unwrap_or_default();
    let group = native::drag_group(tag);
    let over = list_at(tag, group, page, cx);
    let frame = with_tree(cx, |tree| frame_of(row, tree));
    let placement = DRAGGED.with_borrow_mut(|dragged| {
        let dragged = dragged.as_mut()?;
        let size = (dragged.origin.w, dragged.origin.h);
        if dragged.over != over.map(|(tag, _)| tag) {
            if let Some(left) = dragged.over {
                native::foreign(left, Foreign::Leave, tag, 0.0, 0.0, 0.0);
            }
            if over.is_some() && dragged.over.is_none() {
                native::drag(tag, Drag::Away, row, 0.0, 0.0);
            }
            dragged.over = over.map(|(tag, _)| tag);
        }
        if let Some((target, bounds)) = over {
            hover(dragged, target, &bounds, page, Foreign::Hover);
            return Some(None);
        }
        list::with(tag, |list| {
            let (along, across) = middle(list, dragged.place(list), size);
            let across = if dragged.state == (State::Lifted { free: true }) {
                across
            } else if list.horizontal {
                dragged.origin.y + size.1 / 2.0
            } else {
                dragged.origin.x + size.0 / 2.0
            };
            let phase = if group != 0 { Drag::Return } else { Drag::Move };
            native::drag(tag, phase, row, along, across);
            frame.map(|frame| dragged.placement(list, &frame))
        })
    });
    if let Some(placement) = placement {
        place_view(row, placement, cx);
    }
}

/// Tells `target` where the row is over it.
fn hover(dragged: &Dragged, target: i32, bounds: &RectF, page: (f32, f32), op: Foreign) {
    list::with(target, |list| {
        // The row hangs from the pointer as it did in its own list.
        let (scroll_x, scroll_y) = list::axis_of(dragged.horizontal, dragged.pressed_scroll);
        let grab = (
            dragged.pressed.0 + scroll_x - dragged.origin.x,
            dragged.pressed.1 + scroll_y - dragged.origin.y,
        );
        let scroll = list.axis(list.scrolled);
        let at = (
            page.0 - grab.0 - bounds.x + scroll.0,
            page.1 - grab.1 - bounds.y + scroll.1,
        );
        let size = (dragged.origin.w, dragged.origin.h);
        let (along, across) = middle(list, at, size);
        let length = if list.horizontal { size.0 } else { size.1 };
        native::foreign(target, op, dragged.list, length, along, across);
    });
}

/// The smallest other list of `group` at a point of the surface.
fn list_at(own: i32, group: i32, page: (f32, f32), cx: &App) -> Option<(i32, RectF)> {
    if group == 0 {
        return None;
    }
    let surface = view_bounds(own, cx)?.0;
    list::tags()
        .into_iter()
        .filter(|tag| native::drag_group(*tag) == group)
        .filter_map(|tag| view_bounds(tag, cx).map(|(on, bounds)| (tag, on, bounds)))
        .filter(|(_, on, bounds)| {
            *on == surface
                && page.0 >= bounds.x
                && page.0 <= bounds.x + bounds.w
                && page.1 >= bounds.y
                && page.1 <= bounds.y + bounds.h
        })
        .min_by(|(_, _, a), (_, _, b)| (a.w * a.h).total_cmp(&(b.w * b.h)))
        .filter(|(tag, _, _)| *tag != own)
        .map(|(tag, _, bounds)| (tag, bounds))
}

/// The button was released, or the drag was given up.
fn finish(cancelled: bool, cx: &mut App) {
    let Some(dragged) = DRAGGED.take() else {
        return;
    };
    let (tag, row) = (dragged.list, dragged.row);
    match dragged.state {
        State::Pressed => return,
        State::Asked(_) => {
            native::drag(tag, Drag::Cancel, row, 0.0, 0.0);
            return;
        }
        State::Lifted { .. } => {}
    }
    if let Some(target) = dragged.over {
        let bounds = |tag| view_bounds(tag, cx).map(|(_, bounds)| bounds);
        match (cancelled, bounds(target), bounds(tag)) {
            (false, Some(at), Some(home)) => {
                let page = (home.x + dragged.pointer.0, home.y + dragged.pointer.1);
                hover(&dragged, target, &at, page, Foreign::Drop);
            }
            _ => native::foreign(target, Foreign::Leave, tag, 0.0, 0.0, 0.0),
        }
        place_view(row, None, cx);
    } else {
        let frame = with_tree(cx, |tree| frame_of(row, tree));
        let from = list::with(tag, |list| {
            frame.map(|frame| dragged.placement(list, &frame))
        });
        match from.flatten() {
            Some(from) => SETTLING.with_borrow_mut(|settling| {
                settling.push(Settling {
                    row,
                    surface: dragged.surface,
                    from,
                    started: Instant::now(),
                })
            }),
            None => place_view(row, None, cx),
        }
    }
    let phase = match (cancelled, dragged.over) {
        (true, _) => Drag::Cancel,
        (false, Some(_)) => Drag::Given,
        (false, None) => Drag::End,
    };
    native::drag(tag, phase, row, 0.0, 0.0);
    refresh_surface_layers(dragged.surface, cx);
}

/// The list or the row went away.
pub fn removed(tag: i32, cx: &mut App) {
    let gone = DRAGGED.with_borrow(|dragged| {
        dragged
            .as_ref()
            .is_some_and(|dragged| dragged.list == tag || dragged.row == tag)
    });
    if gone {
        finish(true, cx);
    }
    SETTLING.with_borrow_mut(|settling| settling.retain(|settling| settling.row != tag));
}

/// The core gave the lifted row another place: it stays under the pointer.
pub fn laid_out(tree: &TreeView, cx: &mut App) {
    let placed = DRAGGED.with_borrow(|dragged| {
        let dragged = dragged.as_ref()?;
        if dragged.over.is_some() || !matches!(dragged.state, State::Lifted { .. }) {
            return None;
        }
        let frame = frame_of(dragged.row, tree)?;
        list::with(dragged.list, |list| {
            (dragged.row, dragged.placement(list, &frame))
        })
    });
    if let Some((row, placement)) = placed {
        place_view(row, Some(placement), cx);
    }
}

/// One step of a drag on `surface`. Returns whether there is one.
pub fn advance(surface: i32, cx: &mut App) -> bool {
    let settling = settle(surface, cx);
    let state = DRAGGED.with_borrow(|dragged| {
        dragged
            .as_ref()
            .filter(|dragged| dragged.surface == surface)
            .map(|dragged| (dragged.list, dragged.state))
    });
    match state {
        Some((tag, State::Asked(since))) => match native::drag_status(tag) {
            DragStatus::Lifted { free } => {
                DRAGGED.with_borrow_mut(|dragged| {
                    if let Some(dragged) = dragged {
                        dragged.state = State::Lifted { free };
                    }
                });
                follow(cx);
            }
            DragStatus::Pending if since.elapsed() < PATIENCE => {}
            _ => drop(DRAGGED.take()),
        },
        Some((_, State::Lifted { .. })) => {
            scroll_at_edge(cx);
        }
        Some((_, State::Pressed)) | None => return settling,
    }
    true
}

/// Moves the rows that were let go. Returns whether there are any.
fn settle(surface: i32, cx: &mut App) -> bool {
    let placed = SETTLING.with_borrow_mut(|settling| {
        let mut placed = Vec::new();
        settling.retain(|settling| {
            if settling.surface != surface {
                return true;
            }
            let time = settling.started.elapsed().as_secs_f32() / SETTLE;
            if time >= 1.0 {
                placed.push((settling.row, None));
                return false;
            }
            let left = (1.0 - time) * (1.0 - time);
            let from = settling.from;
            placed.push((
                settling.row,
                Some(Placement {
                    offset: (from.offset.0 * left, from.offset.1 * left),
                    scale: (
                        1.0 + (from.scale.0 - 1.0) * left,
                        1.0 + (from.scale.1 - 1.0) * left,
                    ),
                    ..from
                }),
            ));
            true
        });
        placed
    });
    let any = !placed.is_empty();
    for (row, placement) in placed {
        place_view(row, placement, cx);
    }
    any
}

/// Scrolls the list under the row while the pointer is near one of its ends.
fn scroll_at_edge(cx: &mut App) {
    let Some((tag, over, pointer, elapsed)) = DRAGGED.with_borrow_mut(|dragged| {
        let dragged = dragged.as_mut()?;
        let now = Instant::now();
        let elapsed = (now - std::mem::replace(&mut dragged.ticked, now)).as_secs_f32();
        Some((dragged.list, dragged.over, dragged.pointer, elapsed))
    }) else {
        return;
    };
    let target = over.unwrap_or(tag);
    let bounds = |tag| view_bounds(tag, cx).map(|(_, bounds)| bounds);
    let (Some(home), Some(there)) = (bounds(tag), bounds(target)) else {
        return;
    };
    let local = (home.x + pointer.0 - there.x, home.y + pointer.1 - there.y);
    let movement = list::with(target, |list| {
        let at = if list.horizontal { local.0 } else { local.1 };
        let viewport = list.viewport();
        let edge = (viewport * EDGE).max(1.0);
        let push = if at < edge {
            -((edge - at) / edge).min(1.0)
        } else if at > viewport - edge {
            ((at - viewport + edge) / edge).min(1.0)
        } else {
            return None;
        };
        let next = (list.scrolled + push * EDGE_SPEED * elapsed.min(0.05)).clamp(0.0, list.max());
        ((next - list.scrolled).abs() > 0.01).then(|| list.to(list.logical(next), false))
    });
    if let Some(movement) = movement.flatten() {
        scroll_view(target, movement, cx);
        cx.defer(follow);
    }
}

/// Stands in for the row while it is over another list: its own hides it.
pub fn ghost(surface: i32, cx: &App) -> Option<AnyElement> {
    let (tag, bounds) = DRAGGED.with_borrow(|dragged| {
        let dragged = dragged.as_ref().filter(|on| on.surface == surface)?;
        dragged.over?;
        let (scroll_x, scroll_y) = list::axis_of(dragged.horizontal, dragged.pressed_scroll);
        Some((
            dragged.list,
            RectF {
                x: dragged.origin.x - scroll_x + dragged.pointer.0 - dragged.pressed.0,
                y: dragged.origin.y - scroll_y + dragged.pointer.1 - dragged.pressed.1,
                w: dragged.origin.w,
                h: dragged.origin.h,
            },
        ))
    })?;
    let (_, home) = view_bounds(tag, cx)?;
    Some(
        div()
            .id("loom-list-row")
            .absolute()
            .left(px(home.x + bounds.x))
            .top(px(home.y + bounds.y))
            .w(px(bounds.w))
            .h(px(bounds.h))
            .rounded(px(8.0))
            .bg(rgba(0x80808040))
            .border_1()
            .border_color(rgba(0x80808080))
            .into_any_element(),
    )
}
