# Development

How to build, test and release OpenMacro. For how to contribute, see [CONTRIBUTING.md](../CONTRIBUTING.md).

For store distribution, start with the [mobile launch checklist](RELEASE.md) and the [listing and screenshot guide](STORE_LISTING.md). The GitHub release workflow below is separate.

## Layout

| Crate | What it is |
|---|---|
| [`openmacro-core`](../crates/openmacro-core) | The maths and models, with no I/O. Covers 55 nutrients, foods and servings, recipes, BMR equations, trend weight, adaptive expenditure (a Kalman-style estimator with an uncertainty band), goal-driven targets, weekly calorie shifting, macro splits, check-ins, micronutrient reference targets and body measurements. |
| [`openmacro-store`](../crates/openmacro-store) | SQLite storage on the device, with schema migrations and whole-database snapshots for backups. |
| [`openmacro-foods`](../crates/openmacro-foods) | Full-text search over foods from USDA, the Australian AFCD and Open Food Facts. See [FOOD_DATA.md](FOOD_DATA.md). |
| [`openmacro-ai`](../crates/openmacro-ai) | AI logging: builds each provider's request, reads its reply, and matches foods to the database. Also holds the `food-photo-eval` tool ([AI_PHOTO_EVAL.md](AI_PHOTO_EVAL.md)). |
| [`openmacro-app`](../crates/openmacro-app) | The [Dioxus](https://dioxuslabs.com) app: Android, iOS and a web preview. |

Design notes: [ARCHITECTURE.md](ARCHITECTURE.md), [ALGORITHMS.md](ALGORITHMS.md) and [FEATURES.md](FEATURES.md).

## Build and test

You need Rust (stable) and the Dioxus CLI 0.7 (`dx`). Install it with `cargo install dioxus-cli --version 0.7.10`, or download a prebuilt binary from the Dioxus releases page.

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all --check
dx serve --package openmacro-app --platform web
```

The web preview runs in your browser and keeps data in memory only. Tap **Explore with demo data** at first launch or **More → Backup and export → Replace with demo data** for a filled-in account. Reload for another clean setup. Native builds keep the user's history separate and offer backup restore.

CI runs the same checks, plus checks of the web (wasm) and iOS builds:

```bash
cargo check -p openmacro-app --target wasm32-unknown-unknown
cargo clippy -p openmacro-app --target aarch64-apple-ios-sim --no-default-features --features mobile -- -D warnings
```

The iOS check needs a Mac with Xcode (see [iOS](#ios)).

## Android

Android 8 and later need an enabled, updated Android System WebView or Chrome. The interpreter uses [optional chaining](https://v8.dev/features/optional-chaining). When the provider is missing or older than version 80, a native screen explains how to update it without clearing the diary.

The [Android dependency patch](../vendor/README.md#android) pairs Tao and Wry. Android 8 cannot load [RELR relocations](https://android.googlesource.com/platform/bionic/%2B/refs/heads/main/android-changes-for-ndk-developers.md). Both distribution paths check the packaged libraries for compatible relocations and 16 KB alignment.

Set `ANDROID_HOME`, `ANDROID_NDK_HOME` and `JAVA_HOME` (JDK 17+). The build needs Android SDK platform 35, which the Health Connect library compiles against:

```bash
sdkmanager "platforms;android-35"
```

Then build:

```bash
scripts/android-apk.sh aarch64-linux-android
```

It builds with `dx` in release mode with the bundled food database, so build `foods.db` first (see [FOOD_DATA.md](FOOD_DATA.md)). It then swaps in the OpenMacro launcher icon and sets the version code, neither of which `dx` can set itself, and prints the APK's path. Install the APK with `adb install -r <apk>`. Use `x86_64-linux-android` for the emulator.

- **Manifest and activity:** `crates/openmacro-app/android/` holds the Android manifest and `MainActivity.kt`, which replace the ones `dx` generates. `MainActivity.kt` has the Health Connect bridge and the app's HTTP bridge for AI logging.
- **Icon**. Edit the Open Spoon artwork in `crates/openmacro-app/assets/open-spoon.svg`, then run `python3 scripts/make-android-icons.py` with Pillow and resvg-py installed. It writes the Android launcher icons, including the themed-icon layer for Android 13+, the iOS icon, the app's favicon, and the rounded icon in `docs/images/` and `promo/tour/assets/`. `docs/images/social-preview.png` has the icon in it too and is updated by hand.

### Google Play bundle

Use the release script for the store. It builds a separate unsigned arm64 AAB from both [food](FOOD_DATA.md) and [restaurant](EAT_OUT_NEAR_ME.md) databases. The normal GitHub APK keeps its own updater. Both channels currently share the package name. Plan the signing key and test upgrades before switching channels or publishing a higher version code. See [Android app signing](https://developer.android.com/studio/publish/app-signing).

Install the [official bundletool JAR](https://developer.android.com/tools/bundletool) and use a matching NDK, SDK, JDK and Dioxus CLI. Set `BUNDLETOOL_JAR` for automatic verification or run the last step separately.

```bash
sdkmanager "platforms;android-35" "platforms;android-36" "build-tools;36.0.0"
rustup target add aarch64-linux-android
export BUNDLETOOL_JAR=/path/to/bundletool-all.jar
scripts/android-play.sh
python3 scripts/check-play.py target/openmacro-play.aab
```

- The `play-store` feature removes GitHub update checks, downloads and installation from Rust. The script also removes the [installer permission](https://support.google.com/googleplay/android-developer/answer/12085295?hl=en) from the generated manifest and packages the release variant. A plain `dx build` is insufficient.
- The staged Gradle project uses [API 36](https://developer.android.com/google/play/requirements/target-sdk) and [AGP 8.13](https://developer.android.com/build/releases/agp-8-13-0-release-notes). The script strips only its own copy of the native library. Retain the matching symbols in the generated dx project for diagnosing crashes. Avoid running two Android builds at once because dx shares one output folder.
- Dioxus sends UI updates through an in-process loopback WebSocket. Only 127.0.0.1 gets a cleartext exception. Removing it can leave a blank WebView despite a valid bundle. See [Android network security configuration](https://developer.android.com/privacy-and-security/security-config).
- Check the merged manifest, version, [bundled databases](RELEASE.md#build-and-verify), release flags and [16 KB alignment](https://developer.android.com/guide/practices/page-sizes) with the preflight script. Exercise a bundletool-generated APK on a clean test device and an upgrade. Test system bars, keyboard, camera denial, manual search, offline restart, Health Connect and backup export. Play builds opt out of automatic Android backup. Use **More → Backup and export** before changing devices.
- The script has no upload key or publishing step. Use a private upload key and Play's internal testing track once the publisher account is ready. Keep keys and passwords out of the repository. Check the signed build and Play's pre-launch report before rollout.

## iOS

**Setup:**
1. On a Mac, install Xcode. Open it once to accept its licence and install the iOS platform (the Simulator).
2. Add the Rust targets:

   ```bash
   rustup target add aarch64-apple-ios-sim aarch64-apple-ios
   ```

The build uses `/Applications/Xcode.app` even if `xcode-select` points at the Command Line Tools; set `DEVELOPER_DIR` to use another Xcode.

**Build:**

```bash
scripts/ios-app.sh sim             # the iOS Simulator (Apple silicon)
scripts/ios-app.sh device --release  # an iPhone
python3 scripts/check-ios.py target/ios/device-release/OpenMacro.app
```

The script builds with `dx` and prints the app's path. It bundles the food and places databases when `crates/openmacro-app/assets/foods.db` and `places.db` exist (see [FOOD_DATA.md](FOOD_DATA.md)). Then it fills in what `dx` can't:
- the icon and the launch screen's colour, compiled from `crates/openmacro-app/ios/Assets.xcassets` with Xcode's `actool`;
- in `Info.plist`: a plain launch screen in the app's background colour, iPhone only, portrait only, and iOS 15 or later (the web view's camera needs 14.3).

**Run it in the Simulator:**

```bash
xcrun simctl install booted <app path>
xcrun simctl launch booted dev.openmacro.app
```

**Where things live in the code:**
- **iOS 27:** apps built with the iOS 27 SDK must use UIKit's scene life cycle, which Dioxus 0.7.10's window library (tao 0.34) lacks. Until a Dioxus release fixes it, the workspace patches in a copy of dioxus-desktop that uses tao 0.37 on iOS; see [vendor/README.md](../vendor/README.md). `Dioxus.toml` declares the single scene.
- **Info.plist entries:** `[ios.plist]` in `crates/openmacro-app/Dioxus.toml` adds file sharing and the export-compliance answer. `[permissions.camera]` sets the camera prompt's text.
- **Device-specific code:** `cfg(target_os = "ios")`:
  - in `persist.rs` and `ios_storage.rs`, how the diary, AI connection and exports are marked to skip automatic backups
  - in `food_search.rs` and `places.rs`, how the read-only databases open directly from the app bundle
  - in `export.rs`, where exports and backups are saved (the app's Documents folder, which the Files app shows).
- **AI requests:** sent by the web view's `fetch`, as in the web preview. The services must allow cross-site calls from the app's `dioxus://index.html` origin.
  - **Checked:** Gemini, OpenRouter, OpenAI and Anthropic all allow them (checked in November 2026).
  - Custom providers need HTTPS. Only 127.0.0.1 on this device accepts HTTP in the settings. Check iOS transport and cross-origin restrictions with the intended service.
- **Health Connect:** hidden on iOS.

**App Store:** signing a device build and getting it to the App Store isn't scripted yet. For that and the rest of the release checklist, see [APP_STORE.md](APP_STORE.md).

**Icon:** `scripts/make-android-icons.py` draws the iOS icon too.

## Releasing

1. Bump `version` in `crates/openmacro-app/Cargo.toml` and commit.
   - The Android version code follows from it: major × 10,000 + minor × 100 + patch, so 0.8.0 is 800 (`scripts/version-code.sh`).
   - Keep minor and patch under 100, so each release's code is higher than the last. Android won't install an update with a lower code, and the Play Store needs a higher one every time.
   - Releases up to 0.8.0 all had code 1. The iPhone script defaults to the same numeric build code. Set `OPENMACRO_BUILD_NUMBER` for subsequent uploads of the same marketing version.
2. Tag with release notes and push:

   ```bash
   git tag -a v0.6.0 -m "What changed in this release"
   git push origin v0.6.0
   ```

3. The [release workflow](../.github/workflows/release.yml) builds the food database, builds and signs the arm64 and x86_64 APKs, and publishes a GitHub Release. Installed apps find the release on their next launch and offer the update.

Releases are signed with the project's release key, which is stored in the repository secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD` and `ANDROID_KEY_ALIAS`. Every update must be signed with the same key.
