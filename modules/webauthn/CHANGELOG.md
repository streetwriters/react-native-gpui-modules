# Changelog

All notable changes to `@react-native-gpui/webauthn` are listed here. Each version's section becomes the notes of its GitHub release.

## Unreleased

- Supports React Native 0.89 as well as 0.87.

## 0.0.2 - 2026-11-30

- Published from CI through npm trusted publishing (OIDC) instead of an npm token.

## 0.0.1 - 2026-11-12

- First version: resident credential creation with PIN verification and the PRF (hmac-secret) extension over CTAP2 on USB HID, with ES256 and RS256 offered. The transport is a trait, so the CTAP2 flow is tested against a software authenticator; `installSoftAuthenticator` injects it in debug builds. Real USB keys are unverified.
