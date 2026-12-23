<p align="center">
  <img src="docs/images/icon-rounded.png" width="128" alt="OpenMacro’s Open Spoon icon, a spoon cut out of a navy ring on mint">
</p>

<h1 align="center">OpenMacro</h1>

<p align="center">
  <b>Find meals that fit your day.</b><br>
  Track calories and macros, repeat breakfast and compare nearby Australian menus before you order.<br>
  Free offline diary · No sign-in to track · No ads
</p>

<p align="center">
  <a href="https://github.com/SilverCrocus/OpenMacro/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/SilverCrocus/OpenMacro?label=release&color=4fd1a5"></a>
  <a href="https://github.com/SilverCrocus/OpenMacro/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/SilverCrocus/OpenMacro/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="PolyForm Noncommercial license" src="https://img.shields.io/badge/license-PolyForm%20Noncommercial-blue"></a>
  <img alt="Android 8+" src="https://img.shields.io/badge/Android-8%2B-3ddc84?logo=android&logoColor=white">
  <img alt="Made with Rust" src="https://img.shields.io/badge/made%20with-Rust-dea584?logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://github.com/SilverCrocus/OpenMacro/releases/latest"><b>Android APK on GitHub</b></a>
  &nbsp;·&nbsp;
  <a href="#choose-your-edition">Compare editions</a>
  &nbsp;·&nbsp;
  <a href="#compare-dinner-in-three-taps">Near me</a>
  &nbsp;·&nbsp;
  <a href="#features">Features</a>
  &nbsp;·&nbsp;
  <a href="#ai-logging">AI logging</a>
  &nbsp;·&nbsp;
  <a href="docs/README.md">Guides</a>
</p>

<p align="center">
  <img src="docs/images/hero.png" width="100%" alt="OpenMacro’s daily macro dial and weekly grid, food log and restaurant suggestions">
</p>

## Choose your edition

All editions let you log food, set goals, scan barcodes, compare Australian menus and export your diary for free. Your diary stays on your device. You can skip setup and log your first meal without an account.

| Edition | How to get it | Optional AI |
| --- | --- | --- |
| Android from GitHub | [Download the signed APK](https://github.com/SilverCrocus/OpenMacro/releases/latest) · [Install or update](#install) | Connect your own provider. It may charge for requests. |
| Google Play and iPhone | Submitted for Australia. [Check availability](https://slothkiwistudio.com/openmacro/) | Verify your email for one meal photo a day. [OpenMacro Plus](docs/SUPPORTER.md) adds text, corrections and menu scans. |

**Switching from GitHub to Google Play?** The Android editions install side by side. [Save a JSON backup and restore it in the other app](docs/BACKUP.md). Signing in for AI won’t move your diary.

## New in 0.13.1

These [release notes](docs/releases/0.13.1.md) describe the GitHub APK. See [the Australian release record](docs/RELEASE.md#australian-store-submissions) for the store builds with the same version number.

Changing Android’s theme, text size or display size could leave a blank screen. Now you can keep typing in the same meal. Choose **System** in **More → Display** to follow your phone’s theme.

### More in [0.13](docs/releases/0.13.0.md)

Pause a meal with **Keep for later**, check another screen and tap **+** to pick up where you left off. The plate keeps its portions, search, Quick Add fields and time while the app stays open.

Tap the date to move a meal or find an earlier day. Open a day from a progress chart, correct the entry and return to the same reading. If you edit or delete the wrong item, tap **Undo**.

[All features](docs/FEATURES.md) · [How targets work](docs/ALGORITHMS.md) · [Privacy](SECURITY.md)

## Quick start

| I want to… | Start here |
| --- | --- |
| Find dinner that fits | **Near me** → enter an Australian suburb or postcode → **Compare**. Check two portions side by side before logging one. |
| Repeat breakfast | **+ → Search** → **Log** beside a recent portion or suggested meal. Tap the name to edit it first. |
| Check an earlier day | Tap the heading in **Log** to open the calendar, or tap a day in the weekly grid. |
| Log a bottle of water | Choose **Custom** on the Water tile. Tap the new size shortcut next time. |
| Record my weight | Scroll to **Weigh in**. Type a number or drag the ruler, then tap **Save weight**. |
| Undo a mistake | Tap **Undo** within eight seconds of logging, editing, moving, pasting or deleting an entry. |

**Already using the GitHub app?** [Update in place](#updating-an-existing-github-install) to keep your diary. If you last used AI before 0.12.0, review your provider in **More → AI logging** and tap **Allow AI logging** to reconnect.

## Compare dinner in three taps

With Melbourne selected and an empty plate, **Near me → Compare → Log** takes the example diary from 1,548 to 955 kcal left. You can also log a suggested portion straight from the list.

Search and meal ranking work offline. **Best fit** considers the energy and protein left in your day and an estimated walk. Map tiles need a connection. Coverage, menus, hours and nutrition estimates vary.

<p align="center">
  <a href="docs/media/nearby-demo.mp4"><img src="docs/images/nearby-demo.gif" width="800" alt="OpenMacro compares two chicken meals in Melbourne. Logging the 593 kcal option leaves 955 kcal and 10 g of protein."></a>
  <br>
  <a href="docs/media/nearby-demo.mp4">Watch the 12-second demo (MP4)</a>
  &nbsp;·&nbsp;
  <a href="docs/EAT_OUT_NEAR_ME.md">See the steps and still images</a>
</p>

## Features

<table>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/nearby-compare.png" width="230" alt="Near me"><br><b>Near me</b><br><sub>Two meals and what each would leave</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/log-shortcuts.png" width="230" alt="Quick logging"><br><b>Quick logging</b><br><sub>Repeat a meal or use a recent portion</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/weekly-review.png" width="230" alt="This week"><br><b>This week</b><br><sub>Compare the same weekdays</sub></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/dashboard.png" width="230" alt="Dashboard"><br><b>Dashboard</b><br><sub>Daily dial and weekly progress grid</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/weight-trend.png" width="230" alt="Weight trend"><br><b>Weight trend</b><br><sub>Tap a point for a dated reading</sub></td>
    <td align="center" valign="top"><img src="docs/screenshots/plan.png" width="230" alt="Plan"><br><b>Plan</b><br><sub>Your next check-in, goal and targets</sub></td>
  </tr>
</table>

### Coaching

- [Preview a plan](docs/FEATURES.md#first-launch), skip setup or restore a backup on first launch
- Adaptive expenditure (TDEE) estimate with an uncertainty band, starting from Mifflin-St Jeor, Katch-McArdle or Cunningham
- Goals to lose, maintain or gain at a chosen rate, coached or manual programs and weekly calorie shifting
- Balanced, low-fat, low-carb and keto macro splits, from low to extra-high protein
- Weekly check-ins that review your week before changing your targets

### Logging

- [Offline food search](docs/FOOD_DATA.md) with USDA FoodData Central, the Australian Food Composition Database and Open Food Facts. Coverage varies by region and build.
- Live barcode scanning, with a choice to create missing foods or look them up on Open Food Facts
- [Remembered portions, repeat meals and favourites](docs/FEATURES.md#repeat-a-meal-or-portion), custom foods, recipes with cooked weights and quick add
- Meals from Australian chains including Oporto, KFC, Grill’d, McDonald’s, Subway and GYG. Adjust a portion or leave out an ingredient where the menu supports it.
- Copy a meal or a whole day, browse the diary by hour and track water
- [AI estimates](#ai-logging) you can review and adjust before logging

### Insights

- [Weekly review](docs/FEATURES.md#reviewing-progress) excludes today, partial logs, fasts and missing days from its averages. The grid still shows today as you log.
- Touch a chart or use the arrows to see dated values and switch between daily, weekly and monthly views.
- Expenditure, weight trend, energy balance, calories and macros, goal progress and body measurements, with 1W–All ranges
- Fibre, vitamins and minerals against standard targets for your age and sex, with the top sources of each

### Your data

- Your diary, profile and targets stay on your device. Open **More → Privacy** to see how optional services work.
- [Back up your diary](docs/BACKUP.md) as JSON or export three CSV files for spreadsheets. Keep exports private.
- Connect Health Connect on Android if you want to import weight and body fat or share nutrition, water and measurements.
- Choose kcal or kJ, kg or lb, dark or light appearance, reduced motion and haptics in **More → Display**.

## AI logging

### Google Play and iPhone

In the submitted Australian builds, open **More → AI logging** to sign in by email and review what you share with OpenAI. The free allowance covers one successful meal photo without a note per Sydney day. Tap **+ → AI**, check the suggested portions and edit them by hand before logging. Personal provider keys are exclusive to the independent edition.

[OpenMacro Plus](docs/SUPPORTER.md) includes up to ten AI actions per day in total, with up to two menu scans within that allowance. The Australian offer is A$7.99 monthly or A$59.99 annually. Eligible annual subscribers can try seven days free. Check the store’s price and renewal terms before confirming. [See how to manage or cancel Plus](docs/SUPPORTER.md#manage-or-restore-a-subscription).

### GitHub APK

Choose **More → AI logging**, select a provider and approve the destination. You can use your own key with Gemini, OpenRouter, OpenAI, Anthropic or a compatible service such as Ollama over HTTPS. Only 127.0.0.1 on the same device accepts plain HTTP in settings. Saving settings sends nothing. **Test** sends a banana example.

Take a photo or describe a meal. Include details such as cooking oil or measured rice. Your chosen service receives your submission and uses your key for authentication. It may charge for requests or keep what you send. Check the estimate before logging.

**Second opinion** lets another model on the same service check a photo. It can retry for up to a day and update an unchanged meal after logging. You can undo the change, set a size threshold or turn the feature off. [Privacy and controls](SECURITY.md#where-data-goes)

<details>
<summary><b>How the models compared on 456 photographed meals</b></summary>

The project compared model estimates with [456 weighed meals](docs/AI_PHOTO_EVAL.md) in November 2026. Carbon had the smallest average absolute calorie error in this test. Flash Lite, the default for Gemini, returned results faster at lower cost. The figures below cover calories. Accuracy for protein, fat and carbs can differ.

The final column estimates provider costs at three photos per day using prices from the test. It excludes retries and second opinions.

| Model | Mean absolute calorie error | Time per photo | Historical USD per month |
|---|---|---|---|
| Gemini 4 Carbon | 75 kcal | 14.6 s | $0.84 |
| Gemini 3.8 Flash, low thinking | 81 kcal | 5.2 s | $0.19 |
| Gemini 3.1 Flash Lite (default) | 87 kcal | 4.4 s | $0.06 |
| Claude Sonnet 5.5 | 91 kcal | 3.6 s | $0.41 |
| Claude Haiku 5.5 | 102 kcal | 5.8 s | $0.04 |

</details>

## Install

These steps apply to the **GitHub APK** on Android 8 or later. Update Android System WebView or Chrome, then choose a signed APK from [GitHub Releases](https://github.com/SilverCrocus/OpenMacro/releases/latest). For the store editions, updates come through the store that installed the app.

| Device | File to choose under Assets |
| --- | --- |
| Most Android phones and tablets | The APK ending in `-arm64-v8a.apk` |
| 64-bit Intel or AMD Android emulator | The APK ending in `-x86_64.apk` |

### Updating an existing GitHub install

1. If available, open **More → Backup and export → Save backup** first. Keep the JSON file somewhere private. Android 10 and later save it in **Downloads → OpenMacro**. On Android 8 and 9, version 0.12.0 adds a file picker.
2. Reopen OpenMacro while online and tap **Update** on the dashboard. You can also choose **More → About → Check for updates** or open the matching APK from GitHub.
3. Confirm the update in Android. **Keep the current app installed.** Uninstalling or clearing storage can erase the diary. If Android reports a conflicting package, stop and check the [installation notes](docs/releases/0.13.1.md#updating) before doing anything else.
4. Check the version under **More → About**. A normal update keeps the existing diary. Only restore a backup if you mean to replace the data on this phone.

### First install

Open the APK and allow the app that opened it to install OpenMacro if Android asks. You can revoke that permission afterwards. Choose setup, skip or restore. If the WebView update screen appears, enable or update Android System WebView or Chrome, then reopen OpenMacro.

The GitHub build offers updates on launch. [Obtainium](https://github.com/ImranR98/Obtainium) can also monitor this repository. [Checksums and signing identity](SECURITY.md#verify-an-android-download) are available for verification.

**Try it in your browser.** The [local web preview](docs/DEVELOPMENT.md#build-and-test) has a sample catalogue and a temporary diary. Reloading clears it.

**Get help.** [Moving your diary](docs/BACKUP.md) · [Support](https://slothkiwistudio.com/openmacro/support/) · [Privacy](https://slothkiwistudio.com/openmacro/privacy/) · [Delete an AI account](https://slothkiwistudio.com/openmacro/delete/)

## Contributing

To [report a bug or suggest a feature](https://github.com/SilverCrocus/OpenMacro/issues/new/choose), include the edition, version, device and steps. Remove personal data from screenshots. Never post a diary, health data or API key.

[Contributing guide](CONTRIBUTING.md) · [Documentation](docs/README.md) · [Roadmap](docs/ROADMAP.md) · [Build and release](docs/DEVELOPMENT.md)

Built with [Rust](https://www.rust-lang.org) and [Dioxus](https://dioxuslabs.com), with SQLite for storage. The Eat out map uses [MapLibre GL JS](https://maplibre.org) (BSD-3-Clause) with tiles from [OpenFreeMap](https://openfreemap.org) (© OpenMapTiles, data from OpenStreetMap).

## Clean-room policy

OpenMacro is an independent project, inspired by adaptive coaching apps such as MacroFactor. It is not affiliated with, endorsed by, or connected to MacroFactor or Stronger By Science.
- **No copied code or assets:** the repository contains no proprietary source code, decompiled code, binaries or assets (icons, images, copy, fonts) from other apps.
- **Written from our own specs:** the specs in `docs/` describe behaviour in our own words, and the code is written from them and from public science.

OpenMacro gives general nutrition information, not medical advice.

## License

The code is under the [PolyForm Noncommercial License 1.0.0](LICENSE).
- **Noncommercial use:** you can read, run, change and share it for personal or other noncommercial use, and charities, schools and public bodies can use it too.
- **Commercial use isn't allowed:** for example, selling it or an app built from it.
- **Earlier versions:** code released earlier under the MIT license stays under that license.

The catalogues have separate licences and attribution requirements. See [food and venue sources](docs/FOOD_DATA.md) and [Australian store data, notices and source downloads](https://slothkiwistudio.com/openmacro/credits/).
