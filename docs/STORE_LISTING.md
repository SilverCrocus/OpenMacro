# OpenMacro store listing

**Unpublished draft for English (Australia).** The [GitHub update](releases/0.12.2.md) is independent of store submission. The owner should approve the wording, publisher identity, data rights and disclosures against the final signed build. The suggested name still needs a store availability check.

## Listing fields

| Field | Draft |
| --- | --- |
| App name | OpenMacro |
| App Store subtitle | Calorie & macro tracker |
| App Store keywords | food,diary,nutrition,protein,carbs,weight,meal,barcode,restaurant,offline,portion,australia |
| App Store promotional text | Out for lunch? Compare two meals from nearby Australian chains and see what each would leave for the rest of your day. |
| Google Play short description | Track calories and macros, repeat meals and compare nearby Australian menus. |

Check [App Store names and subtitles](https://developer.apple.com/help/app-store-connect/reference/app-information/app-information/), [version information](https://developer.apple.com/help/app-store-connect/reference/app-information/platform-version-information/) and [Google Play listing fields](https://support.google.com/googleplay/android-developer/answer/9859152?hl=en) before submission.

## Description for both stores

Find meals that fit your day. OpenMacro shows how many calories and how much protein, fat and carbohydrate you have left. Compare two meals before ordering, or log a favourite breakfast in a couple of taps.

**Eating out in Australia**

Search a suburb or postcode, or share your location. Compare meals at supported Australian chains, see the difference each would make to your day and adjust a portion before logging. Coverage varies. Menus, nutrition values, distances and opening hours are estimates.

**Logging at home**

Search foods offline, repeat a meal with its previous portions, scan a barcode or enter the number by hand. Save your own recipes and foods. Switch between calories and kilojoules, kilograms and pounds, or light and dark mode.

**Looking back**

See your week at a glance. Compare the same weekdays across two weeks, open a day’s food log or tap a point on your weight chart. Review your targets at check-in as you build up a record of meals and weigh-ins.

**Your diary**

Start without an account. Your diary is stored on your device. Export a backup before changing phones. Maps and online barcode lookups use internet services. Optional AI logging uses a provider you choose and may require your own API key. The provider may charge you. Review estimates before logging.

OpenMacro provides general nutrition information for adults. It is not a medical device and cannot diagnose, treat, cure or prevent a medical condition. Consult a qualified healthcare professional for medical advice, diagnosis or treatment.

## Platform details

- For Google Play, add the following sentence to the diary paragraph after testing the requested permissions. “You can connect Health Connect to import weight and body fat and share logged meals, water and measurements.” Keep this sentence out of the iPhone listing.
- Keep [Supporter previews](SUPPORTER.md), hosted AI, prices and accuracy comparisons out of both listings. They need separate release decisions. The web demo has a smaller food catalogue and clears on refresh.
- Use [the approved icon source](../crates/openmacro-app/ios/Assets.xcassets/AppIcon.appiconset/AppIcon.png) for the iPhone build. The Play icon is a square 512 px RGBA PNG version of the same artwork. Keep the full-bleed background. Play applies the mask.
- The Play feature graphic uses the introductory dial and OpenMacro’s own food illustrations. Its alternative text is “Find meals that fit your day. Salad and fruit inside a three-colour macro dial.”

![Find meals that fit your day. Salad and fruit inside a three-colour macro dial.](../promo/store/feature.png)

## Screenshots in order

Use the same order on both platforms. Show the app running, with its own controls and native system bars. The first three screens answer what is left, where to eat and how to log again.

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

1. Use an isolated simulator or test phone with no real profile. Generate a new synthetic backup for the local date. The ignored test writes only to a new file and never opens the user’s database.

   ```bash
   example_dir="$(mktemp -d)"
   OPENMACRO_DEMO_OUTPUT="$example_dir/Example.json" cargo test -p openmacro-app write_example_diary -- --ignored
   ```

2. Copy that file to the test device. Open **More → Backup and export** and review the selected backup. **Confirming restore replaces the local diary.** Use a test profile with AI and health connections off. The fixture contains neither connection. Importing a backup keeps the receiving phone’s connections.
3. Launch the mobile app and check that the example week matches the device date. Set Dark, kcal and kg. Capture Dashboard, then **Near me → 3000 → Melbourne → Compare**. Choose two different dishes using **Switch dish**. Place order, hours and restaurant coverage can vary.
4. Tap **+** for the repeat card. Tap a food’s name to show its portion without logging it. Return to **Dashboard → This week → Protein**. For the trend, open **Weight trend**. Switch to Light in **More → Display**, then capture **Log** and **Plan**. Review the keyboard, text size, status bar, notifications and bottom navigation at full resolution. Check that the date, measurements and food history are synthetic throughout.
5. For this portrait set, export non-interlaced 8-bit RGB PNGs without alpha in `App-Store/` at 1320 × 2868 and `Google-Play/` at 1080 × 1920. These are the chosen sizes for the phone set. Recheck [Apple screenshot sizes](https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications/) and [Google Play graphic requirements](https://support.google.com/googleplay/android-developer/answer/9866151?hl=en) if platform, device support or artwork changes.
6. Put `feature.png` and `icon.png` in `Google-Play/`. To edit the feature graphic, open [feature.html](../promo/store/feature.html) locally, wait for the bundled Inter font and four SVGs, then capture the 1024 × 500 main element at 1× with no browser chrome. Export as RGB. Keep test backups and the uncompressed screenshot sets outside Git.
7. Run `python3 scripts/check-store-assets.py /path/to/Store-Assets`. It checks filenames, dimensions, PNG headers, compression, checksums and local size limits. A human still needs to check the content and validate the signed release in each console.

## Review notes for the publisher

No OpenMacro login is required. Use **Skip** for the dashboard or set up a plan. Tap **+** to search and log a food. Near me works with the postcode 3000 without GPS. Meal suggestions depend on availability and time. Weekly comparison needs completed days in both weeks. AI starts off. Describe how to exercise any optional services under the stores’ review arrangements without including a personal API key or real diary.

Before distribution, work through the [launch checklist](RELEASE.md).
