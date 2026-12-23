# OpenMacro roadmap

The [independent Android release](releases/0.13.1.md) is available from GitHub. The [Australian store release record](RELEASE.md#australian-store-submissions) tracks Google Play and iPhone separately. Priorities can change.

## Store editions

The submitted builds include a birthday-based setup, a diary without assumed targets after Skip, optional email sign-in, [a free daily photo and OpenMacro Plus](SUPPORTER.md), and [menu scanning for shared meals](EAT_OUT_NEAR_ME.md#scan-the-menu). The Android editions use different app IDs. [Transferring a diary](BACKUP.md) is separate from restoring Plus.

## Next

| Area | Follow-up |
| --- | --- |
| Store delivery | Verify Australian listing and download availability for each app. Check [support and store links](https://slothkiwistudio.com/openmacro/) as each edition becomes available. |
| Devices and purchases | Extend the emulator and simulator coverage to physical phones. Check camera, text size, accessibility, location, Android Health Connect, upgrade and diary recovery. Check Apple sandbox purchases and restore on hardware. |
| [Near me](EAT_OUT_NEAR_ME.md) | Check meal portions, hours and menu coverage across Australian venues. Test independent restaurants with permission and avoid private details in photos. |
| Health Connect | Evaluate step imports and background sync, including consent, battery use and revocation. |

## Available in the GitHub app

| Feature | Notes |
|---|---|
| Core maths | Trend weight, adaptive expenditure (Kalman-style), BMR, goal targets, calorie shifting, macro splits |
| App shell | Open Spoon, Midnight Mint, custom illustrations, the daily dial, weekly grid and weigh-in ruler |
| First launch | Skip, restore a backup on mobile or preview a plan before committing to it |
| [Weekly review](FEATURES.md#reviewing-progress) | Compare matched weekdays and open daily logs. Explore values and dates on the trend charts. |
| Interaction feedback | [Undo](FEATURES.md#undo-a-change) for logging, edits, deletions, moves and pastes, optional haptics and reduced motion |
| Food log | [Calendar](FEATURES.md#choose-a-day), intake by hour, remaining and over-target amounts, day status and refresh at midnight |
| Logging sheet | Search, portion keypad, [Quick Add and Create food from search](FEATURES.md#when-search-finds-no-matches), and a date picker for the plate |
| On-device storage | SQLite: food log, weigh-ins, day status, profile, goal, program |
| Food database | Search USDA, AFCD (Australia) and Open Food Facts by region. Coverage depends on the [packaged catalogue](FOOD_DATA.md). |
| Android updates | Signed release APKs for arm64 and x86_64. The workflow checks both catalogues, architecture, release flags, updater and signing certificate. |
| Older Android devices | WebView update guidance, Android 8–10 startup fixes and a document picker on Android 8 and 9. |
| [Near me](EAT_OUT_NEAR_ME.md) | Search Australian suburbs and postcodes, rank a portion by the remaining day, compare meals, explore the map or review a menu photo with optional AI. |
| Custom foods | Library tab and a new-food form (per serving / 100 g / 100 ml, Australian or US label, kJ or kcal, salt or sodium); shown first in search and barcode lookups |
| Recent foods | Log a recent portion or [repeat a meal](FEATURES.md#repeat-a-meal-or-portion) from Search. Review portions before saving or Undo afterwards. |
| Favorites | Star foods on their detail page. Search includes a Favorites tab and prioritises matching favourites. |
| Barcode scanning | Live camera scanning (EAN/UPC with rxing), torch and manual entry. Check local foods first. On a miss, choose whether to ask Open Food Facts. |
| Weekly check-in | Check-in day setting, due card on Plan and Dashboard. Three steps: weigh-in, review of unlogged and partly logged days, then new targets. Targets stay fixed until the next check-in |
| Data export | CSV files for the food log (every nutrient), weigh-ins and a daily summary (intake, weight, trend, expenditure, targets). Choose a ZIP on Android 8–9 or find the files in Downloads/OpenMacro on Android 10+ |
| Insight pages | Tap the Expenditure, Weight trend or Energy balance tile for a chart with 1W–All ranges. Expenditure shows its likely range; weight shows scale weigh-ins and trend change over 3–90 days; energy balance shows each complete day's surplus or deficit and the weight change it implies |
| Recipes | Put the ingredients on the plate and tap *Save as recipe*: name, servings and an optional cooked weight. Recipes appear in search and the Library and log by the serving, the whole recipe or by weight. Ingredients are kept for editing later |
| Backup and restore | One file for the diary, foods, recipes, favourites and preferences, with a review before replacement. AI keys, pending photos and device connections are excluded. |
| Food log options | Choose the food log's first and last hour (entries outside still show), and optionally show each hour's calories |
| Custom nutrient targets | Tap a nutrient to set your own floor, target or ceiling, or reset it to the standard |
| Nutrient explorer | Standard targets for fibre, vitamins, minerals and more (US DRIs by sex and age). A Nutrients page with daily averages, how complete the data is, and each nutrient's top foods; a dashboard tile |
| Delete weigh-ins | The Weight trend page lists weigh-ins in the range, newest first, each with a delete button |
| Estimate settings | Plan > Estimates: adaptive or fixed expenditure, and faster, standard or slower weight trend smoothing |
| Maintain and goal history | Lose, Maintain or Gain. Maintaining holds steady within ±1.5% of the goal weight and corrects by 0.25%/week outside it. Check-ins record the goal, and the Goal page lists past goals to reuse |
| Units and theme | kcal or kJ, kg or lb, 12- or 24-hour clock; dark, light or system theme. Data stays in kcal and kg; only display and input convert |
| Manual program | Program style *Coached* or *Manual*. Manual uses calories and macros you enter, every day; check-ins still update expenditure but leave them alone |
| [Plate drafts](FEATURES.md#put-a-plate-aside) | Pause a plate during the current session. Keep the search, date, time and Quick Add fields. Confirm before moving a draft to another hour. |
| Macros and goal insights | *Calories and macros*: daily intake against target for calories, protein, fat or carbs, with averages and days on target. *Goal progress*: trend weight against the goal with a projection at the goal rate and an estimated date. Both have dashboard tiles |
| Copy meals | Copy an hour's food or a whole day to another date, from the food log |
| Edit foods and recipes | The Library's edit button reopens a custom food's form, or puts a recipe's ingredients back on the plate to change, then *Update recipe*. Log entries keep the values they were logged with |
| Edit log entries | Tap a logged food to change its amount (with its servings and the number pad) or time; quick adds edit their calories and macros |
| [Navigation](FEATURES.md#navigation) | Close overlays and return to the previous screen and scroll position. Revisit the same week, nutrient or daily reading after checking Log. |
| Body measurements | Body fat and 13 circumferences, a chart per measurement, waist-to-height and waist-to-hip ratios |
| [Water](FEATURES.md#log-water) | Daily goal, custom amounts, one-tap repeats and a shortcut on any diary day |
| AI logging | [Choose a provider](../README.md#ai-logging), approve the destination and review estimated portions from a description or photo. Correct items or request another estimate from the same service. Keys stay out of backups. |
| Health Connect | More > Health Connect. Reads weight and body fat other apps saved (a smart scale's, say) as weigh-ins and measurements; writes the food log (calories and nutrients), water, weigh-ins and body fat. Syncs the last 30 days when the app opens, comes back on screen or its data changes, rewriting only days that changed |

## Later

These ideas are exploratory. [Colour previews](SUPPORTER.md#existing-colour-previews) remain a development experiment.

| Feature | Notes |
|---|---|
| Nutrition label scan | Use a label photo to draft a custom food for review. |
| AI logging improvements | Evaluate [matching estimates to database foods](AI_PHOTO_EVAL.md#matching-foods-to-the-database) and remembering corrections. |
| More recipe features | Import from a link (`schema.org` Recipe), split a logged recipe into ingredients, recipes inside recipes |
| Weight trend V2 | Kalman smoother with a noise band; calibrated expenditure uncertainty band |
| Progress photos | Consider optional photos alongside existing body measurements, with private storage and deletion controls. |
| Diary and connections | Explore notes, recipe sharing, additional imports, Apple Health and widgets. |
| F-Droid | Investigate distribution and updates. |
