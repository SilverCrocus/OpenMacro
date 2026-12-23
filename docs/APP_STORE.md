# iPhone builds and App Store review

The [Australian App Store submission](RELEASE.md#australian-store-submissions) uses identifier `dev.openmacro.app` and build 1314. It includes optional email sign-in, hosted estimates and [Plus](SUPPORTER.md). The independent Android APK uses the same identifier on a different operating system and has its own storage.

## What this checkout builds

The scripts here produce an iOS simulator app or an unsigned device app for development. The AI settings in this source tree accept personal providers. The submitted store app has no personal key entry. Use [the store privacy policy](https://slothkiwistudio.com/openmacro/privacy/) for its network and retention details. Local preflight cannot validate a subscription, upload or review outcome.

## Build and inspect

Install the [development tools](DEVELOPMENT.md#ios) and build both [offline databases](FOOD_DATA.md). The ordinary development build can run with samples. The store preflight requires both databases.

```bash
scripts/ios-app.sh sim --release
python3 scripts/check-ios.py target/ios/sim-release/OpenMacro.app --simulator

scripts/ios-app.sh device --release
python3 scripts/check-ios.py target/ios/device-release/OpenMacro.app
```

- Target iPhone, portrait, arm64, iOS 15 and later. The app uses the UIKit scene lifecycle with the [vendored Dioxus patch](../vendor/README.md). Check [Apple's current upload requirements](https://developer.apple.com/support/upcoming-requirements/) before building.
- The script compiles the Open Spoon icon and launch colour, includes the privacy manifest and sets the platform, SDK and build metadata. The marketing version comes from Cargo. The numeric build defaults to the project version code. For another upload of this version, choose an unused higher build and set `OPENMACRO_BUILD_NUMBER` before running the script.
- The preflight reads the final app, including the Mach-O platform, SDK and minimum OS, plist, opaque 1024 px asset, [bundled databases](RELEASE.md#build-and-verify) and privacy declarations. It checks the simulator signature. A passing preflight leaves the device build **unsigned for distribution**.
- The simulator and device builds share the same Dioxus output directory. Build them sequentially. Look under `target/ios` for separate copies.

## Data and permissions

The local build and store submission share the offline diary and catalogue design. Verify the actual package for each release.

- The app opens both read-only SQLite databases from the bundle. It removes a matching old hashed cache copy only after opening its replacement.
- The diary stays in Application Support. OpenMacro asks iOS to skip the diary directory, AI secrets, pending photos and its own exports in automatic backups. Apple describes [the exclusion flag](https://developer.apple.com/documentation/foundation/optimizing-your-app-s-data-for-icloud-backup) as guidance to the OS. Do not promise automatic recovery or guaranteed exclusion. Review the [health data rules](https://developer.apple.com/app-store/review/guidelines/#health-and-health-research) before shipping.
- **More → Backup and export** saves unencrypted files in Files → On My iPhone → OpenMacro. Today's backup replaces the same date's file after the new file is written. Keep a secure copy elsewhere before deleting the app. **Review last backup** opens the latest dated local backup. **Restore from file** uses the system picker. Both require confirmation. For store builds, follow [Copy backup to Files](BACKUP.md#save-a-copy) before removing the app. CSVs are for spreadsheets.
- Barcode recognition and initial lookup run locally. After a miss, **Check online** sends this product code to Open Food Facts, which receives the IP address. The camera image stays local. In this checkout, optional AI uses an approved personal provider. In the submitted edition the app sends selected content through the OpenMacro service to OpenAI after consent. Check [both data paths](../SECURITY.md#where-data-goes) separately. See [Apple's privacy rules](https://developer.apple.com/app-store/review/guidelines/#privacy).
- Near me accepts manual suburbs and optionally requests Core Location when the user taps **Use my location**. Search runs on the device. The map requests tiles for the visible area from OpenFreeMap. Directions open the chosen destination in a maps app.
- Neither iPhone build uses HealthKit, ads or the GitHub updater. The store build supports email sign-in and native purchases. The local build does not include the store service or purchase flow.

### Review the privacy manifest

`ios/PrivacyInfo.xcprivacy` under `crates/openmacro-app` declares no tracking and records [required reasons](https://developer.apple.com/documentation/bundleresources/app-privacy-configuration/nsprivacyaccessedapitypes/nsprivacyaccessedapitype) for container file metadata (C617.1) and local storage checks before an export (E174.1). A low-space result stops the export with an explanation. Space information stays on the phone. Check linked APIs and third-party dependencies again when they change. Include the Xcode privacy report in the final review.

The manifest does not settle the [App Privacy questionnaire](https://developer.apple.com/app-store/app-privacy-details/). Verify actual data retention and use by map, model and other providers before selecting any disclosure. Review the export-compliance answer in Dioxus.toml with the final signed app.

## From enrollment to TestFlight

Use this checklist for the next store build, in addition to the [shared release checks](RELEASE.md#before-the-next-submission).

1. Confirm the [Apple membership type and public seller name](https://developer.apple.com/programs/enroll/). A sole proprietor enrols individually and the legal personal name appears as seller. Organisation enrolment requires an eligible legal entity and [D‑U‑N‑S verification](https://developer.apple.com/help/account/membership/D-U-N-S/). Confirm app name, bundle identifier `dev.openmacro.app`, team, agreements and the App Store Connect record.
2. Prepare the signing identity and provisioning profile in the publisher account. Keep signing material out of source control. Produce a signed distribution archive or IPA, validate it with Apple tools and follow [Apple's upload instructions](https://developer.apple.com/help/app-store-connect/manage-builds/upload-builds/). Neither local script uploads anything.
3. Run [TestFlight](https://developer.apple.com/help/app-store-connect/test-a-beta-version/testflight-overview/) on a small and large iPhone. Check installation and upgrade, permissions accepted and denied, barcode and photo focus, offline food and suburb search, restoration from another device, VoiceOver, larger text, haptics, reduced motion, keyboard overlap, dark and light, low storage and cold restart.
4. Verify data rights, support and privacy URLs, audience and age rating, health disclosures, [screenshots](https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications/) and review instructions. Record whether any third-party service requires special access. Keep personal keys out of review notes. Provide a dedicated review path if needed.
5. Check both subscription products, the annual introductory offer and eligibility, purchase verification, restore, refunds and cancellation. Confirm the intended products are attached to the correct version. Test both free and paid review paths without including credentials in the repository.
6. Confirm the build has finished processing. Verify [external TestFlight review](https://developer.apple.com/help/app-store-connect/test-a-beta-version/invite-external-testers/) and public App Review separately. After approval, verify availability on the Australian storefront before sharing a download link.

## Earlier simulator checks

On an iPhone 17 Pro Max simulator with iOS 27.2, an upgrade kept the starting profile and weigh-in, opened both bundled databases and removed 82 MiB of old cache files. A backup and three CSVs were saved. The iOS exclusion flag was set on the diary folder, previous exports and new files. A separately named document stayed unchanged.

The picker restored a copy from the root of **On My iPhone**. Opening the app subfolder through the same simulator picker sometimes returned “Content Unavailable”. The local shortcut worked after a clear and after a restart. Repeat both paths on a real iPhone before relying on them.
