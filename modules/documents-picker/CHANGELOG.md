# Changelog

All notable changes to `@react-native-gpui/documents-picker` are listed here. Each version's section becomes the notes of its GitHub release.

## Unreleased

- Supports React Native 0.89 as well as 0.87.

## 11.0.1 - 2026-11-30

- `keepLocalCopy` copies into `$RN_GPUI_APP_DATA_DIR/<id>` (`documentDirectory`) or `$RN_GPUI_APP_DATA_DIR/cache/<id>` (`cachesDirectory`) when `RN_GPUI_APP_DATA_DIR` is set and non-empty.
- Published from CI through npm trusted publishing (OIDC) instead of an npm token.

## 11.0.0 - 2026-11-12

- Add the desktop native module for `@react-native-documents/picker` 11.0: `pick`, `pickDirectory`, `saveDocuments`, `keepLocalCopy`, `isKnownType` and the release functions.
