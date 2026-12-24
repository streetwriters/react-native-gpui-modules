//! What the host of one list knows of it: where it is, what its core last asked
//! for, and the row pinned to its start.
//!
//! The core works in logical offsets, from the first row's edge. In a horizontal
//! list laid out from right to left that is the right one, while the content is
//! scrolled from the left.

use crate::native;
use gpui::App;
use react_native_gpui::extensions::{
    place_view, scroll_view, store_handle, ComponentNode, Placement, ScrollMove,
};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// How long without a scroll before the list counts as at rest.
const REST: Duration = Duration::from_millis(120);
/// A step of the core may take this long, in microseconds.
const BUDGET: u32 = 4000;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sticky {
    row: i32,
    /// Where the row is in the content, how long it is, and where the next
    /// sticky row begins.
    start: f32,
    size: f32,
    next: Option<f32>,
}

#[derive(Debug, Default)]
pub struct List {
    pub horizontal: bool,
    pub rtl: bool,
    pub content: f32,
    /// The size of the viewport.
    pub size: (f32, f32),
    /// The offset the view is scrolled to.
    pub scrolled: f32,
    pub reorderable: bool,
    /// Maps the offset to the one an app is told: an estimate below `map.0`, and
    /// `map.1` more above it.
    map: (f32, f32),
    offset_seq: Option<i64>,
    shift_seq: Option<i64>,
    animate_seq: Option<i64>,
    velocity: f32,
    /// The next change of the offset is a jump the core asked for.
    jumping: bool,
    moved_at: Option<Instant>,
    told_at: Option<Instant>,
    throttle: Duration,
    /// Counts scrolls, to tell whether one came since.
    generation: u64,
    sticky: Option<Sticky>,
}

thread_local! {
    static LISTS: RefCell<HashMap<i32, List>> = RefCell::default();
}

/// `main` along the axis of a list, for use where another one is borrowed.
pub fn axis_of(horizontal: bool, main: f32) -> (f32, f32) {
    if horizontal {
        (main, 0.0)
    } else {
        (0.0, main)
    }
}

pub fn with<R>(tag: i32, f: impl FnOnce(&mut List) -> R) -> Option<R> {
    LISTS.with_borrow_mut(|lists| lists.get_mut(&tag).map(f))
}

pub fn tags() -> Vec<i32> {
    LISTS.with_borrow(|lists| lists.keys().copied().collect())
}

pub fn remove(tag: i32) {
    LISTS.with_borrow_mut(|lists| lists.remove(&tag));
}

impl List {
    pub fn viewport(&self) -> f32 {
        if self.horizontal {
            self.size.0
        } else {
            self.size.1
        }
    }

    pub fn max(&self) -> f32 {
        (self.content - self.viewport()).max(0.0)
    }

    /// Takes an offset from the scroll view to the core, and back.
    pub fn logical(&self, offset: f32) -> f32 {
        if self.rtl {
            self.max() - offset
        } else {
            offset
        }
    }

    pub fn offset(&self) -> f32 {
        self.logical(self.scrolled)
    }

    /// A place along the content, seen from the edge the core counts from.
    pub fn along(&self, position: f32) -> f32 {
        if self.rtl {
            self.content - position
        } else {
            position
        }
    }

    /// The scroll that shows the logical `offset`.
    pub fn to(&self, offset: f32, animated: bool) -> ScrollMove {
        let main = self.logical(offset.clamp(0.0, self.max()));
        let (x, y) = self.axis(main);
        ScrollMove::To { x, y, animated }
    }

    pub fn axis(&self, main: f32) -> (f32, f32) {
        axis_of(self.horizontal, main)
    }

    /// The offset an app sees, as a ScrollView would report it.
    fn reported(&self) -> f32 {
        let offset = self.offset();
        let (x0, bias) = self.map;
        let reported = if offset >= x0 || x0 <= 0.0 {
            offset + bias
        } else {
            offset * (x0 + bias) / x0
        };
        if self.rtl {
            (self.content - self.size.0 - reported).max(0.0)
        } else {
            reported
        }
    }

    fn applied(&self) -> Option<i64> {
        self.offset_seq.max(self.shift_seq).max(self.animate_seq)
    }

    /// Tells the core where the list is. Until the core has placed its first
    /// frame, the offset is not where the list is and is not told.
    fn publish(&self, tag: i32) {
        if self.offset_seq.is_none() && self.shift_seq.is_none() {
            return;
        }
        native::publish(
            tag,
            self.offset(),
            self.velocity,
            self.applied().unwrap_or(-1),
        );
    }

    fn payload(&self) -> Value {
        let (x, y) = self.axis(self.reported());
        let (vx, vy) = self.axis(self.velocity / 1000.0);
        let (width, height) = if self.horizontal {
            (self.content, self.size.1)
        } else {
            (self.size.0, self.content)
        };
        json!({
            "contentOffset": {"x": x, "y": y},
            "contentSize": {"width": width, "height": height},
            "layoutMeasurement": {"width": self.size.0, "height": self.size.1},
            "velocity": {"x": vx, "y": vy},
            "zoomScale": 1
        })
    }

    /// Where the pinned row is drawn.
    fn pinned(&self) -> Option<(i32, Placement)> {
        let sticky = self.sticky?;
        let mut at = self.offset().max(sticky.start);
        if let Some(next) = sticky.next {
            at = at.min(next - sticky.size);
        }
        let shift = at - sticky.start;
        Some((
            sticky.row,
            Placement {
                offset: self.axis(if self.rtl { -shift } else { shift }),
                raised: true,
                ..Default::default()
            },
        ))
    }
}

/// `[value, sequence]`, when the sequence is not the one seen before.
fn command(props: &Value, name: &str, seen: &mut Option<i64>) -> Option<f32> {
    let pair = props.get(name)?.as_array()?;
    let sequence = pair.get(1)?.as_f64()? as i64;
    if *seen == Some(sequence) {
        return None;
    }
    *seen = Some(sequence);
    pair.first()?.as_f64().map(|value| value as f32)
}

fn sticky_of(props: &Value) -> Option<Sticky> {
    let values = props.get("sticky")?.as_array()?;
    let number = |index: usize| values.get(index).and_then(Value::as_f64);
    Some(Sticky {
        row: number(1)? as i32,
        start: number(2)? as f32,
        size: number(3)? as f32,
        next: number(4)
            .filter(|next| *next >= 0.0)
            .map(|next| next as f32),
    })
}

/// A list was mounted, or its props or its frame changed.
pub fn update(node: &ComponentNode, cx: &mut App) {
    let tag = node.tag;
    let props = &*node.props;
    let number = |name: &str| props.get(name).and_then(Value::as_f64).unwrap_or(0.0) as f32;
    let flag = |name: &str| props.get(name).and_then(Value::as_bool).unwrap_or(false);
    let (moves, unpinned, pinned) = LISTS.with_borrow_mut(|lists| {
        let list = lists.entry(tag).or_default();
        let mut moves = Vec::new();
        let kept = list.offset();
        let was = (list.size, list.content, list.rtl);
        list.horizontal = flag("horizontal");
        list.rtl = list.horizontal && flag("rightToLeft");
        list.content = number("contentWidth").max(number("contentHeight"));
        list.size = (node.frame.w, node.frame.h);
        list.reorderable = flag("reorderable");
        list.throttle = Duration::from_secs_f32(number("scrollEventThrottle").max(0.0) / 1000.0);
        list.map = props
            .get("map")
            .and_then(Value::as_array)
            .and_then(|map| Some((map.first()?.as_f64()? as f32, map.get(1)?.as_f64()? as f32)))
            .unwrap_or_default();
        if list.rtl && was != (list.size, list.content, list.rtl) {
            // The same rows stay in view, now further from the left edge.
            let distance = list.logical(kept) - list.scrolled;
            if distance != 0.0 {
                list.scrolled += distance;
                let (x, y) = list.axis(distance);
                moves.push(ScrollMove::By { x, y });
            }
        }
        if let Some(offset) = command(props, "offset", &mut list.offset_seq) {
            list.jumping = true;
            list.velocity = 0.0;
            list.scrolled = list.logical(offset.clamp(0.0, list.max()));
            moves.push(list.to(offset, false));
        }
        if let Some(shift) = command(props, "shift", &mut list.shift_seq) {
            // The rows moved by as much in this batch, so nothing moves on screen
            // and the core knows the offset already.
            let distance = if list.rtl { -shift } else { shift };
            list.scrolled += distance;
            let (x, y) = list.axis(distance);
            moves.push(ScrollMove::By { x, y });
        }
        if let Some(offset) = command(props, "animateTo", &mut list.animate_seq) {
            moves.push(list.to(offset, true));
        }
        if moves.is_empty() && list.scrolled > list.max() + 0.5 {
            list.jumping = true;
            moves.push(list.to(list.logical(list.max()), false));
        }
        if was.0 != list.size {
            native::budget(tag, BUDGET);
            list.publish(tag);
        }
        let before = std::mem::replace(&mut list.sticky, sticky_of(props));
        let unpinned = before
            .map(|sticky| sticky.row)
            .filter(|row| list.sticky.is_none_or(|sticky| sticky.row != *row));
        (moves, unpinned, list.pinned())
    });
    for movement in moves {
        scroll_view(tag, movement, cx);
    }
    if let Some(row) = unpinned {
        place_view(row, None, cx);
    }
    if let Some((row, placement)) = pinned {
        place_view(row, Some(placement), cx);
    }
}

/// The list's content is now scrolled to `offset`.
pub fn scrolled(tag: i32, offset: (f32, f32), cx: &mut App) {
    let now = Instant::now();
    let Some((pinned, event, generation)) = with(tag, |list| {
        let next = if list.horizontal { offset.0 } else { offset.1 };
        let distance = next - list.scrolled;
        let elapsed = list.moved_at.map(|at| (now - at).as_secs_f32());
        list.velocity = match elapsed {
            _ if std::mem::take(&mut list.jumping) => 0.0,
            // The first step of a scroll says nothing of its speed.
            Some(elapsed) if elapsed < REST.as_secs_f32() => {
                let speed = distance / elapsed.max(0.004);
                if list.rtl {
                    -speed
                } else {
                    speed
                }
            }
            _ => 0.0,
        };
        list.scrolled = next;
        list.moved_at = Some(now);
        list.generation += 1;
        list.publish(tag);
        let due = list
            .told_at
            .is_none_or(|at| list.throttle.is_zero() || now - at >= list.throttle);
        if due {
            list.told_at = Some(now);
        }
        (list.pinned(), due.then(|| list.payload()), list.generation)
    }) else {
        return;
    };
    if let Some((row, placement)) = pinned {
        place_view(row, Some(placement), cx);
    }
    let throttled = event.is_none();
    if let Some(event) = event {
        tell(tag, event, cx);
    }
    cx.spawn(async move |cx| {
        cx.background_executor().timer(REST).await;
        let _ = cx.update(|cx| rest(tag, generation, throttled, cx));
    })
    .detach();
}

/// Tells the core that the list stands still, unless it moved since.
fn rest(tag: i32, generation: u64, untold: bool, cx: &mut App) {
    let event = with(tag, |list| {
        if list.generation != generation {
            return None;
        }
        list.velocity = 0.0;
        list.publish(tag);
        untold.then(|| list.payload())
    });
    if let Some(event) = event.flatten() {
        tell(tag, event, cx);
    }
}

fn tell(tag: i32, event: Value, cx: &mut App) {
    // The store may be in use where a scroll is reported from.
    cx.defer(move |cx| {
        if let Some(handle) = store_handle(cx) {
            handle.dispatch_event(tag, "topScroll", &event, cx);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> List {
        List {
            horizontal: true,
            content: 1000.0,
            size: (200.0, 50.0),
            scrolled: 100.0,
            ..Default::default()
        }
    }

    #[test]
    fn a_list_from_right_to_left_counts_from_its_right_edge() {
        let list = List {
            rtl: true,
            ..list()
        };
        assert_eq!(list.offset(), 700.0);
        assert_eq!(
            list.to(700.0, false),
            ScrollMove::To {
                x: 100.0,
                y: 0.0,
                animated: false
            }
        );
        assert_eq!(list.along(50.0), 950.0);
        assert_eq!(list.reported(), 100.0);
    }

    #[test]
    fn a_pinned_row_is_pushed_out_by_the_next() {
        let sticky = Sticky {
            row: 7,
            start: 40.0,
            size: 30.0,
            next: Some(110.0),
        };
        let mut list = List {
            sticky: Some(sticky),
            ..list()
        };
        assert_eq!(list.pinned().unwrap().1.offset, (40.0, 0.0));
        list.scrolled = 60.0;
        assert_eq!(list.pinned().unwrap().1.offset, (20.0, 0.0));
        list.scrolled = 0.0;
        assert_eq!(list.pinned().unwrap().1.offset, (0.0, 0.0));
    }

    #[test]
    fn a_command_is_followed_once() {
        let props = json!({"offset": [120.0, 3], "shift": null});
        let mut seen = None;
        assert_eq!(command(&props, "offset", &mut seen), Some(120.0));
        assert_eq!(command(&props, "offset", &mut seen), None);
        assert_eq!(command(&props, "shift", &mut None), None);
    }
}
