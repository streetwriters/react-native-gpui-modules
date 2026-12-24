# Changelog

All notable changes to `@react-native-gpui/updater` are listed here. Each version's section becomes the notes of its GitHub release.

## Unreleased

- Supports React Native 0.89 as well as 0.87.

## 0.0.2 - 2026-11-30

- Download updates under `$RN_GPUI_APP_DATA_DIR/cache/<app>/updates` when `RN_GPUI_APP_DATA_DIR` is set and non-empty.
- Published from CI through npm trusted publishing (OIDC) instead of an npm token.

## 0.0.1 - 2026-11-12

- First version.
- Check an electron-builder style release feed on a release track, with an option to accept older versions.
- Download the archive with progress and cancel, and verify its SHA-512.
- Install by replacing the app bundle after the app quits, and start the new version. The update must be a valid build of the same app, with the same signing team when the app is signed.
- macOS only.
