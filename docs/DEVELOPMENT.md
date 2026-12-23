# Development

These commands run from the root of the public repository. Start with [the web preview](#build-and-test) for a disposable diary, [Android](#android) for a local APK or [iOS](#ios) for a simulator. See [Contributing](../CONTRIBUTING.md) for review expectations.

**Which build am I testing?** This source tree implements the independent app with personal AI providers. The `play-store` feature changes Android update behaviour. It does not add Plus, email sign-in, the store app ID or hosted AI. The [Australian store submissions](RELEASE.md#australian-store-submissions) have separate release code. Keep store-only steps out of local setup.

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

Install stable Rust with rustup, Python 3 with SQLite FTS5 support and the Dioxus CLI used by the [release workflow](../.github/workflows/release.yml). Check `dx --version` before installing another copy.

```bash
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.10 --locked
dx serve --package openmacro-app --platform web --port 8133 --addr 127.0.0.1 --open false
```

Wait for **Build completed successfully** and open `http://127.0.0.1:8133/` in your browser. The server may respond while Rust is still compiling. In this checkout, choose **Explore with demo data** on first launch or **More → Backup and export → Replace with demo data** to populate the web diary. Reloading starts over. The browser has a sample catalogue and holds the diary in memory. Mobile apps use local storage and offer backup restore.

### Local checks

The [CI workflow](../.github/workflows/ci.yml) covers formatting, packaging tests, Clippy, Rust tests, WebAssembly and iOS. These commands also enforce the checked-in lockfile.

```bash
cargo fmt --all --check
python3 -m unittest discover -s scripts
cargo clippy --locked --all-targets -- -D warnings
TZ=UTC cargo test --locked
cargo check --locked -p openmacro-app --target wasm32-unknown-unknown
```

**Time zones.** The [backup filename test](../crates/openmacro-app/src/backup.rs) uses noon UTC on 15 October 2026 and expects 15 October. The filename uses local time, so that instant falls on 16 October in Auckland. `TZ=UTC` applies to that command only in a POSIX shell. To investigate the local date, run `cargo test --locked -p openmacro-app backup::tests::round_trips_and_summarises` without the prefix.

On a Mac with [Xcode](#ios), also run the simulator compile check. This checks the iOS-only Rust code without installing the app.

```bash
rustup target add aarch64-apple-ios-sim
cargo clippy --locked -p openmacro-app --target aarch64-apple-ios-sim --no-default-features --features mobile -- -D warnings
```

### Browser checks

Leave the [web preview](#build-and-test) running. In a second terminal at the same repository root, use Node.js, Chrome and Puppeteer Core. Supply the Chrome executable for your platform. This example uses macOS and an isolated dependency directory.

```bash
work=$(mktemp -d)
npm install --prefix "$work" puppeteer-core@25.19.0
export NODE_PATH="$work/node_modules"
export CHROME="/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
for check in scripts/check-*.cjs; do
  node "$check" || break
done
```

The scripts open disposable browser profiles on port 8133 and use the example diary. The loop stops at the first failure. Read its output and run any remaining checks after addressing the failure. If the first navigation times out, wait for compilation to finish and rerun the affected script. [Record the nearby demo](../promo/nearby/README.md#record-locally) with the same setup.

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

- **Manifest and activity.** `crates/openmacro-app/android/` holds the Android manifest and `MainActivity.kt`, which replace the ones `dx` generates. `MainActivity.kt` has the Health Connect bridge and the app's HTTP bridge for AI logging.
- **Icon.** Edit the Open Spoon artwork in `crates/openmacro-app/assets/open-spoon.svg`, then run `python3 scripts/make-android-icons.py` with Pillow and resvg-py installed. It writes the Android launcher icons, including the themed-icon layer for Android 13+, the iOS icon, the app's favicon, and the rounded icon in `docs/images/` and `promo/tour/assets/`. `docs/images/social-preview.png` has the icon in it too and is updated by hand.

### Google Play bundle

This is a **local packaging exercise**. [`scripts/android-play.sh`](../scripts/android-play.sh) produces an unsigned arm64 AAB from both [SQLite catalogues](FOOD_DATA.md). Its [preflight](../scripts/check-play.py) expects `dev.openmacro.app`, the same ID as the independent Android app. Use a disposable emulator to avoid a signature conflict with a real diary. The submitted Play ID is `dev.openmacro.play`. **Do not upload this local bundle as a store update.**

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
- The script neither signs nor uploads. Follow the [separate release checklist](RELEASE.md#before-the-next-submission) for the actual store candidate. Keep signing keys and credentials outside Git.

## iOS

**Prerequisites**

1. On a Mac, install Xcode. Open it once to accept its licence and install the iOS platform (the Simulator).
2. Add the Rust targets.

   ```bash
   rustup target add aarch64-apple-ios-sim aarch64-apple-ios
   ```

The script uses `/Applications/Xcode.app` by default. Set `DEVELOPER_DIR` to use a different Xcode installation.

**Build locally**

```bash
scripts/ios-app.sh sim
```

The script assembles the icon, launch colour, plist and bundle in `target/ios/sim-debug/OpenMacro.app`. With one dedicated simulator already booted, install the debug build there. Use a separate simulator if the store edition is installed, since the bundle IDs match.

```bash
xcrun simctl install booted target/ios/sim-debug/OpenMacro.app
xcrun simctl launch booted dev.openmacro.app
```

The development build falls back to samples if the databases are absent. For [release packaging checks](APP_STORE.md#build-and-inspect), supply both [databases](FOOD_DATA.md). Build simulator and device variants sequentially.

### iOS source notes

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

The local script leaves distribution signing and upload to the publisher. See the [iPhone checklist](APP_STORE.md).

`scripts/make-android-icons.py` also draws the iOS icon.

## Releasing

This workflow publishes **Android APKs on GitHub**. [Store publishing](RELEASE.md) is separate.

1. Update `crates/openmacro-app/Cargo.toml` and `Cargo.lock`, the README, feature guide and release notes. Run the tests and both GitHub preflights above. Check an upgrade from the last published build with a sample diary and a separate test signing identity.
2. Check the numeric version with `scripts/version-code.sh`. The formula is major × 10,000 + minor × 100 + patch. Minor and patch must each be under 100. Version 0.13.1 is build 1301. The iPhone script uses the same default. The iPhone script accepts `OPENMACRO_BUILD_NUMBER` to override that default. The public Android scripts derive the code from Cargo. Keep the independent version code separate from the [store upload numbers](RELEASE.md#australian-store-submissions).
3. Merge the reviewed changes. Confirm the tested commit matches the intended release tree and CI is green. Prepare concise notes in a file outside the checkout. The update card shows the first few lines as plain text. The workflow appends installation links and source credits.
4. From that clean merged checkout, verify the commit, version and notes before pushing the single annotated tag. **Pushing the tag starts public distribution.** Documentation changes use an ordinary branch and pull request. Never tag a documentation change to run CI.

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
