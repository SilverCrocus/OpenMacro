# OpenMacro feature specification

This document describes what OpenMacro should do, written from observing how existing adaptive-coaching nutrition apps behave. It is a behavioral spec in our own words. It contains no third-party code, copy, or assets.

Priority tags:
- **P0**: MVP. The app is not useful without it.
- **P1**: needed for parity with the apps that inspired this one.
- **P2**: nice to have.

---

## 1. App structure

### First launch

A fresh install offers guided setup, Skip and Restore a backup. The browser preview uses **Explore with demo data** instead of Restore. Existing profiles and deep links go directly to the app. New users who skip can still start setup from the empty dashboard. The app labels those initial dial values as examples.

1. Enter age, sex, height and weight. Switch between cm/kg and in/lb without losing entered measurements.
2. Pick a typical level of activity.
3. Choose whether to maintain, lose or gain. Select kcal or kJ. The starting pace follows the goal editor in Plan.
4. Review today's energy and macro targets. Optionally record today's weigh-in. Save to the dashboard or go straight to the food logger.

Before the first entry, Search offers six illustrated searches based on the selected hour. Each opens standard local results. After logging, the user sees their recent foods here.

The answers stay in memory until you save. Back keeps them and Skip discards them. Only the choice to finish, skip or resume a fresh setup persists with display preferences. The guided estimate uses adult inputs. Profile, Plan, manual targets and the food logger remain available independently.

### Privacy and connections

**More → Privacy** explains local data, optional AI sharing, map requests, Android Health Connect and deletion. **More → AI logging** needs explicit permission for a service before sending a meal, menu, correction, test or second opinion. Switching services or changing a custom address disconnects access. **Turn off AI** keeps the saved key and stops retries. **Remove key** also deletes the key.

**More → Backup and export** saves a JSON backup or three CSV spreadsheets. On Android 8 and 9, [choose a file location](https://developer.android.com/training/data-storage/shared/documents-files) for the JSON or a ZIP of the spreadsheets. Android 10 and later save to **Downloads → OpenMacro**. On iPhone look under **Files → On My iPhone → OpenMacro**. Only the JSON file restores your diary. Keep these unencrypted files in a private place.

Selecting a backup opens a review with the date, record counts and a replacement warning on [iPhone](screenshots/iphone-restore.png) and [Android](screenshots/play-restore.png). Cancel to keep the current diary. Only **Replace my data** applies the backup.

Backup files exclude device connections, pending photos and keys. Restoring a backup preserves the receiving device's AI and Health Connect settings and discards outstanding retries. **Clear history** asks for confirmation and leaves the profile, saved foods and settings intact.

### Navigation

There are five bottom tabs:

| Tab | Purpose |
|---|---|
| Dashboard | The daily macro dial, weekly grid, Near me, progress and weigh-in |
| Log | A timeline of the selected day's food |
| **+** (center) | The food logger with Search, Scan, AI, Eat out, Quick Add and Library |
| Plan | Check-in countdown, active program, goal, goal history |
| More | Settings, data management, support, about |

The **+** button opens a new plate for the day shown in Log or for today on other tabs. Returning to a plate with food on it keeps its date and hour.

### Reviewing progress

Tap **This week** on Dashboard to compare energy, protein, fat or carbs with the previous week. The chart shows intake against each day's target. A striped bar indicates an incomplete day. The four buttons below switch the chart and show daily averages. Tap a day in the dashboard grid or a bar in the review to open that date in Log.

In Weight trend, Expenditure, Energy balance, Calories and macros and Goal progress, choose a date range and a grouping. Tap or drag across the plot, press an arrow or use the keyboard slider to read the value on a specific date. A separate figure shows scale weight, the likely range, a target or a projection where relevant. A weekly or monthly reading is the average of the data in that part of the selected range. The summary below always covers the whole range.

---

## 2. Food logging

### 2.1 Timeline log (P0)
- The day is shown as a vertical list of clock hours. The hour range is configurable, with a default of 7 AM to 11 PM.
- Each hour has a "+" button that adds food at that hour. Entries show their timestamp.
- A week strip at the top selects the day. Each day shows a bar for calorie progress.
- A header shows calories, protein, fat and carbs as consumed against target, with a toggle between "consumed" and "remaining".
- There are no fixed meal slots: time-of-day *is* the grouping.
- The remaining view shows how much is left or over for energy and each macro. Per-hour energy totals are optional.

### 2.2 Logging a serving or building a plate (P0)
With an empty plate, **Log** records the displayed portion directly. **Undo** removes that entry. Tapping the food name first lets you adjust the portion. Quick Add and recognised barcodes also support direct logging.

- Use **Add to plate** to build a meal. Once a plate has items, the quick action adds to the draft. Editing a recipe also keeps items on the plate.
- Check the date, hour and energy total in the header. Tap an item to change its portion before logging the plate.
- Going back keeps a draft. Discarding the plate asks for confirmation.

The logger sheet has six tabs:

| Tab | Behavior | Priority |
|---|---|---|
| **Search** | Switch between Recent and Favorites or repeat a meal. Typing a query shows matching favorites first, followed by your foods, common foods, Australian fast food where available, and branded products. Each result shows the portion, energy, protein, fat and carbs. | P0 |
| **Scan** | Scan a retail barcode or type it. OpenMacro checks the phone first. For a missing product, choose **Create food** or **Check online** for this number. | P0 |
| **Eat out** | Browse Australian chain menus and their published nutrition. Each menu suggests up to three meal-sized orders ranked by protein per calorie. **Near me** also opens directly from the dashboard. | P1 (menus), P2 (Near me) |
| **Quick Add** | Enter energy (kcal or kJ) plus optional protein, fat, carbs and alcohol in grams. Shows the calories implied by the macro grams for comparison. | P0 |
| **Library** | The user's Recipes, custom Foods and Favorites, with a filter box and a "+" to create new items. | P0 |
| **AI** | *Snap*: photograph a meal. *Describe*: free text of up to about 500 characters, plus up to 3 photos. The AI returns plate items mapped onto real database foods with quantities and units. Composite dishes expand into editable ingredient rows. A disclaimer asks users to verify the results. Users bring their own API key, and nothing is sent unless they turn it on. An optional *second opinion* asks a slower, more accurate model about each photo as well: the first answer shows straight away, and the second replaces it when it arrives, even after the meal is logged, unless the user changed it (with Undo). | P2 (pluggable provider) |

#### Barcode lookup

**+ → Scan** opens the viewfinder. The keyboard button opens manual entry, which also works when camera access is denied. A valid barcode goes through custom foods and the bundled catalogue, including equivalent UPC and EAN forms.

On a miss, **Create food** fills the barcode locally. **Check online** sends this product number to Open Food Facts. The service sees the request and IP address. The camera image stays on the phone. Another barcode needs its own choice. A failed or incomplete lookup still allows creating a food. Edit a typed code or tap **Scan again** to discard a pending result. A request already sent cannot be taken back.

<p>
  <img width="225" alt="Choose a local food or an online barcode check" src="screenshots/barcode-choice.png">
  <img width="225" alt="Keep creating a food during a network failure" src="screenshots/barcode-offline.png">
</p>

#### Repeat a meal or portion

With Search as the default tab and an empty plate, tap **+** and then **Log** on the suggested meal or a recent food. For a saved food or meal, tap **+ → Favorites → Log**. If you have a draft or are editing a recipe, **Add** keeps the food on the plate for review.

<p>
  <img width="240" alt="Search with a recent meal and a half-cup portion of oats" src="screenshots/log-shortcuts.png">
  <img width="240" alt="Meal review with the original ingredients and new log time" src="screenshots/meal-review.png">
  <img width="240" alt="A saved meal and oats in Favorites" src="screenshots/log-favorites.png">
</p>

- **Repeat a meal** considers earlier hours within the previous 30 days. It groups foods logged in the same hour, keeping named meals separate. At least two items are required. Water is excluded. Meals within two hours of the selected time appear first, newest first, followed by other recent meals. The list shows up to 15 distinct meals.
- **Log** copies the original entries, portions and nutrients to the selected date and hour. **Undo** removes the whole repeat. Tap the meal name to check the ingredients, then **Add to plate** to make changes or **Save** to create a favorite. Each saved meal becomes a one-serving recipe you can edit in Library.
- **Last portion** appears when the remembered amount differs from the default. The list, editor and barcode preview use the latest portion recorded for that food through the selected hour. Tap the food to adjust it or choose **Reset**. If a serving changed, the original gram weight is used when available. AI estimates and water do not supply portion defaults. Editing a recipe or opening a specific portion suggested by Near me keeps that amount.
- **Favorites** also works offline from saved food details. Tap the star in food details to add or remove a favorite. Removing the star on a recipe keeps the recipe in Library.

#### Near me (P2)

Choose a suburb or use the device's location. Search for a place or dish, filter the list and compare two meals or select a map pin. **Best fit** uses the selected day's remaining energy and protein, including the draft plate, plus estimated walking time. The leading meal and each comparison show what would be left after eating that portion.

Tap a dish to adjust its serving, tap the venue to browse its menu, or use **Log** or **Add** for the portion shown. Places without a published menu offer optional AI menu estimates for review. See [Near me](EAT_OUT_NEAR_ME.md#current-experience) for coverage and limitations.

### 2.3 Food detail (P0)
- **Header:** calories, then protein, fat and carbs in grams, each with its percentage of the food's calories.
- **Actions:** favorite, and "copy to custom food" (to make an editable copy).
- **Impact on targets:** a ring for each macro showing what percentage of today's target this serving uses.
- **Full nutrient panel:** see §2.6 for the sections.
- **Amount entry:** a numeric keypad that accepts fractions ("1 1/2", "3/4") and offers unit chips (g, oz, and the food's named servings such as "1 container" or "1 slice").

### 2.4 Editing the log (P1)
- **Move or copy:** move an entry to another hour; copy or paste entries to another hour, date, or several dates.
- **Undo:** after logging a serving, plate, repeat or water, or copying food, the confirmation offers Undo for eight seconds. Opening another sheet hides the confirmation. Undo only removes the exact entries from that action. An intervening edit protects the whole group.
- **Delete:** multi-select delete, swipe-to-delete with undo, and clear the whole day.
- **Recipes:** turn selected entries into a recipe, or split a logged recipe back into its ingredients.
- **Day notes:** free-text notes attached to a day.

### 2.5 Custom foods and recipes (P0 custom foods, P1 recipes)
- **Custom food:** a 4-step form:
  1. how to build it (from scratch or AI-assisted);
  2. name (required), brand and an optional barcode with a Scan button;
  3. nutrition basis (per serving, per 100 g or per 100 ml), serving weight in grams and serving size (e.g. "4 pieces");
  4. nutrients, in a US-label, non-US-label or full-detail layout. Energy can be kcal or kJ, and sodium can be entered as salt.

  Finish with "Create" or "Create & Add" (also adds it to the plate).
- **Recipe creation:** one of three methods:
  - build from scratch: name, number of servings, optional total cooked weight, and ingredients;
  - import from a web link (P1, by parsing schema.org `Recipe` markup);
  - import with AI (P2).
- **Recipe contents:** recipes can contain other recipes.
- **Sharing:** recipes can be shared by link (P2).

### 2.6 Nutrients tracked (P0 data model, P1 UI)
There are 55 nutrients in total:

| Group | Nutrients |
|---|---|
| Energy | Calories |
| Macros | Protein, Fat, Carbs, Alcohol |
| Carb breakdown | Fiber, Starch, Sugars, Added sugars. Net carbs = carbs − fiber (derived). |
| Fat breakdown | Monounsaturated, Polyunsaturated, Omega-3 (ALA, DHA, EPA), Omega-6, Saturated, Trans |
| Protein breakdown (essential amino acids) | Cysteine, Histidine, Isoleucine, Leucine, Lysine, Methionine, Phenylalanine, Threonine, Tryptophan, Tyrosine, Valine |
| Vitamins | B1, B2, B3, B5, B6, B12, Folate, A, C, D, E, K |
| Minerals | Calcium, Copper, Iron, Magnesium, Manganese, Phosphorus, Potassium, Selenium, Sodium, Zinc |
| Other | Caffeine, Cholesterol, Choline, Water |

Each micronutrient can have a **floor**, a **target** and a **ceiling**:
- floor: lower threshold intake;
- target: roughly the RDA or AI;
- ceiling: the tolerable upper limit.

By default these are set automatically from age and sex, and each one can be overridden. Goal changes are stored as dated history.

### 2.7 Food database (P0)
Our implementation plan:
- **Generic foods:** USDA FoodData Central (public domain) for Foundation, SR Legacy and FNDDS foods.
- **Branded foods:** Open Food Facts (ODbL; attribution required, and the database stays open), plus USDA Branded Foods.
- **Search:** local full-text search. The ranking boosts the user's own recent and frequent foods, and the user's custom foods and recipes.

---

## 3. Body and weight tracking

| Feature | Notes | Priority |
|---|---|---|
| Scale weight | Type a value, slide the ruler or use the buttons to change by 0.1 kg or lb. The dashboard and weekly check-in start from the last reading. Save explicitly. Use *Add another* to record a second reading on the same day. The trend uses the daily average. | P0 |
| Trend weight | A smoothed weight line; see [ALGORITHMS.md](ALGORITHMS.md). Users can pick the smoothing speed. | P0 |
| Body measurements | Neck, shoulders, chest, waist, hips, and left/right biceps, forearms, wrists, thighs, calves and ankles. Waist-to-height and waist-to-hip ratios are derived. | P1 |
| Progress photos | Front, side and back poses, with before/after side-by-side and overlay comparison | P1 |
| Steps | Read from the health platform | P1 |
| Water | Logged as a nutrient | P1 |
| Period | A yes/no flag per day | P2 |

---

## 4. Coaching

### 4.1 Expenditure (P0)
- The app keeps a daily estimate of total energy expenditure, calculated from **logged intake and weight change only**. Adherence to targets plays no part.
- **Starting point:** a BMR equation × an activity factor. The inputs are sex, age, height, weight, optional body fat, activity level and exercise frequency.
- **When it holds:** while data is insufficient, the estimate **holds** at its last value. Insufficient means too few logged days in the recent window, or no weigh-in in the past 7 days. Charts mark these days as "holding".
- **Fasted days:** can be marked, and count as 0 kcal.
- **Partially logged days:** can be marked, and are excluded.
- **Unmarked empty days:** are ignored.
- **The chart:**
  - time ranges 1W, 1M, 3M, 6M, 1Y and All;
  - daily, weekly or monthly grouping;
  - the average and the change over the range;
  - an uncertainty band and markers for holding days;
  - "change over 3/7/14/28 days" summaries.
- **Settings:**
  - Dynamic or fixed (static) expenditure;
  - calculation start date;
  - BMR equation choice;
  - optional step-informed updates (P2).

### 4.2 Goals (P0)
- **Types:** Lose, Maintain and Gain.
- **Rate:** expressed as **% of body weight per week**. The UI also shows the equivalent kg or lb per week.
- **Goal weight:** shows a projected completion date based on the trend.
- **Maintain:** keeps the trend weight inside a band and gently corrects when it drifts outside.
- **History:** goals are kept as a dated list, and a previous goal can be reopened.

### 4.3 Programs (P0)
Programs come in three styles:

| Style | User sets | App sets |
|---|---|---|
| Coached | Diet type, protein preference, training type, calorie floor, weekly distribution | All calories and macros, updated at every check-in |
| Collaborative | Protein and the carb/fat preference | Calories, updated at every check-in |
| Manual | All calories and macros (per weekday optional) | Nothing (progress is still tracked) |

The Coached wizard has six steps:
1. **Diet type:** Balanced, Low-fat, Low-carb or Keto.
2. **Calorie floor:** Standard (never below 1200 kcal) or Low (never below 800 kcal, with a warning).
3. **Training:** None/relaxed, Lifting, Cardio, or Cardio & Lifting.
4. **Weekly distribution:** distribute evenly, or shift calories so chosen weekdays get more while the weekly average stays the same.
5. **Higher-calorie days:** if shifting, pick which weekdays get more.
6. **Protein:** Low, Moderate, High or Extra High.

After the wizard, an explainer walks through how the targets were derived: expenditure, then average target, then the shift, then protein in g/kg, then the carb/fat split.

The program card shows a 7-day bar chart with calories and P/F/C for each weekday.

### 4.4 Weekly check-in (P0)
- The check-in falls on a weekday the user picks. A countdown ring is shown, and an early check-in is allowed.
- A check-in runs a sequence of modules that appear when relevant:
  1. **Weigh-in:** prompts for a weigh-in if one is missing.
  2. **Partial logging:** shows suspiciously low days and lets the user mark them partial.
  3. **Fasting:** shows zero-calorie days and lets the user confirm them as fasted.
  4. **Logging break:** explains that expenditure is holding after a gap.
  5. **Program update:** shows the new targets and what changed.
- Optional modules can be switched off individually, and a "fast check-in" mode skips them all.

---

## 5. Dashboard (P1)

- **Daily dial** with a separate arc for each macro and the energy remaining, eaten and targeted.
- **This week** shows calories, protein, fat and carbs against each day’s targets. Tap a day to open its log.
- **Energy balance** shows the last seven days.
- **Insight tiles:** Expenditure, Weight Trend, Energy Balance, Goal Progress, Macros, Nutrient Explorer (nutrient intake against floor, target and ceiling, plus top contributing foods), Scale Weight, Steps, and Body Metrics.
- **Habit tiles:** weigh-in and food-logging streaks, shown as "x/7 this week" plus a heatmap.
- **Customization:** tiles can be added, removed and reordered, and there is a "see all" gallery.

---

## 6. Data and integrations

| Feature | Priority |
|---|---|
| Local-first storage. Works fully offline. | P0 |
| Optional self-hostable sync (see [ARCHITECTURE.md](ARCHITECTURE.md)) | P2 |
| Health Connect / Apple Health: read weight, body fat, steps and nutrition; write weight, body fat, nutrition and hydration | P1 |
| Export everything (CSV and XLSX): expenditure, scale and trend weight, nutrition per day, food log, custom foods, recipes, notes | P0 (CSV), P1 (XLSX) |
| Import from other apps' exports | P2 |
| Granular delete per data type, plus full account and data deletion | P1 |

---

## 7. App settings

| Setting | Options | Priority |
|---|---|---|
| Units | Weight (kg/lb), energy (kcal/kJ), height (cm/ft-in), clock (12/24 h), distance | P0 |
| Theme | Light, dark or system | P0 |
| Reduce motion | Disable animated transitions and celebrations. The system's reduced-motion preference also applies. | P1 |
| Haptic feedback | Optional on iOS and Android. Successful saves and selections use the device's native feedback. | P1 |
| App colours | Midnight Mint. Web and debug builds also offer temporary [Supporter previews](SUPPORTER.md) for Sea Glass and Citrus. | P2 |
| Language | i18n-ready strings from day one | P1 |
| Logger options | Hour range, alignment, "+" per hour, timestamps, hourly totals, week banner | P1 |
| Shortcuts | Customizable shortcuts sheet | P2 |
| Home-screen widgets and launcher shortcuts | Calorie/macro ring and bars | P2 |

---

## 8. Distribution and updates (P0)

- **Release builds:** signed release APKs are built by CI and published as GitHub Releases. All updates must be signed with the same key.
- **GitHub APK updater:** on launch the app checks the latest GitHub Release. If it's newer, the app shows "Update available" with the release notes, downloads the APK and hands it to Android's package installer. Android asks the user once to allow installs from OpenMacro, and the user confirms each update.
- **Google Play.** The [Play bundle](DEVELOPMENT.md#google-play-bundle) leaves updates to the store. It excludes the GitHub installer, its permission and the manual update check.
- **Later.** F-Droid listing.

## 9. Out of scope (for now)

- A workout / strength-training logger. The reference app ships this as a separate product.
- Paywalls for core tracking. The [optional Supporter proposal](SUPPORTER.md) keeps tracking free. Purchases and hosted AI are outside the current release.
- Mini-games and other easter eggs.
