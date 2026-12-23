# Eat out near me

[Compare two meals](#current-experience) · [Scan a menu](#scan-the-menu) · [Filter places](#search-and-filters) · [Understand the ranking](ALGORITHMS.md#nearby-meals)

## Current experience

Open **Near me** from the dashboard for a focused meal list, or choose **+ → Eat out → Near me** to keep the logger tabs visible. The dashboard starts at the current day and hour. An existing plate keeps its date, hour and items. Choose **Use my location** or search for a suburb. Tap the area name to change it. Coverage is Australian. The web preview and builds without `places.db` offer **Explore Melbourne** with sample places.

To search without location permission, type the start of a suburb or postcode. OpenMacro shows up to six choices from the local database, busiest first. Duplicate spellings with the same name, state and postcode share the busiest result’s centre. Melbourne, Melbourne CBD and Melbourne Airport remain separate. Postcodes with leading zeroes work.

With a plan, the dials show energy and protein left or over for the selected day, including the draft plate. **Best fit** ranks one portion per branch using remaining energy, protein and estimated walk. The first meal previews **After this meal**. The daily balance uses the same rounding as the dashboard, so logging that serving keeps the projected balance. Other sorts are **Shortest walk**, **Most protein** and **Fewest calories** (**Least energy** in kJ). See [how portions and ranks are calculated](ALGORITHMS.md#nearby-meals).

- Tap the dish or portion to adjust the exact serving shown. Tap the restaurant to browse its full menu. **Log** records the displayed portion at the selected time and offers **Undo**. **Add** keeps it on an existing plate or in a recipe being edited.
- **Compare** shows up to two portions side by side, including walk, energy, macros and the balance after each choice. **Switch dish** replaces either column when another meal is available. **Filters** opens search and sorting in Compare. A count shows how many constraints and sort changes are active. **Done** closes the controls without resetting the pair. The list and map keep search visible.
- **Map** uses the same results. Tap an energy label or dot, or use the **Place** selector, to preview a meal or place and get **Directions**. The selected meal comes first when returning to **List**. Changing the area, search, filters or sort clears the selection.
- Places without a suggested meal follow the meals in distance order. Open a venue for its available details, cuisine tips or a [menu scan](#scan-the-menu). You can always use **Search** or **Quick Add** without AI.

| Meals | Map | Compare |
|---|---|---|
| ![Meal list and the projected daily balance](screenshots/nearby-meals.png) | ![Map and selected branch in Melbourne](screenshots/nearby-map.png) | ![Two meals and the totals after each](screenshots/nearby-compare.png) |

The list and map show the web preview’s Melbourne sample. Compare shows the Android app with an example diary. Map data from OpenFreeMap, OpenMapTiles and OpenStreetMap contributors.

### Scan the menu

**Published chain menus and comparisons are free.** To estimate a menu OpenMacro doesn’t have, open **+ → Eat out → Near me**, find the venue and tap its name. The steps depend on the [edition](../README.md#choose-your-edition).

#### Google Play and iPhone with Plus

1. Choose **Scan the menu**. Sign in and review sharing if prompted. Choose up to three pages. Tap a page to zoom or remove it. Only **Send menu to OpenAI** submits the pages.
2. Read up to 20 dishes in printed order. Open **Photo** to check a line against the original. Longer menus offer search. You can also sort by protein, energy or, with targets and a suitable main, **Best fit**.
3. Tap a dish to see its full description and change your share from ¼ to 2 servings. For a shared set menu you might choose ½ of a main and ¼ of a side. Tap a selected dish again to edit or remove it.
4. Tap **Review plate** to check the time, portions and totals. **Back to menu** keeps your position. Log once when you are ready. [Undo](FEATURES.md#undo-a-change) reverses the diary entry.

One successful scan uses one of the [two daily menu scans within Plus](SUPPORTER.md#the-offer). Changing shares and adding dishes use the returned figures locally.

#### GitHub APK 0.13.1

Choose **Snap the menu** with a [personal provider](../README.md#github-apk). Add up to three photos, then select **Read the menu**. Expand the remaining dishes below **Best for your day**. **Put on plate** sends a further estimate request for that dish, so the totals can change and the provider may charge again.

Both flows estimate nutrition from menu text. Check the portion you actually ate. A restaurant can confirm ingredients and allergens. Leave faces and payment details out of the photos.

### Search and filters

Search matches a place's name, chain, kind or suburb. Each remaining word must appear in the name or category of the same menu item. For example, `grilld hot bird` finds HotBird at Grill'd. Accents, case and apostrophes are ignored. Explicit dish searches can find sides, drinks and breakfast items at any time.

All selected filters apply together.

| Filter | Rule |
|---|---|
| High protein | The dish gets at least 25% of its energy from protein. |
| Walk ≤ 5 min | The displayed estimate is at most five minutes, based on straight-line distance at 5 km/h. |
| Under budget | The portion fits the energy left for the selected day. |
| Bowls & salads | The dish belongs to this menu section. Places without menus qualify by kind, including salad, poke, açaí and health-food venues. |
| Open now | Known hours indicate the place is open at the device's current local time. The chip appears when at least a quarter of nearby places have readable hours. |
| Has nutrition | OpenMacro has a menu for the branch, including venues with only drinks or snacks. |
| Vegetarian options | The venue has a vegetarian or vegan tag. Individual dishes are unverified, so this filter shows places only. |

The search checks 2, 5 and 10 km in turn, stopping at the first radius with at least ten places before filtering. It displays up to 60 results. Place lookup runs on the device. The list works offline. Opening the map loads tiles from OpenFreeMap for the area shown.

## Original implementation history

<details>
<summary>Earlier layouts, menu experiments and accuracy results</summary>


The following notes record the original implementation, experiments and design options. References to personal providers and **Put on plate** describe the GitHub flow. For instructions on the submitted store apps, use [Scan the menu](#scan-the-menu).

### Phase 4: Snap the menu

- **Where:** on the page of a place without a menu, between the note that it has none and *Ordering lighter*. Those places' rows in the list say "No nutrition published. Snap the menu to get picks." Without AI set up, the button is *Set up AI to read menus*, which opens More.
- **Photos:**
  - Up to 3, from the phone's photo picker. On iPhone it also offers the camera; on Android it offers photos already taken.
  - Each is scaled to at most 1,600 pixels on its longer side, so small print stays readable.
  - They're sent only when the user taps *Read the menu*, and only to their own AI service.
- **Reading:**
  - `openmacro-ai`'s `menu` module asks for each dish's name, description and course (main, side, starter, dessert or drink).
  - It also asks for each dish's estimated energy and macros for a restaurant serve. The model isn't told the user's targets.
  - Drinks, and add-ons on their own, are left out.
  - Each dish is read on its own, so one without a name or with impossible figures is dropped rather than failing the menu.
  - If the answer hits the model's length limit, the dishes before the cut are kept, with a note that some may be missing.
- **Results:** small copies of the photos, how many dishes were read, and the calories and protein left today.
- **Best for your day:** up to three mains, ranked by the same rules as a chain's suggestions. Each shows "about" energy (rounded to 10) and protein, and its description.
  - The rest are under "N more dishes", in menu order.
  - A note says these are estimates from the menu's words, and that restaurant meals often come out bigger than they sound.
- **Put on plate:** asks AI logging to estimate the dish again from its name, description and the kind of place. Its foods go on the plate to check before logging, as with *Describe*.
- **Put on plate guards:** an answer that arrives after the plate was logged or discarded, or after *Start again*, is dropped, as in AI logging.
- **Differences from the plan below:**
  - Dishes have no tips of their own (see [Not built, and why](#not-built-and-why)).
  - Breakfasts count as meals at any hour, where a chain's breakfast counts only before 11 am: a menu's words don't say when a dish is served.
- **Tested:** against a stand-in OpenAI-compatible server (the "Other" service), as no real key was used.
  - **iOS 27.2 Simulator:** *Set up AI to read menus* opened More, then a menu photo was chosen from the photo library. It read 6 dishes, picked a chicken poke bowl, salmon don and pork belly bao, and *Put on plate* filled the plate and named it after the dish.
  - **Android 15 emulator:** the same through Android's photo picker and the app's own HTTP requests, including "3 more dishes".
  - **Web preview:** an unreachable service gave "Couldn't reach the AI service", with *Try again*.
- **Accuracy check:** `menu-eval` (in `openmacro-ai`, with the `eval` feature) measures this:
  - It types out each of the 19 chain menus without its figures, asks a model to estimate every dish, and compares the estimates with the chains' figures. Drinks, sauces and items under 20 kcal are left out, as the prompt asks the model to leave them out.
  - It asks as the app does: free-form JSON for providers whose schemas aren't reliable (OpenRouter, Anthropic and other services).
  - It reports the share within 10% and 20%, the median error and bias, and the protein error.
  - It also checks the picks: whether the app's top three from the estimates are still good by the real figures. A good pick is really a meal-sized main, within 10% of the meal's budget, with at least 80% of the protein per calorie of the real third-best pick.
  - It also records each model's time, tokens and cost per menu.
  - Against a stand-in server that answers with 85% of each published figure, it matched all 909 dishes and reported that −15% bias, as a check of the tool itself.

    ```bash
    cargo run --release -p openmacro-ai --features eval --bin menu-eval -- \
        run crates/openmacro-app/data/chains data/menu-eval --keys ~/.openmacro-eval/keys.env \
        --model openrouter:google/gemini-3.1-flash-lite
    cargo run --release -p openmacro-ai --features eval --bin menu-eval -- \
        report crates/openmacro-app/data/chains data/menu-eval
    ```

#### Accuracy results

Run on 1 December 2026 over the 19 chain menus (908 dishes, typed out with their figures hidden), through OpenRouter except Claude, which ran on Anthropic's API.

| Model | Dishes matched | Energy within 10% | Within 20% | Median error | Bias | Good picks | Cost per menu |
|---|---|---|---|---|---|---|---|
| Gemini 3.8 Flash, low effort | 817 | 34% | **59%** | 16% | +3% | **35 of 54** | $0.011 |
| Gemini 3.8 Flash | 738 (2 menus cut short) | 34% | 58% | 17% | +1% | 29 of 48 | $0.025 |
| Gemini 3.1 Flash Lite, low effort | 819 | 31% | 57% | 17% | +5% | 31 of 54 | $0.005 |
| Gemini 3.1 Flash Lite | 835 | 31% | 56% | 17% | +6% | 28 of 53 | $0.004 |
| GPT-6 Luna | 781 | 33% | 57% | 16% | +7% | 29 of 51 | $0.0014 |
| GPT-6 Luna, low effort | 813 | 31% | 55% | 18% | +10% | 30 of 51 | $0.0011 |
| Gemma 4 26B | 841 | 25% | 46% | 22% | +16% | 29 of 53 | $0.0009 |
| Claude Haiku 5.5 | 674 | 26% | 48% | 21% | +14% | 19 of 51 | not reported |

- **Accuracy is modest, as the studies below led us to expect.**
  - The best models put about half of dishes within 20% of the chain's figure, and a third within 10%.
  - The median dish is 16–17% off. Protein is about 3–4 g off.
  - That's close enough to tell a 500 kcal bowl from a 1,000 kcal one, which is what choosing needs, and not close enough to log from. So *Put on plate* estimates the dish again, and every figure says "about".
- **Picks:** with the best models, about 55–65% of the top three are good picks by the real figures.
- **Bias is upward:** estimates run 1–16% high, unlike diners, who underestimate. That's the safer direction for someone eating less.
- **Low thinking effort:**
  - Without it, Gemini 3.8 Flash spent up to 15,000 tokens thinking about one menu and ran out of room on two.
  - With it, picks were as good or slightly better for the three models tried, and energy accuracy stayed within two points.
  - Menu reading now asks for low effort unless the user chose one, on OpenRouter and Gemini 3 models.
- **Cost:** from typed text, about half a cent a menu or less for Gemini 3.1 Flash Lite and GPT-6 Luna, and about 1¢ for Gemini 3.8 Flash at low effort. Photos add their image tokens on top.
- **Dishes matched:** below 908 mostly because, as the prompt asks, models list one size or protein of a dish (THISBOWL's Regular and Large bowls become one). Claude Haiku merged the most.
- **What this doesn't show:**
  - **Reading photos:** the menus were typed, so reading errors aren't included.
  - **Descriptions:** the chain menus have names only, where most menus have descriptions too.
  - **Independent places:** models may half-remember these chains' figures, so they could do worse at independent restaurants.
- **Recommendation:** keep Gemini 3.1 Flash Lite as the default (it's AI logging's default too, and cheapest of the Geminis). Gemini 3.8 Flash at low effort picks best, for about 1¢ a menu.

### Phase 3: more menus and cuisine tips

- **Six more chains:** THISBOWL (42 items), Soul Origin (164), Roll'd (51), Betty's Burgers (45), Sushi Hub (102) and Boost Juice (203), each from the chain's own guide (see [FOOD_DATA.md](FOOD_DATA.md)). That makes 19.
  - **Mad Mex** isn't included: its calculator's preset meals leave out the filling, and several of its ingredients fail the energy check, so only its sides could be trusted.
  - **New sections:** Sandwiches, Sushi and Soups, all counted as meals.
  - **Sushi:** hand rolls and nigiri are sold one at a time, so a suggestion is several of them ("8 × Grilled Scallop Nigiri"), as pizza is by the slice.
  - **Boost Juice:** drinks and snacks only, so it gets no suggestions; its branches say "Nutrition published: see the menu".
- **Branches:** 846 more places link to a menu, 8,499 in all.
  - THISBOWL also matches its old name, Fishbowl, which most listings still use, except for places Overture files as fish and chips, seafood or Mediterranean: other businesses called Fishbowl.
  - Soul Origin branches named only by where they are ("Oran Park", "Brisbane Airport") are matched by Overture's brand and Soul Origin's website together; either alone also turns up on other businesses. That finds 21 more.
  - Roll'd matches only as a whole word, so rolled ice cream doesn't.
- **Hungry Jack's refresh:** all 50 items checked against the current guides (the newest printed 10 November 2026), and no figures had changed. The 2 June 2026 guide named below had been replaced by newer ones.
- **Cuisine tips:** a place without a menu shows *Ordering lighter*, with three tips for its kind of food from `crates/openmacro-app/data/cuisine-tips.json`. There are 15 groups covering 88 kinds, and general tips for the rest. A test checks that no tip gives a number.
- **Tested:** on the iOS 27.2 Simulator in Melbourne, Sushi Hub suggested 8 Grilled Scallop Nigiri and 4 Teriyaki Chicken Avocado Rolls, and a Japanese restaurant showed its *Ordering lighter* tips. On an Android 15 emulator in Brisbane, Boost Juice branches showed "Nutrition published: see the menu" and opened their menu without suggestions.

### Phase 2: the map

- **Where:** above the list, about a third of the screen tall, rather than a full-height map with a sheet over it; the list scrolls beneath it.
- **Library:** MapLibre GL JS 6.20.0, bundled unchanged in `crates/openmacro-app/assets/maplibre` (BSD-3-Clause; see its README for the source and checksum). `components/near_map.rs` loads it as a module, with its worker set by `setWorkerUrl`. It works in the iOS and Android web views and the web preview.
- **Tiles:** OpenFreeMap's `dark` style for the dark theme and `positron` for the light theme (*System* follows the phone), with no key. The map follows a theme change.
- **Pins:** drawn by MapLibre as layers, so labels that would overlap are hidden rather than piled up; the nearest place wins, and zooming in shows the rest.
  - **Chain branches:** an accent-coloured dot with a pill showing the chain and its best pick's energy ("Grill'd · 698").
  - **Other places:** grey dots.
  - **You:** a blue dot, when looking from your location.
- **Taps:** a tap opens the nearest pin within reach of a finger: a chain branch opens its menu, other places their details, as the list does.
- **Buttons over the map:** *Show all* fits every place in the list back into view. Looking from your location, *Centre on me* reads it again and looks from there.
- **Heading:** "For your 1548 kcal and 93 g protein left today", or, past the day's calories, that picks are the lightest.
- **Rows:** a chain branch's best pick shows its energy and macros ("Fits your day: HotBird, 402 kcal · 38P 12F 30C").
- **Filter chips:** they combine, and the map shows the same places as the list.
  - *Has nutrition:* branches of chains with menus.
  - *High protein:* the best pick gets at least 25% of its energy from protein.
  - *Open now:* hours are known and say so. Places with unknown hours are left out. The chip shows only where at least a quarter of the places nearby have known hours, as the plan says to hide it until it's useful. OpenStreetMap has hours for 6–12% of places in each capital (December 2026), so it's hidden there for now; the hours still show on each place.
  - *Bowls & salads:* salad, poke, açaí and health-food places, and chains whose menu has a bowls and salads section. Juice bars aren't included, though the plan listed them.
  - *Vegetarian:* vegetarian and vegan places, and ones OpenStreetMap tags as having vegetarian food.
- **Search:** a box above the chips finds places by name or kind, and chain branches by a dish on their menu, which then shows instead of the best pick ("Has HotBird, 698 kcal"). Case, accents and apostrophes don't matter, so "grilld" finds Grill'd and "cafe" finds cafés. A chain's name and a dish can be searched together ("grilld hotbird"). The rules are in `near_filter.rs`.
- **Opening hours:** each place with known hours says "Open until 9:30 pm", "Closed · opens 7 am tomorrow" or "Open 24 hours", in the list and on its page. They come from OpenStreetMap (see [Opening hours from OpenStreetMap](#opening-hours-from-openstreetmap)); `openmacro-core/src/hours.rs` reads OSM's common forms (day ranges, several times a day, past midnight, "24/7", "off") and shows nothing for the rest. A range past midnight longer than 20 hours ("19:00-16:00") is taken as a typo and shows nothing too.
- **Tested (filters, search and hours):** in the web preview, on the iOS 27.2 Simulator in Melbourne and on an Android 15 emulator in Brisbane, at 1 am: *Open now* left only the places open then ("Supper Inn · Open until 2:30 am", 24-hour McDonald's), dish search found Grill'd by "hotbird", and closed places showed when they open. On Android, adb's instant typing dropped letters in this search box and in the food search alike; typed a letter at a time, nothing was lost.
- **Credit:** MapLibre's compact credit ("OpenFreeMap © OpenMapTiles Data from OpenStreetMap"), shown when the map opens, then folded to its (i) button after the first move or 6 seconds.
- **Offline or no WebGL:** a line under the map says so, and the list still works.
- **Tested:** in the web preview (Melbourne sample places, dark and light), on the iOS 27.2 Simulator in Sydney, and on an Android 15 emulator in Brisbane: pins, label collisions, pinch-zoom, show all, tapping a chain pin into its menu and a dot into a place's details, and the map redrawing after going back.

### Phase 1: the list

- **Where:** the logging sheet's Eat out tab has *Chains* and *Near me* at the top, rather than a separate full-screen page; the page gets its own space when the map comes.
- **Location ask:** *Use my location* or *Or search by suburb or postcode*, with the privacy line: places are looked up on the phone, and only the map's pictures load from the internet.
- **The list:** places nearest first, out to 2, 5 or 10 km. Each shows its kind and distance. A branch of one of the chains with menus (13 then, 19 now) shows its best pick for the day ("Fits your day: HotBird, 1680 kJ"); other places say "No nutrition published". A *Has nutrition* chip shows only the chain branches.
- **A chain branch** opens that chain's menu as usual, with the branch's distance, walking time, *Directions* and *Website* above it. *Directions* opens Apple Maps on iPhone and Google Maps elsewhere.
- **Other places** show the same details and how to log a meal there. Cuisine tips came with phase 3.
- **Location:** iOS reads it with Core Location (`places.rs`), because the web view's location asks twice on iOS, the second time in the name of "index.html". Android and the web preview read it through the web view. It's never saved or sent anywhere.
  - **Android fallback:** the web view first asks for a low-accuracy position (network location), then for GPS if that gives nothing in 8 seconds. If neither comes, the page says so and offers a suburb.
  - **Tested:** on the iOS 27.2 Simulator (approximate and precise) and an Android 15 emulator with precise location. With approximate only, the emulator gave no position, because emulators have no network location; real phones with Google Play services do, but that's untested.
- **Data:** `places.db` as described below, built from Overture's 2026-11-18.0 release: 116,760 places, 7,653 of them branches of the 13 chains, in 13.5 MB (about 7.5 MB compressed in the app). Builds without it, and the web preview, search sample places around Melbourne Central (21 then, 25 now).
- **Differences from the plan below:**
  - **Chain matching:** by the place's own name only. Overture's brand field is missing from most Australian branches and sometimes names another business (a pizza restaurant showed as Pizza Hut).
  - **Filters:** only *Has nutrition* at first; the rest, search and opening hours came with phase 2.

### Not built, and why

The plan below asked for these. They were left out when the phases were built (December 2026):

| What | Decision | Why |
|---|---|---|
| Grey pins labelled when selected | Later, maybe | A tap on a grey pin opens the place, so a label first would only add a tap. If it's wanted, show grey pins' names once the map is zoomed right in. |
| A map strip on a chain branch's page | Dropped | The user arrives from the map, and *Directions* is on the page. A second map would also mean a second WebGL map running on a phone. |
| Matching branches by Wikidata brand ID | Dropped | Overture's brand field is missing from most Australian branches and sometimes names another business: it made a pizza place a Pizza Hut. Matching by the place's own name, with two targeted rules, finds the branches. |
| A tip on each dish Snap the menu reads | Later | The model would write the tips, and could quote figures, which the cuisine tips are written never to do. *Ordering lighter* already shows tips for the kind of place on the same page. |
| A dashboard tile | Resolved | The dashboard now has a **Near me** shortcut. |

</details>

## Original plan and research

<details>
<summary>Historical design proposals, data sources and alternatives considered</summary>


The following sections preserve the original proposals, source notes and decisions. See [Current experience](#current-experience) for the implemented flow.

A map and list of places to eat near the user, showing what to order at each one to fit the rest of the day. Chains whose nutrition we have open their Eat out menu. Other places get ordering tips for their kind of food, and the user can photograph the menu so AI suggests what to order.

## Goals

- Show places to eat nearby, with the ones whose nutrition we know clearly marked.
- At each place, suggest what to order for the calories and protein left today.
- Keep OpenMacro's promises: no account, works without an AI key, and **the user's location isn't sent anywhere** (map tiles still show their server the area on screen; see the [privacy summary](#privacy-summary)).

Not in scope: ratings and reviews, ordering or delivery, and places outside Australia.

## Where it lives

The logging sheet's **Eat out** tab gets a *Near me* button above the chain list. It opens a full-screen page, so the map has room. Picking a dish there puts it on the plate, like any other tab.

## Screens

### 1. Location ask (first time only)

- A heading ("Find healthier food near you") and one line on what the page does.
- A privacy panel: places are found in a file on the phone, so the location is never sent anywhere. Only the map pictures load from the internet.
- Two buttons: *Use my location* (Android's location prompt follows) and *Choose a suburb instead*.

### 2. Near you: map and list

- **Map** on the top half, with a button to centre on the user's location.
  - **Places with nutrition** (a chain we have the menu for): an accent-coloured pin labelled with the chain and its best pick's energy, such as "Grill'd · 402".
  - **Other places:** a small grey pin, labelled when selected.
  - The user's position is a blue dot.
- **Search** at the top: places by name, and chain dishes by name ("poke", "HotBird").
- **Filter chips** over the map (any combination):

  | Chip | Shows |
  |---|---|
  | Has nutrition | Places with a chain menu |
  | High protein | Places whose best pick gets at least 25% of its energy from protein |
  | Open now | Places whose hours we know and that are open now |
  | Bowls & salads | Salad, poke, açaí and health-food places, and chains whose menu has a bowls and salads section |
  | Vegetarian | Vegetarian and vegan places, and places tagged as having vegetarian options |

- **List sheet** under the map, draggable to full height, with a heading that says what's left ("For your 1,548 kcal and 93 g protein left").
  - Sorted by straight-line distance, nearest first.
  - A place with nutrition shows its name, kind, distance and opening hours, plus its best pick: the dish with its energy and P/F/C.
  - A place without nutrition shows the same first line, then "No nutrition published. Snap the menu to get picks."
- The places shown are those within 2 km, widening to 5 km and then 10 km when fewer than 10 are found.

### 3. A chain branch

- A small map strip, then the chain's name, kind, distance, a rough walking time (straight-line distance at 5 km/h) and opening hours.
- *Directions* and *Full menu* buttons.
- *Fits your day*: the same suggestions as the Eat out menu ([ALGORITHMS.md §7](ALGORITHMS.md)), each with its leave-off tip and an add button.
- The menu's source line ("Nutrition from …, checked …").

### 4. A place without nutrition

- Name, kind, distance and hours, with *Directions* and *Website* (if known).
- A panel explaining that small places don't have to publish kilojoules, with a *Snap the menu* button. Without an AI key set up, the button becomes *Set up AI to read menus*, which opens AI logging's settings.
- *Ordering lighter* tips for its kind of food (see [Cuisine tips](#cuisine-tips)).

### 5. Menu read by AI

- The menu photo, how many dishes were read, and the calories and protein left today.
- *Best for your day*: up to three dishes, each with "about" protein and energy, a tip where one applies, and *Put on plate*.
- A collapsed row for the rest ("9 heavier dishes").
- A note that these are estimates from the menu's words, not the restaurant's figures, and that restaurant meals often come out bigger than they sound.

### Without location or a map

- *Choose a suburb* searches suburb names, with each suburb's centre worked out from the places file's addresses. Nothing extra is downloaded.
- If map tiles can't load (offline, or the tile server is down), the list still works and the map area says so.

## Places data

### Source: Overture Maps Places

[Overture Maps](https://docs.overturemaps.org/guides/places/) publishes about 88 million places worldwide, updated monthly.

- **Licence:** CDLA-Permissive-2.0, with Foursquare-sourced rows under Apache-2.0 and AllThePlaces rows under CC0. There's no OpenStreetMap data in it. Credit "Overture Maps Foundation" with the other sources under **More → Food database**.
- **Fields used:**
  - `id`, `names.primary`, `geometry`;
  - `basic_category` and `taxonomy` (these replaced `categories` in September 2026);
  - `brand.wikidata` and `brand.names`;
  - `confidence` and `operating_status`;
  - `websites`, `phones`, and the suburb and postcode from `addresses`.
- **No opening hours:** Overture's place schema has no hours field (`operating_status` only says whether a place is open for business). Hours come from OpenStreetMap; see the next section.

**Which places to keep:**
- in Australia;
- in the `food_and_drink` part of the taxonomy;
- not marked closed;
- above a confidence threshold, to be chosen by checking a few suburbs we know.

Leave out bars, pubs and nightclubs unless they're also tagged as restaurants, as well as liquor stores and grocers. Tune the exact category list from the [taxonomy CSV](https://github.com/OvertureMaps/docs/blob/main/static/taxonomy/2026-09-23.0/taxonomy.csv).

### Opening hours from OpenStreetMap

- **Source:** OSM's `opening_hours` tag, from Geofabrik's Australia extract, read by `scripts/places/extract-osm.py`. Of its restaurants, cafés, fast-food places, pubs and bars, 12,779 have a name and hours or a diet tag (December 2026).
- **Matching:** an OSM place is the same as an Overture place when one's normalised name (lower case, without accents or apostrophes) is the other's or starts it word by word ("Market Lane" and "Market Lane Coffee"), and they're within 150 m (OSM often maps a building's shape, placed at its centre). Only hours the app can read are kept.
- **Coverage:** 6,398 of the 116,756 places (5.5%) have hours, and 1,382 are vegetarian or vegan, or tagged as having vegetarian food.
- **Licence:** OSM is ODbL, so the places file becomes a derived database under the ODbL, as `foods.db` already is ([FOOD_DATA.md](FOOD_DATA.md)). OSM also adds `diet:vegetarian` and `diet:vegan` tags for the Vegetarian filter.
- **Unknown hours:** a place without OSM hours shows none, and the *Open now* filter leaves it out.

### Matching branches to chain menus

- **By brand ID:** each chain file in `crates/openmacro-app/data/chains/` gets a `wikidata` field (the chain's Wikidata item, looked up by hand). An Overture place whose `brand.wikidata` matches is a branch of that chain.
- **By name:** places with no brand ID match on the normalised name ("Grill'd", "Grilld", "Grill'd Burgers").
- **Spot check:** before each data refresh, compare branch counts per chain with the chain's own store locator.

### Kinds and filters

Each place gets one of our own **kinds**, mapped from its Overture category. The kind is the label on its card (Burgers, Poke & bowls, Sushi, Thai, Café…) and picks its cuisine tips.

- **Bowls & salads:** `salad_bar`, `poke_restaurant`, `health_food_restaurant`, `acai_bowls`, `smoothie_juice_bar`, `live_and_raw_food_restaurant`.
- **Vegetarian:** `vegetarian_restaurant`, `vegan_restaurant`, or an OSM `diet:vegetarian`/`diet:vegan` of `yes` or `only`.

The app never calls a place "healthy" or "unhealthy". It shows what fits the day.

### Building `places.db`

The build follows the same steps as `foods.db`:

1. **Extract** Australia's food places with DuckDB, straight from Overture's GeoParquet on S3. A script, `scripts/places/extract.sql`, writes `data/raw/places/overture-au.csv`.

   ```sql
   LOAD spatial; LOAD httpfs; SET s3_region='us-west-2';
   COPY (SELECT id, names.primary AS name, basic_category, taxonomy, brand, confidence,
                operating_status, websites, phones, addresses, ST_X(geometry) AS lon, ST_Y(geometry) AS lat
         FROM read_parquet('s3://overturemaps-us-west-2/release/<release>/theme=places/*/*')
         WHERE bbox.xmin BETWEEN 112.9 AND 153.7 AND bbox.ymin BETWEEN -43.7 AND -10.6
           AND addresses[1].country = 'AU' AND taxonomy.hierarchy[1] = 'food_and_drink')
   TO 'data/raw/places/overture-au.csv';
   ```

   (Untested. Check the column names against the release's schema.)
2. **Hours:** read `australia-latest.osm.pbf` from Geofabrik for food places with `opening_hours` or `diet:*` tags.
3. **Build:** `build-places-db`, a binary in `openmacro-foods` behind the `import` feature like `build-food-db`, joins the two and writes `places.db`:
   - `place`: `id`, `name`, `lat`, `lon`, `kind`, `chain` (a chain file's id, or null), `suburb`, `postcode`, `website`, `phone`, `hours` (OSM syntax, or null), `vegetarian`.
   - Indexes on `lat` and `lon`. A query takes the bounding box around the user, then the app works out exact distances.
   - `suburb`: name, postcode and centre, for *Choose a suburb*.
   - `meta`: the Overture release, OSM extract date and attribution.
4. **Ship:** bundle it if it's under about 10 MB. Otherwise download it on first use from the latest GitHub Release, the way the updater downloads APKs. Either way it's the whole of Australia, so getting it says nothing about where the user is. Refresh it with app releases.

## Map

- **Library:** [MapLibre GL JS](https://maplibre.org/), bundled as an app asset rather than loaded from a CDN.
  - Driven through `document::eval`, as the camera is.
  - Or try the [`dioxus-maplibre`](https://docs.rs/crate/dioxus-maplibre/0.0.9) crate (0.0.9 in November 2026), if it's mature enough.
- **Tiles:** [OpenFreeMap](https://openfreemap.org/) vector tiles.
  - Free, with no key or registration and no limits on views. Commercial use is allowed.
  - There's no service guarantee, so the list must work without the map.
- **Credit:** show "OpenFreeMap © OpenMapTiles Data from OpenStreetMap" on the map, as OpenFreeMap's quick start does.
- **Styling:** a dark and a light style matching the app theme, with labels muted so the pins stand out.
- **Directions:** hand off to the user's maps app with `https://www.google.com/maps/dir/?api=1&destination=<lat>,<lon>`. Android offers Google Maps or whichever app handles it. OpenMacro sends nothing itself.

## Location

- Read once when the page opens, and again from the centre button, with `navigator.geolocation.getCurrentPosition` through `document::eval`.
  - No background location.
  - The position is kept in memory only: it isn't saved, synced or put in backups.
- **Why no Kotlin shim:** [Wry 0.55.1](../vendor/README.md#android) already handles the WebView's location prompt.
  - Its `onGeolocationPermissionsShowPrompt` asks Android for location, then allows the page.
  - Android only lets secure pages ask for location. Dioxus serves the app from an `https` scheme on Android, so that's satisfied.
- **Manifest:** add both `ACCESS_COARSE_LOCATION` and `ACCESS_FINE_LOCATION`.
  - Wry asks for both. Android 12 and later can grant approximate location alone.
  - With coarse only, location would be refused on Android 8–11 (our minimum is Android 8).
  - On Android 12+ the user can still choose *Approximate*, which is plenty for this page.
- **To check on a device:** this is from wry's source and hasn't been tried in the app yet.

## Menus

### Chains with published nutrition

The 19 chains in the Eat out tab have their menus. Their branches are the "has nutrition" places.

**Who has to publish what.** Kilojoules on menus are law in five states and territories for large chains:

| Where | Who must show kJ |
|---|---|
| NSW, VIC, QLD, SA | 20+ outlets in the state, or 50+ nationally |
| ACT | 7+ in the ACT, or 50+ nationally |
| WA, TAS, NT | No scheme (national chains label everywhere anyway) |

- Food ministers agreed a national guideline in 2022, but no national law exists yet (November 2026).
- The law only covers energy. Protein, fat and carbs are voluntary, so only some chains publish them.

**Chains added in phase 3.** These publish full macros (energy, protein, fat, carbs). All but Mad Mex were added; see [What's built](#phase-3-more-menus-and-cuisine-tips).

| Chain | Source (checked November 2026) |
|---|---|
| THISBOWL (formerly Fishbowl) | [Nutrition and allergen guide](https://thisbowl.com/en-au/pages/nutritional-and-allergen-guides) (web table) |
| Soul Origin | [Nutrition PDF, Nov 2026](https://cdn.shopify.com/s/files/1/0656/0507/5176/files/SO_AUS_kJs_allergens_A4_nov2026.pdf) |
| Roll'd | [Nutrition PDF, Sep 2026](https://cdn.shopify.com/s/files/1/0979/1117/7508/files/Nitty_Gritty_-_September_2026_-_Sheet1.pdf) |
| Betty's Burgers | [Nutrition PDF, Nov 2026](https://d39lx4ijfcfzcm.cloudfront.net/web-assets/6a2a2a76c6ba10b19526ac4d96959f6e/bb-nutritional-information-nov26-1.pdf) |
| Sushi Hub | [Product pages](https://www.sushihub.com.au/our-products/) |
| Mad Mex | [Nutrition calculator](https://www.madmex.com.au/nutritioncalculator/) (build each item from its parts) |
| Boost Juice | [Nutrition PDF](https://bucket-boostjuice-production-stack.s3.ap-southeast-2.amazonaws.com/BNIPS26-4_Boost+Allergens+%26+Nutritional+Information_Menu+%26+NIPS_Digital_Portrait.pdf) (drinks, so for search rather than meal suggestions) |

Also refresh Hungry Jack's from its [2 June 2026 guide](https://www.hungryjacks.com.au/Upload/HJ/Media/Media/Whats-New-NutritionalGuideReport_Nutritional-Values-Report-2-June-2026.pdf). (Done against its newer guides instead; nothing had changed.)

Chains that publish energy only (Sushi Sushi, Chatime, Noodle Box) wait, because menu items need protein, fat and carbs. Each new chain follows [FOOD_DATA.md](FOOD_DATA.md): fixed item ids, its source and date, and the same plausibility checks.

### Cuisine tips

Places without nutrition show three or so tips for ordering lighter, by kind. Examples: poke, sushi, Thai, Indian, Chinese, Vietnamese, Mexican, burgers, pizza, kebabs and Mediterranean, café brunch, and pub meals.

- We write them ourselves, as general advice. Example: "Ask for half rice, half greens", "Have creamy sauces on the side".
- They're kept in one JSON file in `crates/openmacro-app/data/`.
- They never claim a number.

### Snap the menu (AI)

The user photographs the menu (up to 3 photos, or a screenshot of the place's online menu). AI then suggests what to order. It uses the provider and key from AI logging, and asks nothing new.

1. **Read:** the model gets the photos and returns each dish as `{name, description, kcal, protein_g, fat_g, carbs_g}`, as restaurant-sized estimates. It isn't told the user's targets, so the estimates don't bend towards them.
2. **Rank:** done in Rust, not by the model. The same rules as chain suggestions ([ALGORITHMS.md §7](ALGORITHMS.md)): meal-sized, within the meal's budget, most protein per calorie first. Every figure shows as "about", rounded to 10 kcal and 1 g.
3. **Put on plate:** this runs AI logging's *Describe* with the dish's name, its menu description and the place's kind. The result is the same editable plate as any AI meal, with foods matched to the database. The menu estimate is only for choosing.

**Accuracy is the open risk:**
- No published study checks AI estimates from restaurant menu text against measured figures.
- From text, GPT-4 got energy within ±10% for only 35–48% of 222 foods (a JAMA Network Open study, [reported by Healio](https://cm.healio.com/news/primary-care/20240103/ai-shows-potential-in-providing-nutritional-information-researchers-find)).
- Diners underestimate restaurant meals by 175 kcal on average, more as meals get bigger ([Block et al., BMJ, 2013](https://pubmed.ncbi.nlm.nih.gov/23704170/)).
- Meals at independent US restaurants averaged 1,327 kcal ([Urban et al., 2013](https://pubmed.ncbi.nlm.nih.gov/23700076/)).

**Before shipping, measure it** like [AI_PHOTO_EVAL.md](AI_PHOTO_EVAL.md). `menu-eval` does this; see the [accuracy results](#accuracy-results).
- **Test set:** menu pages of chains whose figures we have, with the numbers hidden.
- **Measure:** compare the model's estimates with the published figures, for each model we recommend.
- **Check the picks:** confirm the top three are still good choices.

The original design sent menu photos to the selected personal provider. See [current privacy details by edition](../SECURITY.md#where-data-goes) for the submitted store service and map requests.

## Privacy summary

| What | Where it goes |
|---|---|
| Location | Nowhere. Read on the phone, used on the phone, not saved. |
| Places file | Downloaded whole for Australia (or bundled), so it says nothing about the user. |
| Map tiles | From OpenFreeMap for the area on screen. Like any online map, their server sees which area is being viewed. The list works without the map. |
| Menu photos | Only to the user's own AI provider, only when they tap *Read the menu*. |

## Considered and not used

| Option | Why not |
|---|---|
| Google Places API (New) | **No menus:** no menu or dish field, only yes/no attributes such as `servesVegetarianFood`. **Google maps only:** its terms forbid showing Places content on a non-Google map ([§3.2.3(e)](https://cloud.google.com/maps-platform/terms)). **No caching:** only `place_id` may be kept, and coordinates for 30 days at most. **Cost:** ratings and hours are Enterprise fields, $35 per 1,000 searches after 1,000 free a month ([pricing](https://developers.google.com/maps/billing-and-pricing/pricing)). **Keys:** Google advises against shipping a web-service key in an app ([key security](https://developers.google.com/maps/api-security-best-practices)), and every search would send the user's location to Google. |
| Google Business Profile menus | Only the business's owner or manager can read them. |
| Uber Eats, DoorDash | Menu APIs are for partner restaurants only, and their Australian terms forbid scraping. |
| Menulog, Deliveroo | Menulog closed in November 2025; Deliveroo left Australia in 2022. |
| FatSecret Platform | Australian data needs a paid plan, and content must be re-fetched within 24 hours. |
| Nutritionix | US and UK brands only; plans from US$499 a month. |
| CalorieKing | Has an Australian licence that includes restaurant chains, but its prices and terms aren't public. Worth asking later. |
| Foursquare OS Places | New releases need sign-up since October 2025, and there's no brand field for matching chains. |
| OSM Overpass API (live) | The public servers aren't for app traffic. We use a downloaded OSM extract instead. |

## Phases

1. **Near me list:**
   - the places file and its build;
   - location, and *Choose a suburb*;
   - the list by distance, with chain branches opening their menus;
   - *Directions*.
2. **Map:** MapLibre with OpenFreeMap, pins, filter chips and search.
3. **More menus and tips:** the chains above, the Hungry Jack's refresh, and cuisine tips.
4. **Snap the menu:** after the accuracy check above.

## Open questions

- **File size:** answered. `places.db` is 14 MB (about 8 MB compressed), and it's bundled. That's over the 10 MB guide above, so downloading it on first use is still an option if the app gets too big.
- **Data quality:** partly answered. The build keeps places with confidence of 0.5 or more and merges same-named places within 75 m (150 m for chain branches). How many closed or missing places remain hasn't been measured, for example against chains' own store locators.
- **Hours coverage:** answered. OSM gives hours for about 5.5% of places (6–12% in the capitals), so *Open now* stays hidden until a quarter of the places nearby have hours.
- **Map wrapper:** answered. Our own JavaScript bridge over `document::eval` (`components/near_map.rs`).
- **Location on devices:** still open. It's tested on the iOS Simulator and an Android 15 emulator, not on real phones, nor on Android 8–11.
- The dashboard shortcut and the Eat out tab both open **Near me**.

</details>
