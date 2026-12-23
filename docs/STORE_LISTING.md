# OpenMacro store listing

**Submitted copy for English (Australia), Play 1313 and iOS 1314.** See the [dated release record](RELEASE.md#australian-store-submissions) for submission and availability information. The [independent GitHub APK](releases/0.13.1.md) has separate features and distribution. Both stores use the published [support](https://slothkiwistudio.com/openmacro/support/), [privacy](https://slothkiwistudio.com/openmacro/privacy/) and [account deletion](https://slothkiwistudio.com/openmacro/delete/) pages.

## Listing fields

| Field | Australian listing |
| --- | --- |
| App name | OpenMacro |
| App Store subtitle | Calorie & macro tracker |
| App Store keywords | food,diary,nutrition,protein,carbs,weight,meal,barcode,restaurant,offline,portion,australia |
| App Store promotional text | Compare two meals before you order. See the calories and protein each would leave for the rest of your day. |
| Google Play short description | Track calories and macros, scan barcodes and compare Australian menus. |

Keep proposed keyword and title experiments separate from this record. Check [App Store names and subtitles](https://developer.apple.com/help/app-store-connect/reference/app-information/app-information/), [version information](https://developer.apple.com/help/app-store-connect/reference/app-information/platform-version-information/) and [Google Play listing fields](https://support.google.com/googleplay/android-developer/answer/9859152?hl=en) before submission.

## Google Play description

See how lunch fits your day before you order. OpenMacro shows the calories, protein, fat and carbs each meal would leave, then lets you log the portion you actually eat.

Log your way

Scan a barcode, search foods offline or enter your own numbers. Repeat yesterday’s breakfast with the portions you used last time. Save recipes, change a serving or switch between calories and kilojoules.

Compare meals before you order

Search an Australian suburb or postcode, or use your location. Put two dishes from supported chains side by side to see how each would change your daily totals. Coverage varies by venue.

Choose a goal or just keep a diary

Start logging without a target, or make a plan to maintain, gain or lose weight. Follow your weight trend, compare weeks and review suggested targets at check-in. You decide what to change.

Keep your diary on your phone

The tracker works without an account or ads. Export a backup before changing phones. Maps and optional online barcode searches need internet access. You can connect Health Connect to import weight and body fat and share meals, water and measurements.

Optional AI estimates

Sign in by email for one meal photo estimate per day. You choose what to send to OpenAI. Check the estimated foods and adjust portions by hand before logging.

OpenMacro Plus includes up to 10 AI actions per day, including up to two menu scans. Describe a meal, correct an estimate or scan a menu, choose dishes and set your share of each. Allowances reset at midnight Sydney time. Estimates require internet access and may pause if the shared service budget or prepaid credit runs out. The diary remains available.

Plus is an optional monthly or annual subscription. Eligible annual subscribers can try seven days free. The annual charge applies when the trial ends. Plans renew automatically unless cancelled before the next charge in Google Play.

For adults aged 18 and over. Food values and meal estimates can be inaccurate. OpenMacro is not a medical device and does not diagnose, treat, cure or prevent any medical condition. Consult a qualified healthcare professional for medical advice, diagnosis or treatment.

## App Store description

See how lunch fits your day before you order. OpenMacro shows the calories, protein, fat and carbs each meal would leave, then lets you log the portion you actually eat.

Log your way

Scan a barcode, search foods offline or enter your own numbers. Repeat yesterday’s breakfast with the portions you used last time. Save recipes, change a serving or switch between calories and kilojoules.

Compare meals before you order

Search an Australian suburb or postcode, or use your location. Put two dishes from supported chains side by side to see how each would change your daily totals. Coverage varies by venue.

Choose a goal or just keep a diary

Start logging without a target, or make a plan to maintain, gain or lose weight. Follow your weight trend, compare weeks and review suggested targets at check-in. You decide what to change.

Keep your diary on your phone

The tracker works without an account or ads. Export a backup before changing phones. Maps and optional online barcode searches need internet access.

Optional AI estimates

Sign in by email for one meal photo estimate per day. You choose what to send to OpenAI. Check the estimated foods and adjust portions by hand before logging.

OpenMacro Plus includes up to 10 AI actions per day, including up to two menu scans. Describe a meal, correct an estimate or scan a menu, choose dishes and set your share of each. Allowances reset at midnight Sydney time. Estimates require internet access and may pause if the shared service budget or prepaid credit runs out. The diary remains available.

Choose a monthly or annual subscription. Eligible annual subscribers can try seven days free, then pay the annual price. Payment is charged to your Apple Account. Plans renew automatically unless cancelled at least 24 hours before the trial or billing period ends. Manage or cancel in your App Store subscriptions.

For adults aged 18 and over. Food values and meal estimates can be inaccurate. OpenMacro is not a medical device and does not diagnose, treat, cure or prevent any medical condition. Consult a qualified healthcare professional for medical advice, diagnosis or treatment.

Privacy policy https://slothkiwistudio.com/openmacro/privacy/
Terms of use https://www.apple.com/legal/internet-services/itunes/dev/stdeula/

## Platform details

- Google Play includes Health Connect. Only the iPhone listing includes Apple’s standard terms. Both describe the daily and shared service limits.
- Use [the approved icon source](../crates/openmacro-app/ios/Assets.xcassets/AppIcon.appiconset/AppIcon.png) for the iPhone build. The Play icon is a square 512 px RGBA PNG version of the same artwork. Keep the full-bleed background. Play applies the mask.
- The Play feature graphic uses the introductory dial and OpenMacro’s own food illustrations. Its alternative text is “Find meals that fit your day. Salad and fruit inside a three-colour macro dial.”

![Find meals that fit your day. Salad and fruit inside a three-colour macro dial.](../promo/store/feature.png)

## Screenshots in order

The submission uses the same order on both platforms. Show the app running, with its own controls and native system bars. The first three screens answer what is left, where to eat and how to log again.

| File | Suggested alternative text |
| --- | --- |
| 01-dashboard.png | The daily dial shows calories left. The weekly grid tracks calories, protein, fat and carbs. |
| 02-nearby.png | Compare chicken and a salad in Melbourne and check the remaining calories and protein. |
| 03-repeat.png | Repeat last night’s chicken and potato or use the last portion of a recent food. |
| 04-portion.png | Half a cup of oats with calories, macros, serving units and a portion keypad. |
| 05-week.png | Daily protein and a comparison of five matched weekdays with the previous week. |
| 06-trend.png | A month of scale readings alongside the weight trend and a selected date. |
| 07-diary.png | The food log shows breakfast, portions and daily totals in light mode. |
| 08-plan.png | The next check-in, goal and this week’s calorie and macro targets in light mode. |

## Repeat the shoot

Run the example generator below from this repository. It creates a local diary. Capture the final images on the candidate app, since store setup, AI and billing screens differ from this checkout.

1. Use an isolated simulator or test phone with no real profile. Generate a new synthetic backup for the local date. The ignored test writes only to a new file and never opens the user’s database.

   ```bash
   example_dir="$(mktemp -d)"
   OPENMACRO_DEMO_OUTPUT="$example_dir/Example.json" cargo test --locked -p openmacro-app write_example_diary -- --ignored
   ```

2. Copy that file to the test device. Open **More → Backup and export** and review the selected backup. **Confirming restore replaces the local diary.** Use a test profile with AI and health connections off. The fixture contains neither connection. Importing a backup keeps the receiving phone’s connections.
3. Launch the mobile app and check that the example week matches the device date. Set Dark, kcal and kg. Capture Dashboard, then **Near me → 3000 → Melbourne → Compare**. Choose two different dishes using **Switch dish**. Place order, hours and restaurant coverage can vary.
4. Tap **+** for the repeat card. Tap a food’s name to show its portion without logging it. Return to **Dashboard → This week → Protein**. For the trend, open **Weight trend**. Switch to Light in **More → Display**, then capture **Log** and **Plan**. Review the keyboard, text size, status bar, notifications and bottom navigation at full resolution. Check that the date, measurements and food history are synthetic throughout.
5. For this portrait set, export non-interlaced 8-bit RGB PNGs without alpha in `App-Store/` at 1320 × 2868 and `Google-Play/` at 1080 × 1920. These are the chosen sizes for the phone set. Recheck [Apple screenshot sizes](https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications/) and [Google Play graphic requirements](https://support.google.com/googleplay/android-developer/answer/9866151?hl=en) if platform, device support or artwork changes.
6. Put `feature.png` and `icon.png` in `Google-Play/`. To edit the feature graphic, open [feature.html](../promo/store/feature.html) locally, wait for the bundled Inter font and four SVGs, then capture the 1024 × 500 main element at 1× with no browser chrome. Export as RGB. Keep test backups and the uncompressed screenshot sets outside Git.
7. Run `python3 scripts/check-store-assets.py /path/to/Store-Assets`. It checks filenames, dimensions, PNG headers, compression, checksums and local size limits. A human still needs to check the content and validate the signed release in each console.

## Review notes for the publisher

**Skip** opens the tracker without an account. A reviewer can search locally, add a portion, compare meals and undo a log. **More → AI logging** opens optional sign-in. Use the confidential review fields for any access instructions. A reviewer can accept or decline sharing before sending an example. To scan a menu, open **Eat out → Near me**, choose a venue and tap **Scan the menu**. For the free path, use a clear photo of food. Verify the results, adjust grams and check the daily balance.

Keep credentials out of this file and out of screenshots. Use the [launch checklist](RELEASE.md) before distribution.
