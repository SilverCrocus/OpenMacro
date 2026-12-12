<p align="center">
  <img src="docs/images/icon-rounded.png" width="128" alt="OpenMacro’s Open Spoon icon, a spoon cut out of a navy ring on mint">
</p>

<h1 align="center">OpenMacro</h1>

<p align="center">
  <b>Find meals that fit your day.</b><br>
  Track calories and macros, repeat a meal and compare nearby Australian menus.<br>
  Start without an account. Your diary is stored on your device.
</p>

<p align="center">
  <a href="https://github.com/SilverCrocus/OpenMacro/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/SilverCrocus/OpenMacro?label=release&color=4fd1a5"></a>
  <a href="https://github.com/SilverCrocus/OpenMacro/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/SilverCrocus/OpenMacro/actions/workflows/ci.yml/badge.svg"></a>
  <a href="LICENSE"><img alt="PolyForm Noncommercial license" src="https://img.shields.io/badge/license-PolyForm%20Noncommercial-blue"></a>
  <img alt="Android 8+" src="https://img.shields.io/badge/Android-8%2B-3ddc84?logo=android&logoColor=white">
  <img alt="Made with Rust" src="https://img.shields.io/badge/made%20with-Rust-dea584?logo=rust&logoColor=white">
  <a href="https://github.com/SilverCrocus/OpenMacro/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/SilverCrocus/OpenMacro?style=flat&color=f2c14e"></a>
</p>

<p align="center">
  <a href="https://github.com/SilverCrocus/OpenMacro/releases/latest"><b>Download for Android</b></a>
  &nbsp;·&nbsp;
  <a href="#compare-dinner-in-three-taps">Near me</a>
  &nbsp;·&nbsp;
  <a href="#features">Features</a>
  &nbsp;·&nbsp;
  <a href="#ai-logging">AI logging</a>
  &nbsp;·&nbsp;
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <img src="docs/images/hero.png" width="100%" alt="OpenMacro’s daily macro dial and weekly grid, food log and restaurant suggestions">
</p>

## Why OpenMacro?

What would you have left after dinner? OpenMacro uses your diary and today's targets to compare meals before you order.

- **[Find a meal nearby](docs/EAT_OUT_NEAR_ME.md).** Search by suburb or postcode without sharing your location. Compare portions, estimated walks and how much energy and protein each meal would leave.
- **Log a regular order.** From the dashboard, tap **+** and log a suggested repeat or a recent portion. Undo puts the diary back as it was.
- **Review your week.** Compare the same weekdays, explore a weight trend and review changes to your targets at check-in. OpenMacro estimates energy expenditure from your food and weight history.
- **Keep tracking free.** Use the diary offline, export a backup or connect your own AI provider. Optional online features can send data to other services. AI providers may charge for use.

The [calculations](docs/ALGORITHMS.md) and [source](crates/) are public. See the [licence](#license) for terms.

## Compare dinner in three taps

Choose an area on your first visit. With Melbourne selected and an empty plate, **Near me → Compare → Log** takes the example diary from 1,548 to 955 kcal left.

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

**Coaching**
- Adaptive expenditure (TDEE) estimate with an uncertainty band, starting from Mifflin-St Jeor, Katch-McArdle or Cunningham
- Goals to lose, maintain or gain at a chosen rate, coached or manual programs and weekly calorie shifting
- Balanced, low-fat, low-carb and keto macro splits, from low to extra-high protein
- Weekly check-ins that review your week before changing your targets

**Logging**
- Offline food search with USDA FoodData Central, the Australian Food Composition Database and Open Food Facts. Coverage varies by region and build.
- Live barcode scanning, with a choice to create missing foods or look them up on Open Food Facts
- [Remembered portions, repeat meals and favourites](docs/FEATURES.md#repeat-a-meal-or-portion), custom foods, recipes with cooked weights and quick add
- Meals from Australian chains including Oporto, KFC, Grill’d, McDonald’s, Subway and GYG. Adjust a portion or leave out an ingredient where the menu supports it.
- Copy a meal or a whole day, browse the diary by hour and track water
- AI logging from a photo or a description, with corrections in plain words

**Insights**
- [Weekly review](docs/screenshots/weekly-review.png) compares the same weekdays across weeks. Tap a day to open its log.
- Touch a chart or use the arrows to see dated values and switch between daily, weekly and monthly views.
- Expenditure, weight trend, energy balance, calories and macros, goal progress and body measurements, with 1W–All ranges
- Fibre, vitamins and minerals against standard targets for your age and sex, with the top sources of each

**Your data**
- Offline diary on your phone
- Single-file backups, CSV export and optional Health Connect sync on Android
- kcal or kJ, kg or lb, dark or light theme

## AI logging

Take a photo or describe your meal. Add details the camera might miss, such as rice weight or cooking oil. Check the suggested foods and portions, then correct them before logging.

**Second opinion** lets another model from the same service check the photo. Its estimate can update an unchanged meal even after logging. You can undo the change or limit second opinions to larger meals. Either estimate can be wrong.

**Bring your own key** for Google Gemini, OpenRouter, OpenAI, Anthropic or a compatible service such as Ollama over HTTPS. Plain HTTP is limited to 127.0.0.1 on the same device.

Choose **More → AI logging**, check the destination and allow access. Saving these settings sends nothing. **Test** submits an example about a banana. A meal, menu or correction goes to the selected service with your key for authentication. The service may retain submissions or charge for requests. A second opinion can retry a photo for up to a day. OpenMacro backups exclude keys, AI settings and pending photos. You can turn off AI or remove your key at any time. Read **More → Privacy** for details.

### How the models compared

The project compared model estimates with [456 weighed meals](docs/AI_PHOTO_EVAL.md) in November 2026. Carbon had the smallest average absolute calorie error in this test. Flash Lite, the default for Gemini, returned results faster at lower cost. The figures below cover calories. Accuracy for protein, fat and carbs can differ.

The final column estimates provider costs at three photos per day using prices from the test. It excludes retries and second opinions.

| Model | Mean absolute calorie error | Time per photo | Historical USD per month |
|---|---|---|---|
| Gemini 4 Carbon | 75 kcal | 14.6 s | $0.84 |
| Gemini 3.8 Flash, low thinking | 81 kcal | 5.2 s | $0.19 |
| Gemini 3.1 Flash Lite (default) | 87 kcal | 4.4 s | $0.06 |
| Claude Sonnet 5.5 | 91 kcal | 3.6 s | $0.41 |
| Claude Haiku 5.5 | 102 kcal | 5.8 s | $0.04 |

## Install

1. Download the latest APK from [Releases](https://github.com/SilverCrocus/OpenMacro/releases/latest). Most phones need the `arm64-v8a` one.
2. Open it, and allow your browser or file manager to install apps if Android asks.
3. The GitHub build checks for updates on launch.

On an older Android phone, keep Android System WebView or Chrome up to date. If the screen stays blank, check for updates and reopen OpenMacro. Clearing storage or uninstalling can erase your diary.

You can also add the repository to [Obtainium](https://github.com/ImranR98/Obtainium) to get updates. The screenshots show the development build. The latest APK can differ. Store releases are in preparation.

## Contributing

Contributions are very welcome, whether code, design, docs, food data or bug reports.
- **Getting started:** [CONTRIBUTING.md](CONTRIBUTING.md) explains how to set up (the web preview runs with one command) and how to pick something to work on.
- **What's next:** the [roadmap](docs/ROADMAP.md) lists what's planned.
- **Building and releasing:** see [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).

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

The food database has its own licences: USDA (public domain), FSANZ (CC BY 4.0) and Open Food Facts (ODbL). So do the places to eat: Overture Maps (CDLA-Permissive-2.0), with opening hours from OpenStreetMap (ODbL). See [docs/FOOD_DATA.md](docs/FOOD_DATA.md).
