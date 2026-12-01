# Vendored crates

## dioxus-desktop 0.7.10

The published [dioxus-desktop 0.7.10](https://crates.io/crates/dioxus-desktop/0.7.10), unchanged except for two things in its `Cargo.toml`:
- On iOS it uses tao 0.37 instead of 0.34.
- Its unused-code warnings are hidden. Cargo hides them for crates.io dependencies, but not for a local copy like this one.

**Why:** apps built with the iOS 27 SDK (Xcode 27) must use UIKit's scene life cycle, or iOS refuses to launch them ("UIScene life cycle is required for apps built with this SDK"). tao 0.34 has no scene support; tao 0.37 does. Android stays on tao 0.34, whose JNI entry points match what wry 0.53 calls. The app's `Dioxus.toml` adds the single-scene `UIApplicationSceneManifest` that goes with it.

**Source:** this is the change in [DioxusLabs/dioxus#5893](https://github.com/DioxusLabs/dioxus/pull/5893), for the bug [DioxusLabs/dioxus#5853](https://github.com/DioxusLabs/dioxus/issues/5853).

**Removing it:** once a Dioxus 0.7 release includes the fix:
1. Delete this folder.
2. Remove the `[patch.crates-io]` entry and `exclude = ["vendor"]` from the workspace `Cargo.toml`.
3. Update Dioxus.

**Licence:** dioxus-desktop is licensed MIT OR Apache-2.0 by the Dioxus authors.
