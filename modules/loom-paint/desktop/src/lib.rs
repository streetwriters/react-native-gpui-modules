//! The `paint` and `warp` props of `@react-native-loom/paint`.

mod draw;
mod export;
mod frame;

use frame::Frame;
use gpui::{point, px, size, App, Bounds, ClipMask, Warp, Window};
use react_native_gpui::extensions::{
    invalidate_view, on_main_thread, register_view_decorator, DecorationArea, PressPhase,
    ViewDecorator,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::Arc;

const WARP_FLOATS: usize = 11;

type TakeFrame = extern "C" fn(*mut c_void, *const f32, usize);
type ExportImage = extern "C" fn(u64, *const f32, usize, i32, i32, f64, bool, f64);

unsafe extern "C" {
    fn rn_gpui_loom_paint_install(invalidate: extern "C" fn(i32), export_image: ExportImage);
    fn rn_gpui_loom_paint_has(tag: i32) -> bool;
    fn rn_gpui_loom_paint_wants_touch(tag: i32) -> bool;
    fn rn_gpui_loom_paint_touched(tag: i32, phase: i32, x: f64, y: f64);
    fn rn_gpui_loom_paint_frame(
        tag: i32,
        width: f64,
        height: f64,
        context: *mut c_void,
        take: TakeFrame,
    );
    fn rn_gpui_loom_paint_warp(tag: i32, width: f64, height: f64, out: *mut f32) -> bool;
    fn rn_gpui_loom_paint_export_done(id: u64, ok: bool, text: *const u8, length: usize);
}

extern "C" fn invalidate(tag: i32) {
    invalidate_view(tag);
}

extern "C" fn take_frame(context: *mut c_void, values: *const f32, length: usize) {
    // SAFETY: `context` is the `Option` below, alive for this call, and `values`
    // points at `length` floats.
    let (out, values) = unsafe {
        (
            &mut *context.cast::<Option<Frame>>(),
            std::slice::from_raw_parts(values, length),
        )
    };
    *out = Frame::read(values);
}

fn frame_for(tag: i32, (width, height): (f32, f32)) -> Option<Frame> {
    let mut frame: Option<Frame> = None;
    // SAFETY: `take_frame` gets the pointer back before this returns.
    unsafe {
        rn_gpui_loom_paint_frame(
            tag,
            width.into(),
            height.into(),
            (&raw mut frame).cast(),
            take_frame,
        );
    }
    frame
}

extern "C" fn export_image(
    id: u64,
    values: *const f32,
    length: usize,
    width: i32,
    height: i32,
    scale: f64,
    jpeg: bool,
    quality: f64,
) {
    let request = export::Request {
        // SAFETY: `values` points at `length` floats; an empty list may be null.
        frame: if length == 0 {
            Vec::new()
        } else {
            unsafe { std::slice::from_raw_parts(values, length) }.to_vec()
        },
        width: width.into(),
        height: height.into(),
        scale,
        jpeg,
        quality,
    };
    on_main_thread(move |cx| {
        let renderer = cx.svg_renderer();
        cx.background_executor()
            .spawn(async move {
                let result = export::render(&request, &renderer);
                let ok = result.is_ok();
                let text = result.unwrap_or_else(|error| error);
                // SAFETY: the text outlives the call, which copies it.
                unsafe { rn_gpui_loom_paint_export_done(id, ok, text.as_ptr(), text.len()) };
            })
            .detach();
    });
}

thread_local! {
    /// What is still to be drawn in front of the children of a view that has
    /// drawn what is behind them.
    static ABOVE: RefCell<HashMap<i32, Frame>> = RefCell::new(HashMap::new());
}

struct Painter;

impl Painter {
    fn draw(
        ops: &[frame::Op],
        bleed: [f32; 4],
        area: &DecorationArea,
        window: &mut Window,
        cx: &mut App,
    ) {
        if ops.is_empty() {
            return;
        }
        let (w, h) = area.size();
        let [top, right, bottom, left] = bleed;
        let reach = Bounds::new(
            point(px(-left), px(-top)),
            size(px(w + left + right), px(h + top + bottom)),
        );
        area.in_view_space(window, |window| {
            window.with_clip_mask(Some(ClipMask::new(reach)), |window| {
                draw::draw(ops, window, cx)
            })
        });
    }
}

impl ViewDecorator for Painter {
    fn decorates(&self, tag: i32) -> bool {
        // SAFETY: a plain query.
        unsafe { rn_gpui_loom_paint_has(tag) }
    }

    fn paint_below(&self, tag: i32, area: &DecorationArea, window: &mut Window, cx: &mut App) {
        let Some(frame) = frame_for(tag, area.size()) else {
            ABOVE.with_borrow_mut(|above| above.remove(&tag));
            return;
        };
        Self::draw(&frame.below, frame.bleed, area, window, cx);
        ABOVE.with_borrow_mut(|above| above.insert(tag, frame));
    }

    fn paint_above(&self, tag: i32, area: &DecorationArea, window: &mut Window, cx: &mut App) {
        if let Some(frame) = ABOVE.with_borrow_mut(|above| above.remove(&tag)) {
            Self::draw(&frame.above, frame.bleed, area, window, cx);
        }
    }

    fn paint_view(
        &self,
        tag: i32,
        area: &DecorationArea,
        content: &mut dyn FnMut(&mut Window, &mut App),
        window: &mut Window,
        cx: &mut App,
    ) {
        let (w, h) = area.size();
        let mut values = [0f32; WARP_FLOATS];
        // SAFETY: the array holds what a warp writes.
        let warped =
            unsafe { rn_gpui_loom_paint_warp(tag, w.into(), h.into(), values.as_mut_ptr()) };
        match warp_of(&values).filter(|_| warped) {
            Some(warp) => window.with_warp(warp, area.bounds, |window| content(window, cx)),
            None => content(window, cx),
        }
    }

    fn wants_press(&self, tag: i32) -> bool {
        // SAFETY: a plain query.
        unsafe { rn_gpui_loom_paint_wants_touch(tag) }
    }

    fn on_press(&self, tag: i32, phase: PressPhase, x: f32, y: f32, _cx: &mut App) -> bool {
        let phase = match phase {
            PressPhase::Start => 0,
            PressPhase::Move => 1,
            PressPhase::End => 2,
            PressPhase::Cancel => 3,
        };
        // SAFETY: plain values.
        unsafe { rn_gpui_loom_paint_touched(tag, phase, x.into(), y.into()) };
        false
    }
}

/// `[kind, eight numbers, width, height]` as the effect it names.
fn warp_of(values: &[f32; WARP_FLOATS]) -> Option<Warp> {
    let [kind, a, b, c, d, e, f, ..] = *values;
    Some(match kind as i32 {
        1 => Warp::Ripple {
            center: [a, b],
            amplitude: c,
            wavelength: d,
            phase: e,
            reach: f,
        },
        2 => Warp::Wave {
            amplitude: a,
            wavelength: b,
            phase: c,
            angle: d,
        },
        3 => Warp::Pinch {
            center: [a, b],
            radius: c,
            strength: d,
        },
        4 => Warp::Swirl {
            center: [a, b],
            radius: c,
            angle: d,
        },
        5 => Warp::ColorShift { offset: [a, b] },
        6 => Warp::Pixelate { side: a },
        7 => Warp::Curl {
            fold: a,
            radius: b,
            angle: c,
            light: d,
            shadow: e,
        },
        _ => return None,
    })
}

pub fn rn_gpui_register() {
    // SAFETY: both functions live as long as the process.
    unsafe { rn_gpui_loom_paint_install(invalidate, export_image) };
    register_view_decorator(Arc::new(Painter));
}
