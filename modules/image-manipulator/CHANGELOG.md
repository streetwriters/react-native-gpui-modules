# Changelog

All notable changes to `@react-native-gpui/image-manipulator` are listed here. Each version's section becomes the notes of its GitHub release.

## Unreleased

- Supports React Native 0.89 as well as 0.87.

## 0.0.2 - 2026-11-30

- Write results under `$RN_GPUI_APP_DATA_DIR/cache/<app>/ImageManipulator` when `RN_GPUI_APP_DATA_DIR` is set and non-empty.
- Published from CI through npm trusted publishing (OIDC) instead of an npm token.

## 0.0.1 - 2026-11-12

- First version.
- `manipulateAsync` applies crop, resize, rotate and flip actions in order, and encodes JPEG, PNG or lossless WebP, optionally with a base64 copy.
- Reads file paths, `file://` URIs and base64 `data:` URIs, applies a JPEG's EXIF orientation, and flattens transparency onto white for JPEG.
