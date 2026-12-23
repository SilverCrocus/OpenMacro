# OpenMacro architecture

OpenMacro uses Rust and Dioxus. Native apps write to a private SQLite diary and read separate food and venue catalogues. The web preview keeps a disposable diary in memory. The [tracker](FEATURES.md) works offline, without an account.

## Which system handles what?

| Responsibility | Independent APK and this checkout | Australian store builds |
| --- | --- | --- |
| Search, logging, goals and trends | On the device | On the device |
| AI connection | Personal provider selected in **More → AI logging** | Optional verified email and permission to send estimates through OpenMacro’s service |
| Subscription | No OpenMacro purchase | Apple or Google handles billing. OpenMacro checks purchase status for Plus. |
| Updates | GitHub Releases for the signed APK | Google Play or the App Store |
| Recovery | JSON backup | JSON for the diary. Store verification for Plus. |

The [store submissions](RELEASE.md#australian-store-submissions) are documented here for context. This checkout contains the independent app, including a local Play packaging option. It does not contain the deployed service or the store billing integrations.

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

The [backup format](../crates/openmacro-app/src/backup.rs) wraps a snapshot with the `openmacro-backup` identifier, a file format version, app version and UTC creation timestamp. The filename uses the device’s local date. The backup format version is independent of the SQLite schema version. A restore requires review and confirmation. AI credentials, queued photos and device connections stay outside portable backups. The receiving device keeps its connections and clears pending AI retries. [Exports](../crates/openmacro-app/src/export.rs) provide three CSVs for analysis. Only [the JSON file](BACKUP.md) restores the diary. Restoring replaces existing data on the destination.

The [two catalogues](FOOD_DATA.md) are replaceable build inputs. Android extracts versioned copies to private storage. iPhone opens the read-only databases in the bundle. Builds without the catalogues fall back to samples.

## Device and network boundaries

The following source links describe the code on this branch. See [the hosted flow](#hosted-ai-and-plus) for the different path used by the submitted builds.

| Feature | Implementation |
| --- | --- |
| Barcode | Local `rxing` decoding and manual entry. After a miss, **Check online** submits the code to Open Food Facts. |
| Nearby | Optional device location or manual suburb and postcode. Places are searched locally. OpenFreeMap provides map tiles for the visible area. Directions open an external maps app. |
| AI | [Destination-specific consent](../crates/openmacro-app/src/ai/connection.rs), a user-selected provider and optional second opinions. The app uses the [model’s nutrient estimates](../crates/openmacro-app/src/ai.rs). The experimental database matcher is evaluated separately. Android uses a Kotlin HTTP bridge. iOS and web use fetch. |
| Android | [MainActivity](../crates/openmacro-app/android/MainActivity.kt) and [JNI](../crates/openmacro-app/src/android.rs) handle startup, Health Connect, file operations and feedback. The [mobile dependency patch](../vendor/README.md) covers older devices. |
| iPhone | UIKit scene, Core Location, native feedback and [local file handling](../crates/openmacro-app/src/ios_storage.rs). No HealthKit integration. |
| Updates | The [GitHub updater](../crates/openmacro-app/src/updater.rs) looks up the latest stable release and selects the APK by architecture. The `play-store` feature excludes it. |

## Hosted AI and Plus

The studio website uses Cloudflare. The optional AI service uses Supabase in Sydney. They serve different purposes.

1. **Sign-in.** Supabase manages the optional account and session. Purelymail delivers the sign-in code. No diary is uploaded during sign-in.
2. **Access and limits.** The service verifies the session, [daily allowance](SUPPORTER.md#the-offer), subscription and shared budget. This keeps the provider credential on the server and applies the allowance across devices.
3. **Estimate.** After permission, the app submits the selected photo, pages or text. The service removes image metadata, passes the request to OpenAI and returns an editable estimate. A correction may include earlier input. The user decides what to log locally.
4. **Records.** The service keeps the account, purchase and request information needed for verification, limits and reporting. It does not keep the meal photos, text or estimate contents. [Provider processing and retention](../SECURITY.md#ai-in-the-australian-store-builds) are separate.
5. **Recovery.** Restore purchases checks the signed-in account against the purchase from the original store. Access to Plus cannot restore a lost diary. The local tracker continues to work if the service pauses.

See [Development](DEVELOPMENT.md) for local builds and [the privacy policy](https://slothkiwistudio.com/openmacro/privacy/) for the published data flows.
