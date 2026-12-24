# Changelog

All notable changes to `@react-native-gpui/reanimated` are listed here. Each version's section becomes the notes of its GitHub release.

## Unreleased

- Supports `react-native-reanimated` 4.9.x with Worklets 0.15.x in place of 4.7.x, on React Native 0.87 and 0.89.
- Works with the Loom renderer on React Native 0.89, layout animations, shared transitions and CSS transitions included. It builds in the adapter Loom has for Reanimated.
- Registers Reanimated's `REASharedTransitionBoundary` component, which shared element transitions need.

## 4.7.0-alpha.2 - 2026-11-30

- Builds with MSVC 14.51 (Visual Studio 18): the members of the resolvable transform interpolator are defined in the class body, since that compiler cannot match their out-of-line definitions.
- Published from CI through npm trusted publishing (OIDC) instead of an npm token.

## 4.7.0-alpha.1 - 2026-11-12

- CSS transitions and animations now run: the registries' updates are applied after every frame, as the display link does on iOS, where before nothing applied them and a transition or keyframe animation never changed what was painted. Needs a prebuilt runtime built with the change.

## 4.7.0-alpha.0 - 2026-11-01

- First release, for `react-native-reanimated` 4.7.x with Worklets 0.13.x.
- Animations, layout animations and CSS animations on desktop.
- Works with the npm release of `react-native-reanimated`: the C++ fixes it needs for MSVC and Linux are applied to a copy in the build directory. UI props update synchronously on Linux, as on iOS.
