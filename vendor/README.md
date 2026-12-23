# Vendored crates

The [workspace patch](../Cargo.toml) applies when building from this checkout. Keep the vendored implementation, upstream licence files and any notices together. For the submitted apps, see [third-party notices and source downloads](https://slothkiwistudio.com/openmacro/credits/).

## dioxus-desktop 0.7.10

This is [dioxus-desktop 0.7.10](https://docs.rs/crate/dioxus-desktop/0.7.10/source/) with target-specific mobile dependencies in `Cargo.toml`, a conditional Wry re-export in `src/lib.rs` and the matching Android binding in `src/mobile.rs`. The manifest also suppresses unused-code warnings for this local copy. Desktop retains the published versions.

### iPhone

With the iOS 27 SDK, the app must use UIKit's scene life cycle. Tao 0.37 and the single-scene manifest in the app’s `Dioxus.toml` provide it. See [DioxusLabs/dioxus#5893](https://github.com/DioxusLabs/dioxus/pull/5893) and [the original issue](https://github.com/DioxusLabs/dioxus/issues/5853).

### Android

Tao 0.34 calls [getCurrentWindowMetrics](https://developer.android.com/reference/android/view/WindowManager#getCurrentWindowMetrics()) even on Android 8–10. The method arrived in API 30. On an Android 9 emulator that call terminated the app before setup.

- [Tao 0.35.3](https://docs.rs/crate/tao/0.35.3/source/src/platform_impl/android/mod.rs) uses display metrics on older phones. Pair it with [Wry 0.55.1](https://docs.rs/crate/wry/0.55.1/source/src/android/kotlin/WryActivity.kt). Its generated Kotlin calls JNI through the `Rust` object. Android uses the protocol feature without the optional Linux WebKit dependencies.
- Wry starts the Rust worker before completing activity registration. The app waits for the end of `MainActivity.onCreate` before opening its first window. The UI thread stays available. The application context is initialised once for Dioxus assets and local storage. JNI actions use a weak reference to the current activity.
- When switching between versions that generate different Kotlin files, start with a clean generated Android project. Rebuild the [independent APK](../docs/DEVELOPMENT.md#android) and [local Play test bundle](../docs/DEVELOPMENT.md#google-play-bundle). Test cold starts, leaving and reopening the app, file selection, permissions, location and feedback on older and current devices.

### Removing the patch

Update Dioxus when its Android and iOS versions cover both cases. Check who initialises `ndk-context` before removing the glue. It must be initialised exactly once. Recheck the generated Android bindings and the iOS scene manifest. Remove the `[patch.crates-io]` entry, the workspace exclusion and this copy together after verifying both platforms.

The Dioxus authors license dioxus-desktop under MIT OR Apache-2.0.
