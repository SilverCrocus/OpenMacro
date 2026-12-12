# OpenMacro architecture

OpenMacro uses Rust and Dioxus for Android, iPhone and the web preview. Native builds keep a private SQLite diary and read separate food and restaurant catalogues. The browser demo stores example data in memory and resets on refresh.

## Workspace

| Crate | Responsibilities |
| --- | --- |
| [openmacro-core](../crates/openmacro-core/src) | Pure calculations for foods, nutrients, portions, recipes, trend weight, expenditure, goals, programs, check-ins and meal suggestions |
| [openmacro-store](../crates/openmacro-store/src/lib.rs) | User database, migrations and portable snapshots |
| [openmacro-foods](../crates/openmacro-foods/src) | Food and place importers, SQLite search, barcodes and menu links |
| [openmacro-ai](../crates/openmacro-ai/src) | Provider request and response formats, evaluation and matching tools |
| [openmacro-app](../crates/openmacro-app/src) | Navigation, UI, diary state, persistence, network decisions and device bridges |

The app uses all four libraries on mobile. The web build omits the two native SQLite crates. Coaching calculations live in [core](../crates/openmacro-core/src/checkin.rs). [App state](../crates/openmacro-app/src/state.rs) binds them to the active profile, day and diary.

## Following a meal through the app

1. [Routes](../crates/openmacro-app/src/routes.rs) share a shell. **+** opens a logging sheet. Its selected date comes from the log or today. A non-empty plate keeps its original date and hour when reopened.
2. [Food search](../crates/openmacro-app/src/food_search.rs) combines favourites, custom foods, recipes, local database matches and chain menus. SQLite FTS5 matches word prefixes. [Portion recall](../crates/openmacro-app/src/portions.rs) and [meal history](../crates/openmacro-app/src/repeat_meals.rs) read prior entries relative to the selected logging time.
3. [Near me](../crates/openmacro-app/src/nearby_meals.rs) narrows the local results and ranks one serving per branch. Its list, map and comparison share the selected serving. The [balance calculation](ALGORITHMS.md#nearby-meals) includes the plate before rounding for display.
4. The user can log a single serving or build a plate. An entry saves the amount and nutrients consumed. Editing the source food later leaves the logged nutrients intact. Undo checks the entries from the original action before removing the group.
5. The [dashboard](../crates/openmacro-app/src/components/dashboard.rs) reads updated totals. The [weekly review](../crates/openmacro-app/src/components/insight/weekly.rs) compares completed weekdays. Expenditure and trend calculations follow [their own day rules](ALGORITHMS.md).

## Storage and recovery

[Persistence](../crates/openmacro-app/src/persist.rs) opens the diary as `openmacro.db`. The schema version is SQLite’s `user_version`. Ordered migrations create `log_entry`, `weigh_in`, `day_status`, `setting`, `custom_food`, `favorite`, `check_in` and `measurement`. A recipe is stored on its custom food. Settings include the profile, program, display choices and coaching preferences.

The [backup format](../crates/openmacro-app/src/backup.rs) wraps a snapshot with a format identifier, schema version, app version and timestamp. A restore requires review and confirmation. AI credentials, queued photos and device connections stay outside portable backups. The receiving device keeps its connections and clears pending AI retries. [Exports](../crates/openmacro-app/src/export.rs) provide three CSVs for analysis. The JSON file is the restore format.

The [two catalogues](FOOD_DATA.md) are replaceable build inputs. Android extracts versioned copies to private storage. iPhone opens the read-only databases in the bundle. Builds without the catalogues fall back to samples.

## Device and network boundaries

| Feature | Implementation |
| --- | --- |
| Barcode | Local `rxing` decoding and manual entry. After a miss, **Check online** submits the code to Open Food Facts. |
| Nearby | Optional device location or manual suburb and postcode. Places are searched locally. OpenFreeMap provides map tiles for the visible area. Directions open an external maps app. |
| AI | [Destination-specific consent](../crates/openmacro-app/src/ai/connection.rs), a user-selected provider and optional second opinions. The app uses the [model’s nutrient estimates](../crates/openmacro-app/src/ai.rs). The experimental database matcher is evaluated separately. Android uses a Kotlin HTTP bridge. iOS and web use fetch. |
| Android | [MainActivity](../crates/openmacro-app/android/MainActivity.kt) and [JNI](../crates/openmacro-app/src/android.rs) handle startup, Health Connect, file operations and feedback. The [mobile dependency patch](../vendor/README.md) covers older devices. |
| iPhone | UIKit scene, Core Location, native feedback and [local file handling](../crates/openmacro-app/src/ios_storage.rs). No HealthKit integration. |
| Updates | The [GitHub updater](../crates/openmacro-app/src/updater.rs) looks up the latest stable release and selects the APK by architecture. The Play build excludes it. |

For permission and retention details see [Security](../SECURITY.md). For the test commands, release channels and platform requirements see [Development](DEVELOPMENT.md).
