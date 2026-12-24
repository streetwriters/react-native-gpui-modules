# Changelog

All notable changes to `@react-native-gpui/spellcheck` are listed here. Each version's section becomes the notes of its GitHub release.

## Unreleased

- Supports React Native 0.89 as well as 0.87.

## 0.0.2 - 2026-11-30

- Keep the app dictionary in `$RN_GPUI_APP_DATA_DIR/<app>/` when `RN_GPUI_APP_DATA_DIR` is set and non-empty, so several copies of an app can run with separate data.
- Published from CI through npm trusted publishing (OIDC) instead of an npm token.

## 0.0.1 - 2026-11-12

- First version: `getLanguages()`, `check()`, `suggest()` and `ignore()` through the system spell checker on macOS, and an app dictionary (`learn()`, `forget()`, `getLearnedWords()`) kept in a file under the app's support directory.
