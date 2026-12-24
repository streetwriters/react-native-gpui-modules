// What `@react-native-loom/paint` asks of a platform, over a C interface the
// Rust side of this module draws from.
#include "GpuiModules.h"

#include <cstddef>
#include <cstdint>

#if LOOM_RENDERER
#include <react/renderer/loom/paint/LoomPaint.h>

#include <atomic>
#include <chrono>
#include <mutex>
#include <string>
#include <unordered_map>
#include <vector>
#endif

namespace {

using Invalidate = void (*)(int32_t tag);
using ExportImage = void (*)(
    uint64_t id,
    const float* frame,
    size_t length,
    int32_t width,
    int32_t height,
    double scale,
    bool jpeg,
    double quality);
using TakeFrame = void (*)(void* context, const float* frame, size_t length);

Invalidate invalidateView = nullptr;
ExportImage exportView = nullptr;

#if LOOM_RENDERER
using facebook::react::LoomPaint;
using ExportDone = std::function<void(bool, std::string)>;

std::mutex exportsMutex;
std::unordered_map<uint64_t, ExportDone> exports;

double now() {
  return std::chrono::duration<double>(
             std::chrono::steady_clock::now().time_since_epoch())
      .count();
}

/// Paints the views whose drawing moves by itself, while there are any.
void frame() {
  static std::vector<facebook::react::Tag> tags;
  tags.clear();
  LoomPaint::shared().animatingTags(tags);
  if (tags.empty()) {
    rngpui::requestFrames("loom-paint", false);
    // One that began meanwhile asked for frames before they were turned off.
    LoomPaint::shared().animatingTags(tags);
    if (!tags.empty()) {
      rngpui::requestFrames("loom-paint", true);
    }
    return;
  }
  const double at = now();
  for (const auto tag : tags) {
    if (LoomPaint::shared().frameDue(tag, at)) {
      invalidateView(tag);
    }
  }
}
#endif

} // namespace

extern "C" {

void rn_gpui_loom_paint_install(Invalidate invalidate, ExportImage exportImage) {
  invalidateView = invalidate;
  exportView = exportImage;
}

bool rn_gpui_loom_paint_has(int32_t tag) {
#if LOOM_RENDERER
  return LoomPaint::used() &&
      (LoomPaint::shared().has(tag) || LoomPaint::shared().hasWarp(tag));
#else
  (void)tag;
  return false;
#endif
}

bool rn_gpui_loom_paint_wants_touch(int32_t tag) {
#if LOOM_RENDERER
  return LoomPaint::shared().wantsTouch(tag);
#else
  (void)tag;
  return false;
#endif
}

void rn_gpui_loom_paint_touched(int32_t tag, int32_t phase, double x, double y) {
#if LOOM_RENDERER
  LoomPaint::shared().touched(
      tag, static_cast<LoomPaint::TouchPhase>(phase), x, y, now());
#else
  (void)tag, (void)phase, (void)x, (void)y;
#endif
}

void rn_gpui_loom_paint_frame(
    int32_t tag,
    double width,
    double height,
    void* context,
    TakeFrame take) {
#if LOOM_RENDERER
  std::vector<float> values;
  if (LoomPaint::shared().has(tag) &&
      LoomPaint::shared().frameFor(tag, now(), values, width, height)) {
    take(context, values.data(), values.size());
  }
#else
  (void)tag, (void)width, (void)height, (void)context, (void)take;
#endif
}

bool rn_gpui_loom_paint_warp(int32_t tag, double width, double height, float* out) {
#if LOOM_RENDERER
  return LoomPaint::shared().warpFor(tag, now(), width, height, out);
#else
  (void)tag, (void)width, (void)height, (void)out;
  return false;
#endif
}

void rn_gpui_loom_paint_export_done(
    uint64_t id,
    bool ok,
    const char* text,
    size_t length) {
#if LOOM_RENDERER
  ExportDone done;
  {
    std::lock_guard<std::mutex> lock(exportsMutex);
    const auto found = exports.find(id);
    if (found == exports.end()) {
      return;
    }
    done = std::move(found->second);
    exports.erase(found);
  }
  done(ok, std::string(text, length));
#else
  (void)id, (void)ok, (void)text, (void)length;
#endif
}

} // extern "C"

#if LOOM_RENDERER
namespace facebook::react {
void loomRegisterPaint();
}
#endif

namespace rngpui {

void rn_gpui_install_loom_paint_module() {
#if LOOM_RENDERER
  // The Rust side installs itself before the runtime starts.
  if (invalidateView == nullptr) {
    return;
  }
  LoomPaint::setInvalidator(
      [](facebook::react::Tag tag) { invalidateView(tag); });
  LoomPaint::setClockDriver([] { requestFrames("loom-paint", true); });
  LoomPaint::setExportHandler([](std::vector<float> frame,
                                 int width,
                                 int height,
                                 double scale,
                                 std::string format,
                                 double quality,
                                 ExportDone done) {
    static std::atomic<uint64_t> next{1};
    const uint64_t id = next.fetch_add(1);
    {
      std::lock_guard<std::mutex> lock(exportsMutex);
      exports.emplace(id, std::move(done));
    }
    exportView(
        id, frame.data(), frame.size(), width, height, scale, format == "jpeg", quality);
  });
  registerFrameCallback([](double) { frame(); });
  facebook::react::loomRegisterPaint();
#endif
}

} // namespace rngpui
