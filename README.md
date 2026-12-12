<p align="center">
  <img src="docs/images/icon-rounded.png" width="128" alt="OpenMacro’s Open Spoon icon, a spoon cut out of a navy ring on mint">
</p>

<h1 align="center">OpenMacro</h1>

<p align="center">
  <b>The nutrition coach built in the open.</b><br>
  Calorie and macro targets that adapt to your body, logging in seconds (even from a photo),<br>
  and your data stays on your phone.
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

Most calorie apps give you a target from a formula and leave it there. OpenMacro **works out what you actually burn** from what you eat and how your weight changes, and updates your targets every week. It's the same evidence-based approach as the best paid coaching apps, but free, and built in the open.

- 🎯 **Coaching that adapts.** Your expenditure is estimated from your own data, with a weekly check-in that adjusts calories and macros to your goal: lose, maintain or gain.
- ⚡ **Fast logging.** Repeat a recent meal or log your last portion in two taps from the dashboard. Search 58,000 foods, scan barcodes or take a photo to fill your plate.
- 🔒 **Yours.** No account, no subscription, no ads, no tracking. Your data lives on your phone and works offline, with backups, CSV export and Health Connect sync.
- 🛠️ **Open.** The source code is public and written in Rust. Read how every number is calculated in [the algorithms doc](docs/ALGORITHMS.md).

## See it in 40 seconds

<p align="center">
  <a href="https://github.com/SilverCrocus/OpenMacro/raw/main/docs/media/openmacro-tour.mp4"><img src="docs/images/tour-preview.gif" width="720" alt="A clip from the OpenMacro tour: logging a meal, with AI filling the plate and a correction in plain words"></a>
  <br>
  <a href="https://github.com/SilverCrocus/OpenMacro/raw/main/docs/media/openmacro-tour.mp4">▶ Watch the full tour with sound (MP4, 5 MB)</a>
</p>

## Features

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/dashboard.png" width="230" alt="Dashboard"><br><b>Dashboard</b><br><sub>Today's intake, expenditure, weight trend and habits at a glance</sub></td>
    <td align="center"><img src="docs/screenshots/food-log.png" width="230" alt="Food log"><br><b>Food log</b><br><sub>A timeline by hour; AI meals show as one row</sub></td>
    <td align="center"><img src="docs/screenshots/ai-logging.png" width="230" alt="AI logging"><br><b>AI logging</b><br><sub>Photo or description in, foods and amounts out</sub></td>
  </tr>
  <tr>
    <td align="center"><img src="docs/screenshots/weight-trend.png" width="230" alt="Weight trend"><br><b>Weight trend</b><br><sub>A smoothed trend that sees past daily water swings</sub></td>
    <td align="center"><img src="docs/screenshots/expenditure.png" width="230" alt="Expenditure"><br><b>Expenditure</b><br><sub>Your estimated daily burn and its likely range</sub></td>
    <td align="center"><img src="docs/screenshots/plan.png" width="230" alt="Plan"><br><b>Plan</b><br><sub>Your next check-in, your goal and this week's targets</sub></td>
  </tr>
</table>

**Coaching**
- Adaptive expenditure (TDEE) estimate with an uncertainty band, starting from Mifflin-St Jeor, Katch-McArdle or Cunningham
- Goals to lose, maintain or gain at a chosen rate; coached or manual programs; weekly calorie shifting
- Balanced, low-fat, low-carb and keto macro splits, from low to extra-high protein
- Weekly check-ins that review your week before changing your targets

**Logging**
- 58,000 foods from USDA FoodData Central, the Australian Food Composition Database and Open Food Facts
- Live barcode scanning, with a choice to create missing foods or look them up on Open Food Facts
- [Remembered portions, repeat meals and favourites](docs/FEATURES.md#repeat-a-meal-or-portion), custom foods, recipes with cooked weights and quick add
- Menus of Australian fast-food chains (McDonald's, KFC, Oporto, Grill'd, Subway, GYG and more), with suggestions of what to order that fit the rest of your day, and what to leave off (no mayo, no cheese) to make it lighter
- Copy a meal or a whole day; a timeline by hour; water tracking
- AI logging from a photo or a description, with corrections in plain words

**Insights**
- [Weekly review](docs/screenshots/weekly-review.png) compares the same weekdays across weeks. Tap a day to open its log.
- Touch a chart or use the arrows to see dated values and switch between daily, weekly and monthly views.
- Expenditure, weight trend, energy balance, calories and macros, goal progress and body measurements, with 1W–All ranges
- Fibre, vitamins and minerals against standard targets for your age and sex, with the top sources of each

**Your data**
- Stored on your phone; works offline
- Backups to one file, CSV export, and Health Connect sync (weight and body fat in; food, water and weight out)
- kcal or kJ, kg or lb, dark or light theme

## AI logging

Take a photo of your meal in the full-screen camera, where the viewfinder shows your day's macro dial, and, if you like, add what the camera can't see ("cooked in butter", "about 200 g of rice"). Or just describe it ("two eggs on toast with butter"). The AI lists the foods with their weights, and the ring fills with the meal's protein, fat and carbs after what you've already eaten. They go on your plate to check before you log. If something's wrong, tell it in plain words, such as "it was a peanut curry, not chickpea", and it looks again. The same camera scans barcodes.

**Fast, then more accurate.** Turn on a *second opinion* and OpenMacro also asks a slower, more accurate model, such as Gemini 4 Carbon, about each photo. You see the quick answer straight away; the second one replaces it about 15 seconds later, even if you've already logged the meal, unless you've changed it. You can undo it, and it can be limited to bigger meals, where it helps most.

**Bring your own key.** Use any of these:
- **Google Gemini:** free tier available.
- **OpenRouter:** one key for hundreds of models.
- **OpenAI** or **Anthropic.**
- **Any OpenAI-compatible service,** including Ollama over HTTPS. Plain HTTP is limited to 127.0.0.1 on the same device.

Choose **More → AI logging**, check the destination and allow access. Saving these settings sends nothing. **Test** submits an example about a banana. A meal, menu or correction goes to the selected service with your key for authentication. The service may retain submissions or charge for requests. A second opinion can retry a photo for up to a day. OpenMacro backups exclude keys, AI settings and pending photos. You can turn off AI or remove your key at any time. Read **More → Privacy** for details.

**We measured which model to recommend.** We tested Gemini and Claude models on [456 photos of weighed meals](docs/AI_PHOTO_EVAL.md). **Gemini 4 Carbon** was the most accurate; the app starts on Gemini 3.1 Flash Lite because it is quicker and costs a tenth as much:

| Model | Average error | Time per photo | Cost per month (3 photos a day) |
|---|---|---|---|
| **Gemini 4 Carbon** (most accurate) | 75 kcal | 14.6 s | $0.84 |
| Gemini 3.8 Flash | 81 kcal | 5.2 s | $0.19 |
| Gemini 3.1 Flash Lite (default) | 87 kcal | 4.4 s | $0.06 |
| Claude Sonnet 5.5 | 91 kcal | 3.6 s | $0.41 |
| Claude Haiku 5.5 | 102 kcal | 5.8 s | $0.04 |

## Install

1. Download the latest APK from [Releases](https://github.com/SilverCrocus/OpenMacro/releases/latest). Most phones need the `arm64-v8a` one.
2. Open it, and allow your browser or file manager to install apps if Android asks.
3. That's it. OpenMacro checks for new versions when it opens and updates itself.

You can also add the repository to [Obtainium](https://github.com/ImranR98/Obtainium) to get updates. An iPhone version isn't available yet.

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
