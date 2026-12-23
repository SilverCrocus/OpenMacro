# Food data

OpenMacro reads `foods.db` for foods and barcodes, `places.db` for venues and suburbs, and [separate JSON files](../crates/openmacro-app/data/chains) for Australian chain menus. The private diary is a different database. The [importers](../crates/openmacro-foods) are in this repository. The raw datasets and generated SQLite files are excluded from Git.

## What ships in 0.13.1

| Channel | Food snapshot | Food rows | With a barcode | Venue snapshot | Venues | Suburbs |
| --- | --- | ---: | ---: | --- | ---: | ---: |
| [GitHub Android APK](https://github.com/SilverCrocus/OpenMacro/releases/tag/v0.13.1) | 14 Dec 2026 | 212,508 | 197,580 | 14 Dec 2026 | 116,711 | 5,723 |
| [Australian store submissions](RELEASE.md#australian-store-submissions) | 19 Nov 2026 | 211,438 | 196,510 | 30 Nov 2026 | 116,711 | 5,723 |

These are database row counts. Some products are available by barcode only. Region selection also affects results. The two editions use different snapshots even though the app version matches. [Inspect a release](#inspect-a-released-catalogue) before comparing search results.

The [store credits page](https://slothkiwistudio.com/openmacro/credits/) provides the store catalogues, source notices, software licences and checksums. The venue snapshot uses Overture `2026-11-18.0` and removes query strings, fragments and unsuitable website links. Rebuilding from live sources can give different results. The 19 chain menus are separate from the catalogue download.

## Sources

| Dataset | What it adds | Licence | Credit |
|---|---|---|---|
| [USDA FoodData Central](https://fdc.nal.usda.gov/download-datasets/): FNDDS, Foundation Foods, SR Legacy | ~13,300 generic foods with portions (cups, slices, pieces) | Public domain (CC0) | "USDA FoodData Central" |
| [Australian Food Composition Database](https://www.foodstandards.gov.au/science-data/food-nutrient-databases/afcd/data-files) Release 3 | 1,588 Australian generic foods | CC BY 4.0 ([FSANZ copyright](https://www.foodstandards.gov.au/legal-policies/copyright)) | "Food Standards Australia New Zealand" |
| [Open Food Facts](https://world.openfoodfacts.org/data) CSV export | Australian and US packaged products with barcodes | Database ODbL, contents DbCL | "Open Food Facts contributors" |

The credit text is stored in the database (`meta.attribution`) and shown in the app under **More → Food database**.

**Open Food Facts licence:** under the ODbL, the bundled `foods.db` is a derived database and must be offered under the ODbL too. The app's code has its own licence; see [LICENSE](../LICENSE).

## Fast-food chain menus

The **Eat out** tab (and search) has the menus of Australian fast-food chains. They aren't in `foods.db`: each chain is one JSON file in [`crates/openmacro-app/data/chains/`](../crates/openmacro-app/data/chains), built into the app.

- **Chains:** Betty's Burgers, Boost Juice, Domino's, Grill'd, Guzman y Gomez, Hungry Jack's, KFC, McDonald's, Nando's, Oporto, Pizza Hut, Red Rooster, Roll'd, Schnitz, Soul Origin, Subway, Sushi Hub, THISBOWL and Zambrero.
  - **Left out:** Taco Bell publishes no nutrition in Australia. Mad Mex's nutrition calculator builds meals from parts, and its preset meals leave out the filling, so there are no standard items to list; several of its ingredients' figures also fail the energy check below.
  - **Sold singly:** Sushi Hub's hand rolls and nigiri are listed one at a time, so a suggestion is several of them, as pizza is by the slice. Sushi Hub's page doesn't say what each figure covers: hand rolls and nigiri are read as one each, and anything bigger, such as its tamagoyaki, as one serve.
  - **No meals:** Boost Juice is drinks and snacks, so it's in search and has a menu, but gets no meal suggestions.
- **Source:** each chain's own published nutrition information (its website or the nutrition guide it links to). Every file records the page or PDF and its date, and the app shows them under the chain's menu. These figures aren't openly licensed like the datasets above. They're the chains' public nutrition facts, kept with their source.
- **Values:** per serve, as published: energy in kJ, protein, fat, saturated fat, carbohydrate, sugars, fibre and sodium. Available carbohydrate has fibre added back, as for the AFCD. Only some chains publish fibre (GYG and Subway, and for some items Grill'd, Boost Juice and Roll'd), so for the rest the carbohydrate is available carbohydrate, slightly under the total. A serve whose weight isn't published is logged by the serve only (no grams), and copying it to a custom food asks for its weight. Grill'd prints no serve weights, but its panels give each figure per serve and per 100 g, so its weights are worked out from the two (energy, cross-checked against protein or fat).
- **Leave off:** an item's `leave_off` lists what a customer can ask to leave off it (mayo and other creamy sauces, cheese, bacon, sour cream, guacamole, butter, sweet sauces, dressings). The list comes from the chain's own product description, ingredient list or build. The app offers these as toggles on the item, and logs the item without them under its own id (`…~no-mayo`).
  - **Chain figures:** a part's figures are the chain's own where it publishes them, in the file's `parts` with their source. Some come from the chain's add-on or remove options, or from the difference between two items that differ only by that part.
  - **Energy only:** where a chain publishes only a part's energy, the rest is filled in from a typical serve of that kind, scaled to that energy.
  - **Estimates:** where a chain publishes nothing for a part, the app estimates it from a typical serve and shows it as "about". Items under 300 kcal and pizza slices only get parts with chain figures, because a typical serve is too much for them.

  Typical serves are sized to the median energy of the parts chains do publish. Per 100 g values are from AFCD Release 3, or USDA FNDDS where AFCD has no match:

  | Kind | Serve | Per 100 g from |
  |---|---|---|
  | mayo | 11 g | AFCD F005441 Mayonnaise, traditional |
  | cheese | 15 g | AFCD F002428 Cheese, cheddar, processed |
  | cheese sauce | 30 g | FNDDS 2705808 Cheese sauce |
  | bacon | 15 g | AFCD F000231 Bacon, shortcut, fried |
  | sour cream | 25 g | AFCD F003269 Cream, sour, regular fat |
  | guacamole | 50 g | FNDDS 2709307 Guacamole |
  | butter | 6 g | AFCD F001973 Butter, salted |
  | sweet sauce | 20 g | AFCD F007987 Sauce, barbecue |
  | dressing | 30 g | AFCD F003607 Dressing, French or Italian |
- **Ids:** each item has a fixed `id` in its file. Logged entries and favourites find the item by it, so keep it when refreshing a chain, even if the chain renames the item.
- **What's left out:** limited-time items, anything whose figures don't add up (the energy must be within about 15% of 17 kJ/g protein + 37 kJ/g fat + 17 kJ/g carbohydrate + 8 kJ/g fibre), and anything whose figures disagree with another the chain publishes, such as the kJ on its menu.
- **Suggestions:** meal-sized orders that fit the calories left today, with the most protein per calorie first. See [how meals are ranked](ALGORITHMS.md#chain-menus).
- **Updating:** menus change. To refresh a chain, update its items from the chain's current guide, keeping each item's `id`, and update `source.published` and `source.accessed`.

## Places to eat (`places.db`)

Eat out near me searches a second SQLite file, `places.db`: Australia's places to eat from [Overture Maps](https://docs.overturemaps.org/guides/places/) (CDLA-Permissive-2.0; credit "Overture Maps Foundation"), with opening hours and vegetarian tags from [OpenStreetMap](https://www.openstreetmap.org/copyright) (ODbL; credit "© OpenStreetMap contributors"). It isn't committed to git either:

```bash
python3 -m pip install duckdb
python3 scripts/places/extract-overture.py 2026-11-18.0
curl -fL -o data/raw/places/australia-latest.osm.pbf \
    https://download.geofabrik.de/australia-oceania/australia-latest.osm.pbf
python3 scripts/places/extract-osm.py data/raw/places/australia-latest.osm.pbf
cargo run --locked --release -p openmacro-foods --features import --bin build-places-db -- \
    data/raw/places/overture-au.csv data/places.db --release 2026-11-18.0 \
    --osm data/raw/places/osm-au.csv
cp data/places.db crates/openmacro-app/assets/places.db
```

- **Overture:** the extract reads only Australia's part of Overture's files from their public bucket and takes about a minute.
- **OpenStreetMap:** Geofabrik's Australia extract is about 1 GB; reading its food places takes seconds. `--osm` is optional: without it, places have no hours.
- **Licence:** with OpenStreetMap's hours in it, `places.db` is a derived database under the ODbL, as `foods.db` is. The app credits both sources under **More → Food database**, and the steps above show how to build a new snapshot. Then build the app with `--features bundled-places` (the Android and iOS scripts add it when the file is there). What's kept, how places get their kind and how chain branches are matched are in [EAT_OUT_NEAR_ME.md](EAT_OUT_NEAR_ME.md) and `crates/openmacro-foods/src/import/places.rs`.

## Building `foods.db`

1. Download the datasets into `data/raw/`:

   ```text
   data/raw/
     usda/   FoodData_Central_survey_food_csv_<date>.zip      (unzipped)
             FoodData_Central_foundation_food_csv_<date>.zip  (unzipped)
             FoodData_Central_sr_legacy_food_csv_2018-04.zip  (unzipped)
     afcd-r3/AFCD Release 3 - Nutrient profiles.xlsx
     off/    en.openfoodfacts.org.products.csv.gz             (~1.3 GB, not unzipped)
   ```

2. Build the database and copy it into the app's assets:

   ```bash
   cargo run --locked --release -p openmacro-foods --features import --bin build-food-db -- data/raw data/foods.db
   cp data/foods.db crates/openmacro-app/assets/foods.db
   ```

   The importer streams the Open Food Facts file. Two options control the size of the result.
   - `--skip-off`: generic foods only (about 7 MB).
   - `--us-min-scans N`: keep only US products scanned at least N times (default 1).

3. Build the app with the database bundled:

   ```bash
   dx build --package openmacro-app --platform android --target aarch64-linux-android --features bundled-foods
   ```

   Without `bundled-foods` (CI, the web preview), the app falls back to its small built-in sample list.

## Conventions

- **Units:** nutrients are per 100 g in the units of `openmacro_core::nutrients` (kcal, g, mg, µg). Kilojoules are divided by 4.184.
- **Carbohydrate:** stored as *total* carbohydrate including fibre (the US label convention). AFCD and Australian-only Open Food Facts products report available carbohydrate, so the importer adds fibre back. Net carbs are derived in the app as carbs − fibre.
- **Omega-3:** ALA + EPA + DHA + DPA where those are reported. **Omega-6:** linoleic + arachidonic acid.
- **Regions:**
  - USDA foods are tagged US and AFCD foods AU. Open Food Facts products are tagged from `countries_tags`.
  - Generic foods from every region show in search, with the user's region ranked higher.
  - Branded products only show for the user's region.
- **Duplicates:** USDA foods with the same name keep the first dataset imported, in the order FNDDS, then Foundation, then SR Legacy.
- **Plausibility filter:** a food must have energy, protein, fat and carbs; no negative values; at most 950 kcal per 100 g; and protein + fat + carbs at most 110 g per 100 g.

## Inspect a released catalogue

The signed [GitHub Android APK](https://github.com/SilverCrocus/OpenMacro/releases/tag/v0.13.1) is a ZIP archive. Each 0.13.1 APK includes the SQLite files used for local search. The filenames contain a build hash. The two architectures for the same release use the same data. Download one APK, [check the signature and file hash](../SECURITY.md#verify-an-android-download), and extract the files into a new directory.

```bash
apk=/path/to/openmacro-0.13.1-arm64-v8a.apk
out=$(mktemp -d)
unzip -p "$apk" 'assets/foods-*.db' > "$out/foods.db"
unzip -p "$apk" 'assets/places-*.db' > "$out/places.db"
sqlite3 -readonly "$out/foods.db" "SELECT * FROM meta; SELECT count(*), count(nullif(barcode, '')) FROM food;"
sqlite3 -readonly "$out/places.db" 'SELECT * FROM meta; SELECT count(*) FROM place; SELECT count(*) FROM suburb;'
```

For the store submissions, use **Download the food and place databases** on the [credits page](https://slothkiwistudio.com/openmacro/credits/). Compare the downloaded ZIP’s SHA-256 digest to the published value, then extract `foods.db` and `places.db` from the root of the ZIP. Run the same read-only queries in their directory. The archive includes licences and a manifest.

These files contain catalogue data only. The app creates the private diary separately. The [release workflow](../.github/workflows/release.yml) rebuilds both catalogues. Dates and counts can change with each source snapshot. The [GitHub preflight](DEVELOPMENT.md#android) compares packaged bytes to the build inputs and checks the search index, menu links and embedded credits.

## Historical example from October 2026

These figures describe an earlier import. Use the commands above for the contents of a particular release.

| Source | Foods |
|---|---|
| USDA FNDDS | 5,431 |
| USDA Foundation | 298 |
| USDA SR Legacy | 7,611 |
| AFCD Release 3 | 1,588 |
| Open Food Facts (AU 11,678 · US 35,623 · both 135) | 47,436 |
| **Total** | **62,364** (21.5 MB) |
