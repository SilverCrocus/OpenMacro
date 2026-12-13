# Mobile launch checklist

**0.12.2 is a [GitHub Android release](releases/0.12.2.md).** [GitHub APK publishing](DEVELOPMENT.md#releasing) is independent of both stores. Store submission, TestFlight, Play internal testing and purchases are on hold. A local preflight only checks packaging.

## Decisions before a store build

- [ ] Confirm the publisher, account type, public name and support details. See [Apple enrolment](APP_STORE.md#from-enrollment-to-testflight), [Play account types](https://support.google.com/googleplay/android-developer/answer/13634885?hl=en) and [verification requirements](https://support.google.com/googleplay/android-developer/answer/13628312?hl=en). Check name availability and the proposed `dev.openmacro.app` identifier and build numbers in both consoles.
- [ ] Decide whether Play installs should update existing GitHub installs. Confirm the package ID and signing certificate strategy **before** enrolling in [Play App Signing](https://developer.android.com/studio/publish/app-signing). Preserve existing signing material. Validate update and backup recovery on a spare device. Keep keys and passwords out of Git.
- [ ] Review contributor permissions for a commercial build. The repository uses [PolyForm Noncommercial](../LICENSE). Confirm which contributions and assets the publisher owns or has commercial permission to distribute. Check [food database](FOOD_DATA.md), restaurant menu, map, places, typeface and icon terms and attributions. Record how recipients can obtain any required database distributions.
- [ ] Regenerate or verify both local datasets for release. Record hashes, build dates, versions, origins, attribution and completeness for the exact files in each package. Test address, menu, time and barcode coverage. Check translations and limits on health or accuracy claims.
- [ ] Approve [listing copy, screenshots and alt text](STORE_LISTING.md). The illustrated colour previews in the demo and any future hosted AI remain outside this release.

## Privacy review

Publish stable, public privacy and support pages identifying the publisher and providing a private contact route. Include data access, recipients, retention, deletion, consent and support. A repository issue is public. Do not request user diaries, API keys or medical details there. Check these flows on the signed builds and match the in-app explanation, store answers and policy.

| Surface | What to verify |
| --- | --- |
| Diary, profile and settings | Local storage, deletion, backup exclusion and the contents of unencrypted exports. Deleting the app does not remove separately saved copies. |
| Barcodes | Check for no requests on a local match or miss. Only **Check online** sends the code to Open Food Facts, sometimes in more than one barcode format. Review network metadata and provider terms. |
| Nearby | Test denied and granted location, manual search, map tile requests for the viewport, IP exposure to OpenFreeMap and external directions. |
| Optional AI | Check the provider, request contents, authentication, correction and retry queue, retention, revocation and permission before sharing. Keep real user data and keys out of test artefacts. |
| Health Connect | Android only. Match every requested read and write permission to an actual user action. Test partial grant, revocation, deletion and duplicate prevention. |
| Updates | Check the Play and iPhone builds have no GitHub APK installer or update requests. The independent APK has its own behaviour. |

- [ ] Complete [App Privacy](https://developer.apple.com/app-store/app-privacy-details/) and verify the app against [App Review Guidelines](https://developer.apple.com/app-store/review/guidelines/). Review the reasons in the privacy manifest with the final dependency list.
- [ ] Complete [Google Play Data safety](https://support.google.com/googleplay/android-developer/answer/10787469?hl=en) and the [Health apps declaration](https://support.google.com/googleplay/android-developer/answer/14738291?hl=en). Verify permissions, app access, store description and policy with [Health Content and Services](https://support.google.com/googleplay/android-developer/answer/16679511?hl=en) and [User Data](https://support.google.com/googleplay/android-developer/answer/10144311?hl=en).
- [ ] Confirm the audience, age rating and countries in each console. The guided setup targets adults. Review suitability, explanations and empty states with representative users.

## Build and verify

Run both preflights from the same checkout and keep the two source databases in `crates/openmacro-app/assets/` until verification finishes. Use Python 3 with SQLite FTS5 support. Save the output with the build record. Each check compares packaged bytes to the local inputs and reports SHA-256 hashes, build dates, credits and row counts. It checks SQLite integrity, the food search index, serving sizes, barcode and postcode availability and links to non-empty chain menu files. The checks use one temporary copy at a time and leave the inputs and packages unchanged.

Compare the counts and credits with the intended release. A matching hash still needs a trusted source, a coverage review and distribution permission. Run `python3 -m unittest discover -s scripts` to test these checks on small synthetic packages.

| Target | Local check | Next gate |
| --- | --- | --- |
| iPhone | [Release build and preflight](APP_STORE.md) for simulator and device | Sign the distribution build, validate it, then test using TestFlight on compact and large iPhones. |
| Google Play | [Unsigned arm64 AAB and preflight](DEVELOPMENT.md#google-play-bundle) with both databases | Sign with the approved upload key, install from internal testing, check the delivered split APKs and review the pre-launch report. |

- [ ] On both platforms test first launch, skip, profile changes, offline restart and upgrade from a previous release or representative backup. Test backup export and restore on a spare device and record before and after counts.
- [ ] On Android 8–10 and a recent Android version, cold-start several times with an updated WebView. Open a system picker, press Back, return from Home, then relaunch. Verify that an old factory WebView that cannot load the interpreter displays update guidance without needing to delete the diary.
- [ ] Test small screens, enlarged text, screen readers, dark and light appearance, reduced motion and physical haptics. Check the keyboard, system bars, modal dismissal and platform Back.
- [ ] Scroll partway down the diary, open **+**, search and dismiss it. Check you return to the same position. From **Near me**, type and clear a postcode using the software keyboard. Confirm the field and results stay visible, then log a meal and check the whole dashboard header is visible. **Set up AI logging** from the logger should open its settings at the top.
- [ ] On a small phone choose a test backup from first launch and from **More → Backup and export**. Check that the summary, replacement warning, **Cancel** and **Replace my data** appear above the home bar, with no destructive action focused. Cancel and check that the existing data is unchanged.
- [ ] On Android 8 and 9 cancel a save, then save both a JSON backup and a ZIP of three CSVs. Check the ZIP contents and restore the JSON, including a copy labelled as generic binary data by Downloads. On Android 10+ verify that the four files appear directly in **Downloads → OpenMacro**.
- [ ] Check all permission paths for photo import, live camera, barcode, map, location and Android Health Connect. Test local lookup without a network. Confirm manual entry and correction work after denial or a failed request.
- [ ] Check meal repetition, portion edits and Undo, postcode and meal comparisons, partial and missing days, kilojoules, pounds, weekday changes, daylight saving and midnight rollover.
- [ ] Record versions, device models, OS, build hashes, tester, failures and owner sign-off. Pick the staged rollout, support coverage and pause criteria. Back up before any destructive migration test.
- [ ] Confirm entitlements, hosted inference and checkout remain disabled until [the separate paid-feature checks](SUPPORTER.md) pass.

No script here signs, publishes or submits a store release.
