// Registers `@react-native-loom/motion`. A desktop has no motion sensors: its
// values stay 0, as they do on a device without them.
#include "GpuiModules.h"

#if LOOM_RENDERER
#include <react/renderer/loom/motion/LoomMotion.h>
#endif

namespace rngpui {

void rn_gpui_install_loom_motion_module() {
#if LOOM_RENDERER
  facebook::react::loom_motion::registerModule();
#endif
}

} // namespace rngpui
