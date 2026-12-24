# Changelog

All notable changes to `@react-native-gpui/worklets` are listed here. Each version's section becomes the notes of its GitHub release.

## Unreleased

- Supports `react-native-worklets` 0.15.x in place of 0.13.x, on React Native 0.87 and 0.89. Jobs scheduled on the UI thread run in the order they were scheduled, as on iOS.
- `patch-sources.mjs` can put other files in the place of an upstream package's sources before it applies the patch.

## 0.13.0-alpha.2 - 2026-11-30

- Published from CI through npm trusted publishing (OIDC) instead of an npm token.

## 0.13.0-alpha.1 - 2026-11-12

- Added a hook that runs after each frame's animation callbacks, which Reanimated uses to apply its pending updates.

## 0.13.0-alpha.0 - 2026-11-01

- First release, for `react-native-worklets` 0.13.x.
- Runs worklets on desktop, driven by the renderer's frame clock.
- Works with the npm release of `react-native-worklets`: the C++ fixes it needs for MSVC and Linux are applied to a copy in the build directory.
