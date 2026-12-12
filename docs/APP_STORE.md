# App Store release

What's done for the iPhone version, and what's left before it can go to the App Store. For how to build it, see [DEVELOPMENT.md](DEVELOPMENT.md#ios).

## Done in the app

- **Build:**
  - `dx` builds the app for the iOS Simulator and for iPhones (iOS 15 or later). `scripts/ios-app.sh` adds the app icon and launch screen, which `dx` can't.
  - It's built with the iOS 27 SDK, which needs the patched dioxus-desktop in `vendor/` until Dioxus releases the fix.
  - The app launches on the iOS 27.2 Simulator.
- **Tested in the Simulator** (iPhone 18 Pro, iOS 27.2):
  - **Logging:**
    - food search, the plate and logging, with the data still there after the app restarts;
    - Quick Add with the number pad;
    - the hour picker, as the native iOS menu;
    - the food log timeline;
    - barcode lookup by typed code, and the barcode camera (with the Simulator's test feed);
    - the Library.
  - **Eat out** suggestions.
  - **AI:** settings, saving a key into the backup-excluded folder, and a request reaching Gemini (a fake key came back "API key not valid").
  - **Check-in:** the whole weekly check-in, from weigh-in through review to new targets; then the weight trend chart and the Plan tab.
  - **Settings:** light theme and kJ.
  - **Files:** CSV export and backup, which show up in the Files app.
- **Not tested yet:**
  - choosing a file in Restore (the picker opens, but the Simulator's picker didn't take taps);
  - a real AI answer with a real key;
  - a real iPhone.
- **Icon:** `crates/openmacro-app/ios/Assets.xcassets/AppIcon.appiconset/AppIcon.png`, drawn by `scripts/make-android-icons.py` with the other icons.
- **Storage:**
  - **Your data:** the database is in Application Support, which iCloud and computer backups include.
  - **Food database:** in Caches, which backups skip. If iOS clears it to free space, it's copied again from the app.
  - **AI key:** in a folder excluded from backups, as on Android.
- **Export and backup files:** saved to the app's Documents folder. File sharing is on, so the Files app shows it as OpenMacro under On My iPhone. Restoring a backup uses the system file picker.
- **Updates:** the App Store handles them, so the in-app updater (Android only) doesn't show.
- **Health:** Health Connect is Android-only and hidden on iOS. Apple Health is still to do (below).
- **Camera:** barcode scanning and AI photos use the camera through the web view. The permission prompt explains both. Snap the menu (Eat out near me) asks for menu photos through the system photo picker, which on iPhone also offers the camera; they go only to the user's own AI service, like AI logging's photos.
- **Location:** Eat out near me reads it with Core Location, only when the user taps *Use my location*. `NSLocationWhenInUseUsageDescription` explains it. It's used on the phone and never sent anywhere.
- **Map tiles:** the map loads its pictures from OpenFreeMap (tiles.openfreemap.org), so that server sees which area is on screen, as with any online map. No position or identifier is sent. Check Apple's definition of "collected" before answering App Privacy for location; the answer is likely still "Data Not Collected", as the requests are only served in real time.
- **Export compliance:** `ITSAppUsesNonExemptEncryption` is false. The app only uses the encryption built into iOS (HTTPS), so App Store Connect won't ask about it on each upload.

## Before the first TestFlight build

### 1. Signing (in the Apple Developer account)
- Register the bundle ID `dev.openmacro.app` (or change `identifier` in `crates/openmacro-app/Dioxus.toml` first).
- Create an Apple Distribution certificate and an App Store provisioning profile for that ID.
- Build for a device (`scripts/ios-app.sh device`), sign the app with that profile, package it as an `.ipa`, and upload it with Apple's Transporter app or Xcode. This step isn't scripted yet.

### 2. The App Store Connect record
- **Basics:** the app's name (check that "OpenMacro" is free), subtitle and description. Primary category: Health & Fitness.
- **Rating:** answer the age rating questions.
- **Links:** a **privacy policy URL** (required for every app) and a support URL. The privacy policy can say what the README says: no account, data stays on the phone, and AI requests go from the phone straight to the service the user picked, with their own key.
- **App Privacy answers:**
  - **Today:** OpenMacro sends nothing to its developer, and AI requests go straight to a service the user chose, with their own key. That's most likely "Data Not Collected". Check Apple's definitions before answering.
  - **Once the paid AI server exists:** photos and meal descriptions will pass through our server, so the answers change (Health & Fitness and Photos, used for app functionality).
- **Screenshots:** iPhone 6.9" screenshots are required. The Simulator can take them.

### 3. iPhone only, or iPad too
- **If iPad is included:** App Store Connect needs iPad screenshots, and an iPad app must support every orientation unless it opts out of multitasking (`UIRequiresFullScreen`).
- **Suggestion:** ship iPhone-only first. Set the device family to iPhone in the build once we've checked what `dx` writes.

### 4. App Review notes
- **AI is optional and uses the user's own key.** Say so in the review notes, so the reviewer knows the app works fully without one. Give them a test key, or describe the demo data (**More > Replace with demo data**).
- **Health information:** the app gives general nutrition information, not medical advice (Guideline 1.4.1). The About screen and README say so.
- **Apps built on a web view:** Guideline 4.2 asks for app-like functionality. OpenMacro stores data, uses the camera and works offline, so it should be fine.

## After the first release

- **Apple Health (HealthKit):**
  - Read weight and body fat; write the food log, water and weight, as Health Connect does on Android.
  - Needs the HealthKit entitlement, the `NSHealthShareUsageDescription` and `NSHealthUpdateUsageDescription` texts, and a Swift or objc2 bridge where `health.rs` has its Health Connect bridge.
  - **iCloud rule:** Guideline 5.1.3 says apps may not store personal health information in iCloud. If App Review counts iCloud *backups* of the database, exclude it from backups and rely on the app's own backup file.
- **Optional purchases.** [Supporter and hosted AI](SUPPORTER.md) are separate proposals. No products, prices or purchase controls are live.
- **Native sharing:** a share sheet for exports, as well as the Files app.
- **Keyboard bar:** the keyboard shows the web view's form bar (previous, next, done) above it, as in Safari. Hiding it needs a change in the web view.
