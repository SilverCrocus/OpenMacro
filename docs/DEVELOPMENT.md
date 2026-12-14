# Development

How to build, test and release OpenMacro. For how to contribute, see [CONTRIBUTING.md](../CONTRIBUTING.md).

For store distribution, start with the [mobile launch checklist](RELEASE.md) and the [listing and screenshot guide](STORE_LISTING.md). The GitHub release workflow below is separate.

## Layout

| Crate | What it is |
|---|---|
| [`openmacro-core`](../crates/openmacro-core) | The maths and models, with no I/O. Covers 55 nutrients, foods and servings, recipes, BMR equations, trend weight, adaptive expenditure (a Kalman-style estimator with an uncertainty band), goal-driven targets, weekly calorie shifting, macro splits, check-ins, micronutrient reference targets and body measurements. |
| [`openmacro-store`](../crates/openmacro-store) | SQLite storage on the device, with schema migrations and whole-database snapshots for backups. |
| [`openmacro-foods`](../crates/openmacro-foods) | Full-text search over foods from USDA, the Australian AFCD and Open Food Facts. See [FOOD_DATA.md](FOOD_DATA.md). |
| [`openmacro-ai`](../crates/openmacro-ai) | AI logging: builds each provider's request, reads its reply and provides a separate experimental matcher for evaluation. Also holds the `food-photo-eval` tool ([AI_PHOTO_EVAL.md](AI_PHOTO_EVAL.md)). |
| [`openmacro-app`](../crates/openmacro-app) | The [Dioxus](https://dioxuslabs.com) app: Android, iOS and a web preview. |

Design notes: [ARCHITECTURE.md](ARCHITECTURE.md), [ALGORITHMS.md](ALGORITHMS.md) and [FEATURES.md](FEATURES.md).

## Build and test

You need Rust (stable) and the Dioxus CLI 0.7 (`dx`). Install it with `cargo install dioxus-cli --version 0.7.10`, or download a prebuilt binary from the Dioxus releases page.

```bash
cargo fmt --all --check
python3 -m unittest discover -s scripts
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
dx serve --package openmacro-app --platform web
```

The web preview runs in your browser and keeps data in memory only. Tap **Explore with demo data** at first launch or **More → Backup and export → Replace with demo data** for a filled-in account. Reload for another clean setup. Native builds keep the user's history separate and offer backup restore.

Use Python 3 with SQLite FTS5 for the package tests. CI also checks the web target and, on a Mac, the iOS build.

```bash
cargo check -p openmacro-app --target wasm32-unknown-unknown
cargo clippy -p openmacro-app --target aarch64-apple-ios-sim --no-default-features --features mobile -- -D warnings
```

The iOS check needs a Mac with Xcode (see [iOS](#ios)).

For the browser checks, use the [Chrome and Puppeteer Core setup](../promo/nearby/README.md#record-locally) and serve the web preview on port 8133. These checks use a disposable diary.

```bash
dx serve --package openmacro-app --platform web --port 8133 --open false
# In a second terminal
for check in scripts/check-*.cjs; do
  node "$check" || break
done
```

Run individual checks with `node scripts/check-logging-flow.cjs`, for example. That check follows a daily chart reading through Log, a paused plate, the calendar and Undo. The overnight check changes the clock inside its own browser page. The camera check uses a simulated camera and local requests.

Run `node scripts/check-sheet-focus.cjs` to check Tab, Shift + Tab and Escape with a calendar, a meal review and a paused draft. When testing Android Back, check that closing a nested sheet leaves its parent open.

On Android, open Search with enough recent foods to scroll and a suggested meal whose name wraps onto two lines. Scroll down and back up, open **Repeat a meal → View all** and return, then type and clear a search. The field should stay clear and the meal should appear once above **Recent**. Compare screenshots with software and host graphics. The card can appear twice even when its layout bounds are correct.

In the portion editor, enter **1 / 2** at the original key positions. The number keys should stay still while the amount is incomplete. Check the same sequence when editing an entry. On iPhone, the nutrient list should scroll behind the keypad without showing below it.

The compact layout check enlarges labels to 150% and reduces the viewport height to simulate a keyboard. On Android, also try Quick Add with a staged meal and the system keyboard. Move between the name, energy and macro fields. The focused field should stay visible and the plate should return when the keyboard closes.

In **More → Display**, choose **System**. Add a portion to the plate, start typing a Quick Add name and switch Android’s dark theme on and off. Change the system font size, bold text and display size. The screen should follow the theme and keep the plate and typed values. Finish logging, then undo and compare the diary. Repeat with a fixed app theme and confirm it stays fixed.

On Dashboard, change the system text size between 100%, 150% and 200%. Check the date, totals, macros and seven day labels. Tap a day and return to Dashboard. `scripts/check-compact.cjs` also checks both layouts on a single mounted page.

<p>
  <img width="225" alt="One suggested meal with a two-line title above Recent on Android" src="screenshots/search-recent.png">
  <img width="225" alt="All three diary statuses and the navigation bar at 150% text size on Android" src="screenshots/compact-log.png">
  <img width="225" alt="Quick Add name field above the Android keyboard with 150% text size" src="screenshots/compact-keyboard.png">
</p>

If a branch switch leaves the web preview showing old styles, stop the preview, move the generated `target/dx/open-macro/debug/web/public` directory aside and start it again.

## Android

Android 8 and later need an enabled, updated Android System WebView or Chrome. The interpreter uses [optional chaining](https://v8.dev/features/optional-chaining). When the provider is missing or older than version 80, a native screen explains how to update it without clearing the diary.

The [Android dependency patch](../vendor/README.md#android) pairs Tao and Wry. Android 8 cannot load [RELR relocations](https://android.googlesource.com/platform/bionic/%2B/refs/heads/main/android-changes-for-ndk-developers.md). Both distribution paths check the packaged libraries for compatible relocations and 16 KB alignment.

Use JDK 21 and set `JAVA_HOME`, `ANDROID_HOME` and `ANDROID_NDK_HOME`. A tested setup uses Dioxus CLI 0.7.10 and NDK 29. Install Android command-line tools, platform-tools and the platform Health Connect compiles against. Build [foods.db](FOOD_DATA.md) first. Put both SQLite files in `crates/openmacro-app/assets/` to test the release path.

```bash
sdkmanager "platforms;android-35" "build-tools;36.0.0" "platform-tools" "ndk;29.0.14206865"
rustup target add aarch64-linux-android x86_64-linux-android
scripts/android-apk.sh aarch64-linux-android
```

The default command compiles Rust with optimisations and packages a debug APK for local testing. It prints the path at the end. Use `adb install -r` with that file on a test device. Substitute `x86_64-linux-android` for a 64-bit Intel emulator. Use a separate emulator or device for the official GitHub build because its signing identity differs.

To build and verify an **unsigned production APK** with the GitHub updater, run the following commands sequentially. Both targets reuse the same generated Gradle project. A release requires both database inputs.

```bash
scripts/android-apk.sh --release aarch64-linux-android target/unsigned-arm64-v8a.apk
python3 scripts/github_apk.py target/unsigned-arm64-v8a.apk arm64-v8a
scripts/android-apk.sh --release x86_64-linux-android target/unsigned-x86_64.apk
python3 scripts/github_apk.py target/unsigned-x86_64.apk x86_64
```

The release variant applies the launcher artwork, version code, JNI keep rules and loopback network policy. The preflight reads the manifest with `apkanalyzer` and checks the release flags, CPU and native libraries, updater, absence of the development palette preview and [packaged catalogues](FOOD_DATA.md#inspect-a-released-catalogue).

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

This workflow publishes **Android APKs on GitHub**. [Store publishing](RELEASE.md) is separate.

1. Update `crates/openmacro-app/Cargo.toml` and `Cargo.lock`, the README, feature guide and release notes. Run the tests and both GitHub preflights above. Check an upgrade from the last published build with a sample diary and a separate test signing identity.
2. Check the numeric version with `scripts/version-code.sh`. The formula is major × 10,000 + minor × 100 + patch. Minor and patch must each be under 100. Version 0.13.1 is build 1301. The iPhone script uses the same default. Set `OPENMACRO_BUILD_NUMBER` for subsequent store uploads of the same marketing version.
3. Merge the reviewed changes. Confirm the tested commit matches the intended release tree and CI is green. Prepare concise notes in a file outside the checkout. The update card shows the first few lines as plain text. The workflow appends installation links and source credits.
4. From that clean merged checkout, verify the commit, version and notes before pushing the single annotated tag. Pushing it starts public distribution.

```bash
git fetch origin main --tags
commit=$(git rev-parse origin/main)
version=$(git show "$commit:crates/openmacro-app/Cargo.toml" | sed -n 's/^version = "\(.*\)"$/\1/p' | head -1)
scripts/version-code.sh "$version"
git show -s --oneline "$commit"
git tag -a "v$version" --cleanup=verbatim -F /path/to/release-notes.md "$commit"
git tag --list --format='%(contents)' "v$version"
git push origin "refs/tags/v$version"
```

5. Follow the [Release workflow](../.github/workflows/release.yml). It checks the tag and notes, builds the food and places catalogues, packages both architectures, verifies them, signs with the existing Android key and checks its certificate. It publishes both APKs and `SHA256SUMS`. Keep the signing material in the existing repository secrets.
6. Check the latest public release, download both assets, [verify each checksum and signer](../SECURITY.md#verify-an-android-download), then install over the previous official APK on a test device. Compare exported records, confirm the displayed version and check for updates again. Keep personal diaries and signing material out of build logs and issues.
7. If an external service fails, rerun the same job. A change to app code, packaging scripts or build inputs needs a new version and tag. Never move a release tag or silently replace a package.

### Retrying an unpublished tag after a workflow fix

GitHub reruns use the workflow from the original ref. If the failure is in the release workflow itself, merge the tested workflow repair on `main` first. Compare the tag with `main` and confirm the release is absent, including drafts. Only changes to `.github/workflows/release.yml` and this guide are allowed. The manual run requires an annotated tag on the history of `main`. It checks out the original tagged source before building.

```bash
git fetch origin main --tags
git diff --stat "v$version" origin/main
gh workflow run release.yml --ref main -f retry_tag="v$version"
```

Monitor the new run and repeat the download and upgrade checks. The release job uses `apksigner verify --print-certs-pem`, requires a single certificate and compares the SHA-256 of its DER bytes with the existing public fingerprint. This avoids depending on the signer label printed by a particular SDK.
