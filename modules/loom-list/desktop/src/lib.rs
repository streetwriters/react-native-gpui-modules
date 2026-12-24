//! `LoomListView`, the scroll host of `@react-native-loom/list`.
//!
//! The list's core places the rows on Loom's worker. This side scrolls them with
//! core's scroll view, tells the core where it is and does what it asks for.

mod list;
mod native;
mod refresh;
mod reorder;

use gpui::{AnyElement, App, Window};
use react_native_gpui::extensions::{
    register_component_renderer, register_scroll_observer, register_store_observer,
    register_surface_layer, register_view_decorator, ComponentNode, ComponentRenderer, Decoration,
    DecorationArea, PressPhase, ScrollObserver, ScrollSpec, SnapSpec, StoreHandle, StoreObserver,
    SurfaceLayer, TreeView, ViewDecorator,
};
use serde_json::Value;
use std::sync::Arc;

const COMPONENT: &str = "LoomListView";

struct Host;

impl ComponentRenderer for Host {
    fn render(&self, _: &ComponentNode, _: &mut Window, _: &mut App) -> Option<AnyElement> {
        None
    }

    fn scroll(&self, props: &Value) -> Option<ScrollSpec> {
        let number = |name: &str| props.get(name).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let flag = |name: &str| props.get(name).and_then(Value::as_bool);
        Some(ScrollSpec {
            content_size: (number("contentWidth"), number("contentHeight")),
            horizontal: flag("horizontal").unwrap_or(false),
            enabled: flag("enabled").unwrap_or(true),
            indicator: flag("indicator").unwrap_or(true),
            offset: (0.0, 0.0),
            // Scrolls are reported from here, with the offset an app expects.
            event: None,
            snap: SnapSpec::from_props(props),
            deceleration: number("decelerationRate"),
            event_throttle_ms: 0.0,
        })
    }

    /// The rows are not shown before the core has placed all that are in view.
    fn decorate(&self, node: &ComponentNode, _: &TreeView) -> Decoration {
        let held = node.props.get("hold").and_then(Value::as_bool) != Some(false);
        Decoration {
            display: held.then_some(false),
            ..Default::default()
        }
    }
}

impl StoreObserver for Host {
    fn on_mount(&self, node: &ComponentNode, _: &StoreHandle, cx: &mut App) {
        if node.component == COMPONENT {
            list::update(node, cx);
            refresh::update(node, cx);
        }
    }

    fn on_update(
        &self,
        node: &ComponentNode,
        _: &ComponentNode,
        handle: &StoreHandle,
        cx: &mut App,
    ) {
        self.on_mount(node, handle, cx);
    }

    fn on_remove(&self, tag: i32, _: &StoreHandle, cx: &mut App) {
        // The store is in use until the batch is done.
        cx.defer(move |cx| reorder::removed(tag, cx));
        list::remove(tag);
        refresh::remove(tag);
    }

    fn after_batch(&self, tree: &TreeView, _: &StoreHandle, cx: &mut App) {
        reorder::laid_out(tree, cx);
    }
}

impl ScrollObserver for Host {
    fn scrolled(&self, tag: i32, offset: (f32, f32), cx: &mut App) {
        list::scrolled(tag, offset, cx);
    }

    fn pulled(&self, tag: i32, distance: f32, cx: &mut App) {
        if list::with(tag, |list| list.horizontal) == Some(false) {
            refresh::pulled(tag, distance, cx);
        }
    }

    fn released(&self, tag: i32, cx: &mut App) {
        refresh::released(tag, cx);
    }
}

impl ViewDecorator for Host {
    fn decorates(&self, tag: i32) -> bool {
        refresh::shown(tag)
    }

    fn paint_above(&self, tag: i32, area: &DecorationArea, window: &mut Window, _: &mut App) {
        refresh::paint(tag, area, window);
    }

    fn wants_press(&self, tag: i32) -> bool {
        list::with(tag, |list| list.reorderable) == Some(true)
    }

    fn on_press(&self, tag: i32, phase: PressPhase, x: f32, y: f32, cx: &mut App) -> bool {
        reorder::press(tag, phase, (x, y), cx)
    }
}

impl SurfaceLayer for Host {
    fn advance(&self, surface_id: i32, cx: &mut App) -> bool {
        let dragging = reorder::advance(surface_id, cx);
        refresh::frame() || dragging
    }

    fn elements(&self, surface_id: i32, _: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        reorder::ghost(surface_id, cx).into_iter().collect()
    }
}

pub fn rn_gpui_register() {
    let host = Arc::new(Host);
    register_component_renderer(COMPONENT, host.clone());
    register_store_observer(host.clone());
    register_scroll_observer(host.clone());
    register_view_decorator(host.clone());
    register_surface_layer(host);
}
