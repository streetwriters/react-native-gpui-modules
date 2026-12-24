//! The inbox of the list's core. None of these wait: they store what they are
//! given and queue at most one step of the core.

unsafe extern "C" {
    fn rn_gpui_loom_list_publish(
        tag: i32,
        offset: f64,
        velocity: f64,
        touching: bool,
        applied: i64,
    );
    fn rn_gpui_loom_list_budget(tag: i32, microseconds: u32);
    fn rn_gpui_loom_list_drag(tag: i32, phase: i32, row: i32, center: f64, cross: f64);
    fn rn_gpui_loom_list_drag_status(tag: i32) -> i32;
    fn rn_gpui_loom_list_drag_group(tag: i32) -> i32;
    fn rn_gpui_loom_list_foreign(
        tag: i32,
        op: i32,
        source: i32,
        size: f64,
        center: f64,
        cross: f64,
    );
    fn rn_gpui_loom_list_refresh(tag: i32);
}

/// The logical offset and velocity, and the last command of the core's that the
/// offset has.
pub fn publish(tag: i32, offset: f32, velocity: f32, applied: i64) {
    // SAFETY: plain values, here and below.
    unsafe { rn_gpui_loom_list_publish(tag, offset.into(), velocity.into(), false, applied) }
}

/// How long the core may spend on a frame.
pub fn budget(tag: i32, microseconds: u32) {
    unsafe { rn_gpui_loom_list_budget(tag, microseconds) }
}

#[derive(Clone, Copy)]
pub enum Drag {
    Begin = 1,
    Move = 2,
    End = 3,
    Cancel = 4,
    /// The row is over another list, which has it now.
    Away = 5,
    /// Like `Move`, taking the row back from another list first.
    Return = 6,
    /// Dropped on another list.
    Given = 8,
}

pub fn drag(tag: i32, phase: Drag, row: i32, center: f32, cross: f32) {
    unsafe { rn_gpui_loom_list_drag(tag, phase as i32, row, center.into(), cross.into()) }
}

pub enum DragStatus {
    Pending,
    Refused,
    /// `free` rows move across the list too, as in a grid.
    Lifted {
        free: bool,
    },
}

pub fn drag_status(tag: i32) -> DragStatus {
    match unsafe { rn_gpui_loom_list_drag_status(tag) } {
        0 => DragStatus::Pending,
        1 => DragStatus::Lifted { free: false },
        3 => DragStatus::Lifted { free: true },
        _ => DragStatus::Refused,
    }
}

/// The lists rows can be moved between share a group; 0 is none.
pub fn drag_group(tag: i32) -> i32 {
    unsafe { rn_gpui_loom_list_drag_group(tag) }
}

#[derive(Clone, Copy)]
pub enum Foreign {
    Hover = 1,
    Leave = 2,
    Drop = 3,
}

/// A row of `source`, `size` long, is over `tag`.
pub fn foreign(tag: i32, op: Foreign, source: i32, size: f32, center: f32, cross: f32) {
    unsafe {
        rn_gpui_loom_list_foreign(
            tag,
            op as i32,
            source,
            size.into(),
            center.into(),
            cross.into(),
        )
    }
}

pub fn refresh(tag: i32) {
    unsafe { rn_gpui_loom_list_refresh(tag) }
}
