import path from 'node:path';
import { launchApp, type DesktopApp } from '@react-native-gpui/testing';

let current: DesktopApp | undefined;

const bundle =
  process.env.RN_GPUI_TEST_BUNDLE ?? path.resolve('desktop/build/index.bundle');

export async function launch(module: string, { animations = false } = {}) {
  await closeApp();
  current = await launchApp({
    bundle,
    env: {
      RN_GPUI_MODULE: module,
      RN_GPUI_BUNDLE: bundle,
      RN_GPUI_DEV_PORT: '1',
      RN_GPUI_WINDOW_STATE: path.resolve(`.local/e2e-${module}.json`),
    },
    disableAnimations: !animations,
    logFile: process.env.RN_GPUI_E2E_LOG,
    offscreen: true,
  });
  await current.setWindowSize(1024, 768);
  return current;
}

export async function closeApp() {
  await current?.close();
  current = undefined;
}
