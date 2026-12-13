# Using OpenMacro

This guide covers [0.13.1](releases/0.13.1.md). The [roadmap](ROADMAP.md) lists ideas for later. [Install or update the Android app](../README.md#install).

## Getting started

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

Version 0.12.0 opts out of Android cloud backup. Keep your own JSON copy before changing devices. After upgrading from an older version, review the service and choose **Allow AI logging** to use it again.

### Navigation

| Tab | Purpose |
|---|---|
| Dashboard | The daily macro dial, weekly grid, Near me, progress and weigh-in |
| Log | A timeline of the selected day's food |
| **+** (centre) | The food logger with Search, Scan, AI, Eat out, Quick Add and Library |
| Plan | Check-in countdown, active program, goal, goal history |
| More | Preferences, privacy, connections, backup, export and About |

The **+** button opens a new plate for the day shown in Log or for today on other tabs. Returning to a plate with food on it keeps its date and hour.

Use the back arrow or Android Back to return to the screen and scroll position you came from. For example, opening Weight trend from Plan takes you back to Plan. If you opened Log from the dashboard ring or weekly grid, tap **Dashboard** above the date to return to the same spot. Tap the current tab again to jump to the top of a long list.

On Android and in the web preview, use **Tab** and **Shift + Tab** on a keyboard to move through the open sheet. **Escape** goes back one step. Closing a meal review returns you to the meal you selected. Closing the logger returns you to the button you used to open it.

## Dashboard

The Midnight Mint dashboard shows today's energy left or over, eaten and targeted. The pink, yellow and blue arcs show protein, fat and carbs. The numbers below the dial give exact amounts. Open **Near me** to find a meal or tap a day in the weekly grid to open its log.

Scroll down for weigh-in, habits, water, nutrient and body measurements, energy balance and the charts for your plan.

### Leaving the app open overnight

Dashboard refreshes at local midnight and when you return to the app. If Log was showing today, it follows the new day. A day you chose in the past or future stays selected. A meal, drink or diary edit in progress keeps its original date. Tapping a block of empty hours in today's Log uses the current hour when it falls in that block.

<p align="center">
  <img width="225" alt="Sunday’s dashboard just before midnight" src="screenshots/sunday-night.png">
  <img width="225" alt="The same diary on Monday with a new week and Monday’s own totals" src="screenshots/monday-morning.png">
</p>

### Reviewing progress

Tap **This week** on Dashboard to compare energy, protein, fat or carbs with the previous week. The chart shows intake against each day's target. A striped bar indicates an incomplete day. The four buttons below switch the chart and show daily averages. Tap a day in the dashboard grid or a bar in the review to open that date in Log.

In Weight trend, Expenditure, Energy balance, Calories and macros and Goal progress, choose a date range and a grouping. Tap or drag across the plot, press an arrow or use the keyboard slider to read the value on a specific date. A separate figure shows scale weight, the likely range, a target or a projection where relevant. A weekly or monthly reading is the average of the data in that part of the selected range. The summary below always covers the whole range.

In **Calories and macros** or **Energy balance**, select **Daily**, choose a date and tap **Open food log**. Make a correction and use the link above the date to check the same point on the updated chart. A trip from the weekly review also keeps your week and nutrient selected.

<p>
  <img width="225" alt="Open the food log for 11 December from a daily protein reading" src="screenshots/chart-day.png">
  <img width="225" alt="The matching Friday in Log with a link back to Calories and macros" src="screenshots/chart-return.png">
</p>

The weekly averages use past days with a normal status and positive energy logged. Today, partial days, fasts and missing days stay out of those averages. A change from last week uses only weekdays completed in both weeks. [How the weekly figures are calculated](ALGORITHMS.md#weekly-review-and-chart-readings).

### Weigh in and track measurements

Type a weight, slide the ruler or step by 0.1 kg or lb. The dashboard and check-in start from the last reading. **Save weight** records the value. Choose **Add another** to enter a second reading on the same day. The trend uses their daily average. Open **Weight trend** to review or delete a reading.

Record body fat and 13 circumferences including neck, shoulders, chest, waist, hips and both biceps, forearms, thighs and calves. The body view includes waist-to-height and waist-to-hip ratios.

### Log water

On **Dashboard**, tap **+250** or **+500** for a drink in millilitres. Choose **Custom** to enter a different size. The last custom size in your diary becomes a third shortcut. The daily goal is in **Plan**.

For another day, choose the date in **Log** and tap the water drop beside the day status. Choose an hour, enter a whole amount in ml or pick a shortcut, then tap **Log**. You can edit a drink in the timeline or tap **Undo** after logging. Drinks count toward the water goal without changing calories or macros.

<p align="center">
  <img width="225" alt="Water tile with a 750 ml shortcut and an option to undo the drink" src="screenshots/water-shortcut.png">
  <img width="225" alt="Logging 600 ml of water at 6 PM on a previous day" src="screenshots/water-log.png">
</p>

## Log food

**Log** groups entries by hour. Use the week strip to change dates, switch between eaten and remaining amounts, or tap **+** beside an hour to start there. You can mark a day partial or fasted.

### Choose a day

Tap the **Food log** heading or the date that replaces it. A dot marks a day with a diary entry or a day marked partial or fasted. Use the month arrows, tap a date or jump straight to **Yesterday**, **Today** or **Tomorrow**. The keyboard arrows move by one day or one week. Press Enter to choose or Escape to cancel.

In the food logger, tap the date beside the time to change when the whole plate will be logged. You keep the hour, search and portions. The totals update for that day. Nothing goes into the diary until you log it.

<img width="240" alt="Calendar with a dot under each recorded day and shortcuts for yesterday, today and tomorrow" src="screenshots/diary-calendar.png">

### Build a plate

With an empty plate, **Log** records the displayed portion directly. Tap the food name first to change its amount or unit. Use **Add to plate** to build a meal. With a draft or while editing a recipe, **Add** keeps items on the plate. Check the date, hour and total before logging.

| Tab | What you can do |
| --- | --- |
| **Search** | Start with recent portions or favourites, repeat a meal or type a name. Results include saved foods, recipes, common foods, menus and packaged products. |
| **Scan** | Scan a barcode or type its number. Choose what to do if a local match is missing. |
| **AI** | Send a photo or description to a provider you have enabled. Review the estimated foods, portions and nutrients. Correct them in your own words. A second opinion from another model on the same service can update an unchanged meal after logging. Either estimate can be wrong. [Set up your provider](../README.md#ai-logging). |
| **Eat out** | Browse Australian chain menus, check published nutrition and adjust supported items. Find places from the dashboard too. |
| **Quick Add** | Enter energy in kcal or kJ and optional protein, fat, carbs and alcohol in grams. Check the energy implied by the macros. |
| **Library** | Create, find and edit your foods and recipes. |

### Put a plate aside

Close the logger and choose **Keep for later**, or use Android Back. Tap **+** to resume the same plate, search and Quick Add fields. The badge counts staged items. A dot means there is an unfinished entry with no staged items. Drafts last for the current app session only. Log your food before quitting the app.

If you tap a different hour in Log, choose **Keep original time** or **Move to** the new time. Neither action logs the food. To start over, close the logger and choose **Discard draft**. Finish or discard the current draft before editing a saved recipe, since the recipe editor uses the plate for its ingredients.

<p>
  <img width="225" alt="Keep a plate and Quick Add for later or discard the draft" src="screenshots/keep-plate.png">
  <img width="185" alt="Keep the original time or move a draft to another hour" src="screenshots/move-plate.png">
</p>

### Searching for food

Type a name in **Search** or **Library**. Tap the keyboard’s search key to see more results, or the **×** in the search box to start a new search with the keyboard open.

Tap a result to choose the amount and unit. **Share of daily targets** shows how much of the selected day’s energy, protein, fat and carbohydrate targets that portion would supply. You can enter fractions on the keypad, such as **1 / 2** for half a banana.

<p align="center">
  <img width="225" alt="Searching for chocolate chip cookies with the Android keyboard open" src="screenshots/typing.png">
  <img width="225" alt="An iPhone showing a banana portion and the selected day’s targets above the keypad" src="screenshots/portion-targets.png">
</p>

### When search finds no matches

Choose **Quick Add** for a one-off entry or **Create food** to keep it in Library. Both start with the name you searched for. Tap **Search** to return to the results. If you save a food with a different name, Search shows the new name.

Quick Add keeps your inputs while you switch tabs. If you start an entry and then find another food, tap **Add** to put it on the plate. **Review Quick Add** takes you back to the unfinished entry. **Clear form** starts over and leaves the plate alone. **Log all** includes the Quick Add entry and the plate in the preview and the diary. **Undo** removes that whole log together.

<p>
  <img width="225" alt="Search offers Quick Add or Create food for pear crumble" src="screenshots/search-miss.png">
  <img width="225" alt="Review Quick Add after adding a banana from Search" src="screenshots/quick-review.png">
  <img width="225" alt="Log all includes the banana on the plate and the pear crumble in Quick Add" src="screenshots/search-plate.png">
</p>

### Photograph a meal

After setting up AI logging, tap **+ → AI**. Use the whole screen to frame your meal. Tap **Describe** to add details such as the amount of cooking oil, or **Photos** to choose an existing picture.

Tapping the shutter or choosing a picture in the camera sends the photo and any note to your selected service. The preview fills the screen, so the full photo sent for analysis can include more at the edges. The calorie ring appears with the estimate. Review the foods and portions before logging.

Choose **Retake** to replace the last photo’s estimate. The existing foods stay on the plate until the new estimate succeeds. Use **Add another food** to include both photos. If a request fails, **Try again** resends the same details, including any correction.

<img width="480" alt="The same meal in the previous circular viewfinder and the new full-screen camera" src="screenshots/meal-camera-comparison.png">

Sample meal photo by [Sumit Bhatia on Unsplash](https://unsplash.com/photos/a-bowl-of-rice-chickpeas-and-salad-with-meat-g7WrssBb1Ak).

### Barcode lookup

**+ → Scan** opens the viewfinder. The keyboard button opens manual entry, which also works when camera access is denied. A valid barcode goes through custom foods and the bundled catalogue, including equivalent UPC and EAN forms.

On a miss, **Create food** fills the barcode locally. **Check online** sends this product number to Open Food Facts. The service sees the request and IP address. The camera image stays on the phone. Another barcode needs its own choice. A failed or incomplete lookup still allows creating a food. Edit a typed code or tap **Scan again** to discard a pending result. A request already sent cannot be taken back.

<p>
  <img width="225" alt="Choose a local food or an online barcode check" src="screenshots/barcode-choice.png">
  <img width="225" alt="Keep creating a food during a network failure" src="screenshots/barcode-offline.png">
</p>

### Repeat a meal or portion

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

### Near me

Search for an Australian suburb or postcode or use the device's location. Search for a place or dish, filter the list and compare two meals or select a map pin. **Best fit** uses the selected day's remaining energy and protein, including the draft plate, plus estimated walking time. The leading meal and each comparison show what would be left after eating that portion.

Tap a dish to adjust its serving, tap the venue to browse its menu, or use **Log** or **Add** for the portion shown. Places without a published menu offer optional AI menu estimates for review. See [Near me](EAT_OUT_NEAR_ME.md#current-experience) for coverage and limitations.

### Adjust a portion before logging

Tap a food on your plate. The keypad and food details take the place of the list and logging controls. Tap **Save** to update the amount or **Cancel** to leave it unchanged. Both return you to the same spot on the plate.

### Change, move or copy an entry

Tap a food's name to edit its amount or time. Quick adds also let you edit energy and macros.

Press and hold a food or tap its picture. For a grouped meal, hold the meal to act on all its foods, or expand it first to choose one ingredient.

- **Move** changes the day, the hour or both. Pick the destination and tap **Move** to see the entry there.
- **Copy** keeps the original in place. Choose a day in the week strip, adjust the hour if needed and tap **Paste**. The copy stays in the app until you paste it once, clear it, copy something else or close the app.

Use the copy icon beside an hour or the day status to copy that hour or the whole day. The × beside a food or grouped meal removes it.

### Undo a change

Tap **Undo** within eight seconds of the latest change. Deleting a whole meal still asks first. Undo restores every ingredient together, in its original order. After an edit, Undo brings back the previous portion, nutrients and hour, including for quick adds and water.

Undo also returns moved foods to their original day and hour or removes newly logged or pasted foods. A later change replaces the previous confirmation. Opening a sheet hides it without pausing the timer.

<img width="240" alt="Food log after deleting oats, with Undo above the navigation bar" src="screenshots/diary-undo.png">

### Custom foods and recipes

- In **Library**, create a food with a name, optional brand and barcode. Enter the label values per serving, 100 g or 100 ml. Use Australian or US formats, kJ or kcal, salt or sodium. Save the food or add it straight to the plate. Copy an existing food to make an editable version.
- Put at least two ingredients on a plate, choose **Save as recipe**, enter a name and the number of servings and add an optional cooked weight. Log by serving, by recipe or by weight when available. When you edit a recipe in Library, the header shows its name and the plate shows the ingredient totals. **Update recipe** leaves your diary unchanged.
- Tap the bin beside a saved food or recipe to review its name before deleting it. **Cancel** or Android Back keeps the item. Deleting it also removes it from Favorites. Previous diary entries and food already on the plate stay in place.

<p align="center">
  <img width="225" alt="Editing the ingredients in a banana oat bowl" src="screenshots/recipe-edit.png">
  <img width="225" alt="Confirm deleting a saved oat slice from Library and Favorites while keeping past entries" src="screenshots/library-delete.png">
</p>

## Food and nutrient data

**More → Food database** selects a region. Local search covers [USDA Foundation, FNDDS and SR Legacy, Australian AFCD, Open Food Facts products and Australian menus](FOOD_DATA.md). Generic foods from other regions can appear. Packaged products depend on the chosen region and catalogue. Missing nutrient values affect how much of a day can be assessed.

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

The nutrient explorer shows daily averages, data coverage and the most important food sources. Reference values depend on age and sex. Select a nutrient to override the floor, target or ceiling in settings or restore the standard values.

## Plan and check-ins

- **Profile and estimates** use age, sex, height, weight, activity and the selected equation for the starting estimate. **Plan → Estimates** offers adaptive or fixed expenditure and three speeds for smoothing weight. Adaptive estimates use recorded intake and weight changes and hold when data is insufficient. A confirmed fast counts as zero intake. Partial days and unmarked gaps are ignored. [How this works](ALGORITHMS.md).
- **Goals** cover losing, maintaining or gaining. Review a rate, projection and previous goals. The projection and measured trend are separate.
- **Coached** calculates energy and macros using your plan, diet, protein preference, calorie floor and distribution across the week. **Manual** keeps the targets you enter, including after check-in.
- **Check-in** is scheduled on your chosen weekday. Open Plan to weigh in, review the week for partial logs and fasts, then review new targets. A check-in records the targets used for subsequent days.

## Preferences and connections

**More → Display** offers kcal or kJ, kg or lb, clock options, light, dark or system appearance, reduced motion and mobile haptics. Set up the logger's starting tab, first and last hour and optional hourly totals. Logged entries outside those hours still appear.

Choose **System** to follow your phone’s theme. Pick **Light** or **Dark** to keep that appearance throughout the day. On Android you can change the theme, text size or display size while entering a meal. With larger text, Dashboard moves the date above the ring and the totals below it. The weekly grid uses day initials. Tap a column to open that day.

**More → Health Connect** on Android can read weight and body fat and write nutrition, water, weight and body fat with permission. Review the permissions and revoke them if needed. OpenMacro has no Apple Health sync.

## Updates

The signed [GitHub APK](../README.md#install) checks for a new release on launch. **More → About → Check for updates** checks again. Open the update on the dashboard. Android asks before installing. Keep the existing app installed to retain your diary.

The [Play build](DEVELOPMENT.md#google-play-bundle) excludes the GitHub updater and installer permission. The Play and [iPhone](APP_STORE.md) builds are in preparation. Tracking is free. [Extra palettes and hosted AI](SUPPORTER.md) are proposals.
