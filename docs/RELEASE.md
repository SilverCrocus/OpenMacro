# Mobile releases

[Download the independent Android APK](https://github.com/SilverCrocus/OpenMacro/releases/latest) · [Compare editions](../README.md#choose-your-edition) · [Check store availability](https://slothkiwistudio.com/openmacro/)

## Australian store submissions

**As of 23 December 2026**, both stores had received the Australian submissions. Public availability was still unconfirmed. The [studio page](https://slothkiwistudio.com/openmacro/) is the place to check for download links. Both stores are configured for automatic publication after approval.

| Channel | Identifier and build | What was verified |
| --- | --- | --- |
| [GitHub release 0.13.1](releases/0.13.1.md) | Android `dev.openmacro.app` · 1301 | Signed arm64 and x86_64 APKs and checksums on GitHub. Updates stay within this channel. |
| Google Play | Android `dev.openmacro.play` · 1313 | Submitted 20 December. Play Console showed **Changes in review** on 23 December. |
| App Store | iPhone `dev.openmacro.app` · 1314 | Resubmitted 22 December. The version, subscription group and both plans showed **Waiting for Review** at the last console check on 22 December. |

Dates use Sydney time. The separate Android package IDs let both editions coexist with independent storage. [Transfer a diary by JSON](BACKUP.md). Each store submission is free to download, in Australian English, for adults, with optional [OpenMacro Plus](SUPPORTER.md). The [listing text](STORE_LISTING.md) records what was submitted.

**Source boundary.** This checkout builds the independent app and local test packages. Its [Play packaging example](DEVELOPMENT.md#google-play-bundle) uses `dev.openmacro.app`. The submitted Play app uses `dev.openmacro.play`. Neither that example nor the [local iPhone build](APP_STORE.md#build-and-inspect) reproduces the submitted hosted AI, account, billing or signing configuration. Never use these local outputs as store replacements.

### Tests behind the submissions

- **Android.** Google Play delivered the internal package to an emulator. Checks covered an in-place test upgrade, a JSON restore, offline barcode entry, portion edits and Undo. No-charge Play transactions covered the annual trial, monthly plan, renewal, cancellation, expiry, restore and wrong-account rejection.
- **iPhone.** The simulator upgrade from 1313 to 1314 preserved the synthetic diary. The replacement passed Apple’s upload processing. Local StoreKit checks covered the purchase flows. Delivery of a real Apple sandbox receipt and device notifications remains unverified.
- **Shared features.** Test accounts exercised sign-in, sharing consent, editable estimates, menu portions, deletion and recovery. The builds exclude personal keys, the development diary selector and the experimental portion model.
- **Limits.** No physical phone was tested for these submissions. The external TestFlight submission for build 1314 is separate from public App Review. Neither an upload receipt nor a beta invitation confirms a public release.

## Before the next submission

The following checks apply to each future build. They are separate from the [GitHub APK release process](DEVELOPMENT.md#releasing).

- [ ] Match the signed identifier, version, unused build number, delivery channel and store record. Keep signing material and reviewer credentials private. Verify [Android signing](https://developer.android.com/studio/publish/app-signing) and the [Apple submission](APP_STORE.md#from-enrollment-to-testflight).
- [ ] Confirm the release territories, audience, agreements, age rating, support links and [store copy](STORE_LISTING.md). Compare screenshots with the actual submitted UI.
- [ ] Check contributor permissions, [code licence](../LICENSE), [catalogues](FOOD_DATA.md), menu facts, maps, fonts, artwork, third-party notices and source distribution. Confirm the [credits and downloads](https://slothkiwistudio.com/openmacro/credits/) match the package.
- [ ] Compare the packaged database hashes, counts, attribution, build dates and menu coverage with the intended snapshot. Use synthetic records for upgrade tests.
- [ ] Verify email access, AI sharing, daily limits, store purchases and recovery using the release implementation. Keep notes and test credentials out of public listing fields.
- [ ] Check each console for the submitted items and reviewer messages. After approval, open each Australian listing, verify title, app ID, price and install availability, then update the studio links and this dated record.

## Privacy review

Keep [privacy](https://slothkiwistudio.com/openmacro/privacy/), [support](https://slothkiwistudio.com/openmacro/support/) and [account deletion](https://slothkiwistudio.com/openmacro/delete/) accessible without signing in. Include data access, recipients, retention, deletion, consent and support. A repository issue is public. Do not request user diaries, API keys or medical details there. Check these flows on the signed builds and match the in-app explanation, store answers and policy.

| Surface | What to verify |
| --- | --- |
| Diary, profile and settings | Local storage, deletion, backup exclusion and the contents of unencrypted exports. Deleting the app does not remove separately saved copies. |
| Barcodes | Check for no requests on a local match or miss. Only **Check online** sends the code to Open Food Facts, sometimes in more than one barcode format. Review network metadata and provider terms. |
| Nearby | Test denied and granted location, manual search, map tile requests for the viewport, IP exposure to OpenFreeMap and external directions. |
| Optional AI | In the store builds verify email sign-in, permission, estimates, corrections, reports, sign-out and deletion. Check for personal provider settings only in the independent build. Test network destinations and retention against the [data flows](../SECURITY.md#where-data-goes). |
| Health Connect | Android only. Match every requested read and write permission to an actual user action. Test partial grant, revocation, deletion and duplicate prevention. |
| Updates | Check the Play and iPhone builds have no GitHub APK installer or update requests. The independent APK has its own behaviour. |

- [ ] Complete [App Privacy](https://developer.apple.com/app-store/app-privacy-details/) and verify the app against [App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/). Review the reasons in the privacy manifest with the final dependency list.
- [ ] Complete [Google Play Data safety](https://support.google.com/googleplay/android-developer/answer/10787469?hl=en) and the [Health apps declaration](https://support.google.com/googleplay/android-developer/answer/14738291?hl=en). Verify permissions, app access, store description and policy with [Health Content and Services](https://support.google.com/googleplay/android-developer/answer/16679511?hl=en) and [User Data](https://support.google.com/googleplay/android-developer/answer/10144311?hl=en).
- [ ] Confirm the audience, age rating and countries in each console. The guided setup targets adults. Review suitability, explanations and empty states with representative users.

## Build and verify

For local packaging checks, run both preflights from the same checkout and keep the two source databases in `crates/openmacro-app/assets/` until verification finishes. Use Python 3 with SQLite FTS5 support. Save the output with the build record. Each check compares packaged bytes to the local inputs and reports SHA-256 hashes, build dates, credits and row counts. It checks SQLite integrity, the food search index, serving sizes, barcode and postcode availability and links to non-empty chain menu files. The checks use one temporary copy at a time and leave the inputs and packages unchanged.

Compare the counts and credits with the intended release. A matching hash still needs a trusted source, a coverage review and distribution permission. Run `python3 -m unittest discover -s scripts` to test these checks on small synthetic packages.

| Target | Check available in this repo | Separate check on the signed store candidate |
| --- | --- | --- |
| iPhone | [Release build and preflight](APP_STORE.md) for simulator and device | Validate the signed candidate and check TestFlight delivery on compact and large iPhones. |
| Google Play | [Unsigned arm64 AAB and preflight](DEVELOPMENT.md#google-play-bundle) with both databases | Install through internal testing, verify the delivered split APKs and review the pre-launch report. |

- [ ] On both platforms test first launch, skip, profile changes, offline restart and upgrade from a previous release or representative backup. Test backup export and restore on a spare device and record before and after counts.
- [ ] On Android 8–10 and a recent Android version, cold-start several times with an updated WebView. Open a system picker, press Back, return from Home, then relaunch. Verify that an old factory WebView that cannot load the interpreter displays update guidance without needing to delete the diary.
- [ ] Test small screens, enlarged text, screen readers, dark and light appearance, reduced motion and physical haptics. Check the keyboard, system bars, modal dismissal and platform Back.
- [ ] Scroll partway down the diary, open **+**, search and dismiss it. Check you return to the same position. From **Near me**, type and clear a postcode using the software keyboard. Confirm the field and results stay visible, then log a meal and check the whole dashboard header is visible. Follow the AI setup link back to the correct settings for that edition.
- [ ] On a small phone choose a test backup from first launch and from **More → Backup and export**. Check that the summary, replacement warning, **Cancel** and **Replace my data** appear above the home bar, with no destructive action focused. Cancel and check that the existing data is unchanged.
- [ ] On Android 8 and 9 cancel a save, then save both a JSON backup and a ZIP of three CSVs. Check the ZIP contents and restore the JSON, including a copy labelled as generic binary data by Downloads. On Android 10+ verify that the four files appear directly in **Downloads → OpenMacro**.
- [ ] Check all permission paths for photo import, live camera, barcode, map, location and Android Health Connect. Test local lookup without a network. Confirm manual entry and correction work after denial or a failed request.
- [ ] Check meal repetition, portion edits and Undo, postcode and meal comparisons, partial and missing days, kilojoules, pounds, weekday changes, daylight saving and midnight rollover.
- [ ] Record versions, device models, OS, build hashes, tester, failures and owner sign-off. Pick the staged rollout, support coverage and pause criteria. Back up before any destructive migration test.
- [ ] Test [Plus](SUPPORTER.md) with and without trial eligibility. Check pending and cancelled payments, interrupted verification, renewal, refunds, expiry, restore and ownership. Declining checkout must leave the free tracker usable.
- [ ] Check each storefront’s ability to pause new purchases if estimates are unavailable. Test account access, restore, cancellation and deletion through a pause. Store renewals can continue even when new purchases are off.

No script here signs, publishes or submits a store release.
