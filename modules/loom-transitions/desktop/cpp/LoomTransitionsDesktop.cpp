// What `<ViewTransition>` of `@react-native-loom/transitions` asks of a
// platform, over a C interface to the Rust side of this module. The
// `transition` style is animated by the package itself.
#include "GpuiModules.h"

#include <cstddef>
#include <cstdint>

#if LOOM_RENDERER
#include <react/renderer/loom/transitions/LoomViewTransitions.h>

#include <atomic>
#include <memory>
#include <vector>
#endif

extern "C" {

struct LoomTransitionEntry {
  const char* name;
  size_t nameLength;
  int32_t tag;
  double duration;
  double delay;
  double easing[4];
};

using LoomTransitionStep =
    void (*)(uint64_t id, const LoomTransitionEntry* entries, size_t count);
using LoomTransitionDrop = void (*)(uint64_t id);
}

namespace {

LoomTransitionStep captureViews = nullptr;
LoomTransitionStep animateViews = nullptr;
LoomTransitionDrop dropViews = nullptr;

#if LOOM_RENDERER
using facebook::react::LoomViewTransitions;

/// Names what the Rust side keeps of the old views.
struct Captured {
  uint64_t id;
  explicit Captured(uint64_t value) : id(value) {}
  Captured(const Captured&) = delete;
  Captured& operator=(const Captured&) = delete;
  ~Captured() {
    dropViews(id);
  }
};

void send(
    LoomTransitionStep step,
    uint64_t id,
    const std::vector<LoomViewTransitions::Entry>& entries) {
  std::vector<LoomTransitionEntry> flat;
  flat.reserve(entries.size());
  for (const auto& entry : entries) {
    if (entry.className == "none") {
      continue;
    }
    const auto& easing = entry.easing;
    flat.push_back(
        {entry.name.data(),
         entry.name.size(),
         entry.tag,
         entry.duration,
         entry.delay,
         {easing[0], easing[1], easing[2], easing[3]}});
  }
  step(id, flat.data(), flat.size());
}
#endif

} // namespace

extern "C" void rn_gpui_loom_transitions_install(
    LoomTransitionStep capture,
    LoomTransitionStep animate,
    LoomTransitionDrop drop) {
  captureViews = capture;
  animateViews = animate;
  dropViews = drop;
}

#if LOOM_RENDERER
namespace facebook::react {
void loomRegisterTransitions();
}
#endif

namespace rngpui {

void rn_gpui_install_loom_transitions_module() {
#if LOOM_RENDERER
  // The Rust side installs itself before the runtime starts.
  if (captureViews == nullptr) {
    return;
  }
  LoomViewTransitions::Platform platform;
  platform.capture =
      [](const LoomViewTransitions::Pending& pending) -> std::shared_ptr<void> {
    static std::atomic<uint64_t> next{1};
    const uint64_t id = next.fetch_add(1);
    send(captureViews, id, pending.old);
    return std::make_shared<Captured>(id);
  };
  platform.animate = [](std::shared_ptr<LoomViewTransitions::Pending> pending) {
    if (pending->captured != nullptr) {
      send(
          animateViews,
          static_cast<const Captured*>(pending->captured.get())->id,
          pending->next);
    }
  };
  LoomViewTransitions::setPlatform(std::move(platform));
  facebook::react::loomRegisterTransitions();
#endif
}

} // namespace rngpui
