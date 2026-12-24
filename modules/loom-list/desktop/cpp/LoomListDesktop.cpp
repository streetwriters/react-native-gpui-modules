// The scroll host of `@react-native-loom/list`: hands the props its core writes to
// the Rust side of this module, and takes positions, drags and pulls back.
#include "GpuiModules.h"

#include <cstdint>

#if LOOM_RENDERER
#include <react/renderer/loom/list/LoomListController.h>

using facebook::react::loom_list::ListInbox;
#endif

namespace {

#if LOOM_RENDERER
/// A pair of numbers the list's core wrote, or null.
folly::dynamic pair(const folly::dynamic& props, const char* name) {
  const auto* value = props.get_ptr(name);
  return value != nullptr && value->isArray() && value->size() >= 2
      ? *value
      : folly::dynamic(nullptr);
}

double number(const folly::dynamic& props, const char* name, double fallback) {
  const auto* value = props.get_ptr(name);
  return value != nullptr && value->isNumber() ? value->asDouble() : fallback;
}

bool flag(const folly::dynamic& props, const char* name, bool fallback) {
  const auto* value = props.get_ptr(name);
  return value != nullptr && value->isBool() ? value->getBool() : fallback;
}

folly::dynamic listProps(const folly::dynamic& props) {
  const bool horizontal = flag(props, "horizontal", false);
  const auto map = pair(props, "loomMap");
  const double x0 = map.isArray() ? map[0].asDouble() : 0;
  const double bias = map.isArray() ? map[1].asDouble() : 0;
  const double content = number(props, "loomContentSize", 0);

  folly::dynamic offsets = folly::dynamic::array;
  if (const auto* values = props.get_ptr("snapToOffsets");
      values != nullptr && values->isArray()) {
    for (const auto& value : *values) {
      // The app counts from an estimate of what lies above the placed rows.
      const double reported = value.isNumber() ? value.asDouble() : 0;
      const double scale = x0 > 0 ? (x0 + bias) / x0 : 1;
      offsets.push_back(
          x0 <= 0 || reported >= x0 + bias ? reported - bias
              : scale > 0                  ? reported / scale
                                           : reported);
    }
  }
  const auto* alignment = props.get_ptr("snapToAlignment");
  const bool aligned = alignment != nullptr && alignment->isString();
  const double interval = number(props, "snapToInterval", 0);
  const bool paging = flag(props, "pagingEnabled", false);
  // An alignment alone snaps to the rows, as it does in a ScrollView.
  const bool items = flag(props, "snapToItems", false) ||
      (aligned && offsets.empty() && interval <= 0 && !paging);

  folly::dynamic out = folly::dynamic::object;
  out["horizontal"] = horizontal;
  out["enabled"] = flag(props, "scrollEnabled", true);
  out["indicator"] = flag(props, "showsIndicator", true);
  out["contentWidth"] = horizontal ? content : 0;
  out["contentHeight"] = horizontal ? 0 : content;
  out["decelerationRate"] = number(props, "decelerationRate", 0.998);
  out["scrollEventThrottle"] = number(props, "scrollEventThrottle", 0);
  out["pagingEnabled"] = paging && !items;
  out["snapToInterval"] = items ? 0 : interval;
  out["snapToItems"] = items;
  if (!items) {
    out["snapToOffsets"] = std::move(offsets);
  }
  if (aligned) {
    out["snapToAlignment"] = *alignment;
  }
  out["map"] = map;
  out["offset"] = pair(props, "loomOffset");
  out["shift"] = pair(props, "loomShift");
  out["animateTo"] = pair(props, "loomAnimateTo");
  out["hold"] = flag(props, "loomHold", true);
  out["reorderable"] = flag(props, "reorderable", false);
  if (const auto* sticky = props.get_ptr("loomSticky");
      sticky != nullptr && sticky->isArray() && sticky->size() >= 5 &&
      (*sticky)[0].asDouble() != 0) {
    out["sticky"] = *sticky;
  }
  out["refresh"] = flag(props, "loomRefresh", false);
  out["refreshing"] = flag(props, "loomRefreshing", false);
  out["refreshOffset"] = number(props, "loomRefreshOffset", 0);
  for (const auto& [name, key] :
       {std::pair{"loomRefreshTint", "refreshTint"},
        std::pair{"loomRefreshBackground", "refreshBackground"}}) {
    if (const auto* color = props.get_ptr(name);
        color != nullptr && color->isNumber()) {
      out[key] = color->asInt();
    }
  }
  if (const auto* colors = props.get_ptr("loomRefreshColors");
      colors != nullptr && colors->isArray() && !colors->empty() &&
      (*colors)[0].isNumber()) {
    out["refreshTint"] = (*colors)[0].asInt();
  }
  return out;
}
#endif

} // namespace

extern "C" {

void rn_gpui_loom_list_publish(
    int32_t tag,
    double offset,
    double velocity,
    bool touching,
    int64_t applied) {
#if LOOM_RENDERER
  ListInbox::get().publish(tag, offset, velocity, touching, applied);
#else
  (void)tag, (void)offset, (void)velocity, (void)touching, (void)applied;
#endif
}

void rn_gpui_loom_list_budget(int32_t tag, uint32_t microseconds) {
#if LOOM_RENDERER
  ListInbox::get().publishBudget(tag, microseconds);
#else
  (void)tag, (void)microseconds;
#endif
}

void rn_gpui_loom_list_drag(
    int32_t tag,
    int32_t phase,
    int32_t row,
    double center,
    double cross) {
#if LOOM_RENDERER
  ListInbox::get().publishDrag(
      tag, phase, static_cast<uint64_t>(row), center, cross);
#else
  (void)tag, (void)phase, (void)row, (void)center, (void)cross;
#endif
}

int32_t rn_gpui_loom_list_drag_status(int32_t tag) {
#if LOOM_RENDERER
  return ListInbox::get().dragStatus(tag);
#else
  (void)tag;
  return 2;
#endif
}

int32_t rn_gpui_loom_list_drag_group(int32_t tag) {
#if LOOM_RENDERER
  return ListInbox::get().dragGroup(tag);
#else
  (void)tag;
  return 0;
#endif
}

void rn_gpui_loom_list_foreign(
    int32_t tag,
    int32_t op,
    int32_t source,
    double size,
    double center,
    double cross) {
#if LOOM_RENDERER
  ListInbox::get().publishForeign(tag, op, source, size, center, cross);
#else
  (void)tag, (void)op, (void)source, (void)size, (void)center, (void)cross;
#endif
}

void rn_gpui_loom_list_refresh(int32_t tag) {
#if LOOM_RENDERER
  ListInbox::get().publishRefresh(tag);
#else
  (void)tag;
#endif
}

} // extern "C"

#if LOOM_RENDERER
namespace facebook::react {
void loomRegisterLists();
}
#endif

namespace rngpui {

void rn_gpui_install_loom_list_module() {
#if LOOM_RENDERER
  registerRawComponent("LoomListView", listProps);
  facebook::react::loomRegisterLists();
#endif
}

} // namespace rngpui
