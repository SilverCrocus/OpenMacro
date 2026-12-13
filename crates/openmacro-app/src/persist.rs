//! Saving the user's data on the device.
//!
//! Native builds (Android, iOS, desktop) write to a SQLite database in the app's
//! private data folder through `openmacro-store`. The web preview has no
//! SQLite, so it keeps everything in memory and every method is a no-op.

use chrono::NaiveDate;
use openmacro_core::body::Measurement;
use openmacro_core::checkin::CheckIn;
use openmacro_core::expenditure::DayStatus;
use openmacro_core::food::Food;
use openmacro_core::log::{Goal, LogEntry, Profile};
use openmacro_core::recipe::Recipe;
use openmacro_core::targets::{CoachedProgram, MacroTargets};
use openmacro_core::trend::WeighIn;

use crate::state::Data;

#[cfg(not(target_arch = "wasm32"))]
pub use native::Persistence;
#[cfg(all(
    not(any(target_arch = "wasm32", target_os = "ios")),
    feature = "bundled-foods"
))]
pub use native::data_dir;
#[cfg(all(
    not(any(target_arch = "wasm32", target_os = "ios")),
    any(feature = "bundled-foods", feature = "bundled-places")
))]
pub use native::no_backup_dir;
#[cfg(target_arch = "wasm32")]
pub use web::Persistence;

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::PathBuf;

    use dioxus::logger::tracing::warn;
    use openmacro_store::Store;

    use super::*;

    const PROFILE: &str = "profile";
    const GOAL: &str = "goal";
    const PROGRAM: &str = "program";
    const REGION: &str = "food_region";
    const CHECK_IN_DAY: &str = "check_in_day";
    const MANUAL_TARGETS: &str = "manual_targets";
    const PREFS: &str = "display";
    const COACH_SETTINGS: &str = "coach_settings";
    const HEALTH: &str = "health_connect";
    const AI: &str = "ai_logging";
    /// The AI service's API key, kept out of the database (and so out of
    /// backup files) in a folder Android's automatic backup skips.
    const AI_KEY_FILE: &str = "ai-api-key"; // Earlier releases
    const AI_ACCESS_FILE: &str = "ai-access.json";
    /// Second opinions still to apply to logged meals, with their photos,
    /// kept beside the key so they stay out of backups too.
    const SECOND_OPINIONS_FILE: &str = "ai-second-opinions.json";

    pub struct Persistence {
        store: Option<Store>,
        path: Option<PathBuf>,
    }

    /// Logs a failed write; the in-memory state stays correct either way.
    fn report<T>(what: &str, result: openmacro_store::Result<T>) -> Option<T> {
        result.map_err(|e| warn!("could not {what}: {e}")).ok()
    }

    impl Persistence {
        pub fn open() -> Self {
            let Some(dir) = data_dir() else {
                warn!("no data directory; changes will not be saved");
                return Self {
                    store: None,
                    path: None,
                };
            };
            let path = dir.join("openmacro.db");
            let store = std::fs::create_dir_all(&dir)
                .map_err(|e| warn!("could not create {}: {e}", dir.display()))
                .ok()
                .and_then(|_| {
                    #[cfg(target_os = "ios")]
                    crate::ios_storage::prepare(&dir);
                    report("open the database", Store::open(&path))
                });
            Self {
                store,
                path: Some(path),
            }
        }

        /// Where data is saved, for display.
        pub fn location(&self) -> Option<String> {
            self.store
                .as_ref()
                .and(self.path.as_ref())
                .map(|p| p.display().to_string())
        }

        /// The saved data, or `None` on first launch or if nothing could be read.
        pub fn load(&self) -> Option<Data> {
            let store = self.store.as_ref()?;
            if report("check the database", store.is_empty())? {
                return None;
            }
            let load = || -> openmacro_store::Result<Data> {
                let defaults = Data::empty(crate::state::default_profile());
                Ok(Data {
                    log: store.log_entries()?,
                    weigh_ins: store.weigh_ins()?,
                    day_status: store.day_statuses()?,
                    profile: store
                        .setting::<Profile>(PROFILE)?
                        .unwrap_or(defaults.profile),
                    goal: store.setting::<Goal>(GOAL)?.unwrap_or(defaults.goal),
                    program: store
                        .setting::<CoachedProgram>(PROGRAM)?
                        .unwrap_or(defaults.program),
                    check_ins: store.check_ins()?,
                    manual_targets: store.setting(MANUAL_TARGETS)?.flatten(),
                    coach_settings: store.setting(COACH_SETTINGS)?.unwrap_or_default(),
                })
            };
            report("load saved data", load())
        }

        /// Saves a new food log entry and returns its id.
        pub fn insert_entry(&self, entry: &LogEntry) -> Option<i64> {
            report(
                "save a food entry",
                self.store.as_ref()?.insert_log_entry(entry),
            )
        }

        pub fn update_entry(&self, entry: &LogEntry) -> bool {
            self.store.as_ref().is_none_or(|store| {
                report("save a food entry", store.update_log_entry(entry)).is_some()
            })
        }

        pub fn set_entries_deleted(&mut self, ids: &[i64], deleted: bool) -> bool {
            self.store.as_mut().is_none_or(|store| {
                report(
                    "change food entries",
                    store.set_log_entries_deleted(ids, deleted),
                )
                .unwrap_or(false)
            })
        }

        pub fn delete_entry(&self, id: i64) {
            if let Some(store) = &self.store {
                report("delete a food entry", store.delete_log_entry(id));
            }
        }

        pub fn insert_weigh_in(&self, weigh_in: &WeighIn) {
            if let Some(store) = &self.store {
                report("save a weigh-in", store.insert_weigh_in(weigh_in));
            }
        }

        pub fn insert_measurement(&self, m: &Measurement) {
            if let Some(store) = &self.store {
                report("save a measurement", store.insert_measurement(m));
            }
        }

        pub fn delete_measurement(&self, m: &Measurement) {
            if let Some(store) = &self.store {
                report("delete a measurement", store.delete_measurement(m));
            }
        }

        pub fn measurements(&self) -> Vec<Measurement> {
            self.store
                .as_ref()
                .and_then(|s| report("load measurements", s.measurements()))
                .unwrap_or_default()
        }

        /// Whether this weigh-in was ever saved, even if since deleted.
        pub fn weigh_in_seen(&self, weigh_in: &WeighIn) -> bool {
            self.store
                .as_ref()
                .and_then(|s| report("check a weigh-in", s.weigh_in_seen(weigh_in)))
                .unwrap_or(false)
        }

        /// Whether this measurement was ever saved, even if since deleted.
        pub fn measurement_seen(&self, m: &Measurement) -> bool {
            self.store
                .as_ref()
                .and_then(|s| report("check a measurement", s.measurement_seen(m)))
                .unwrap_or(false)
        }

        pub fn save_health(&self, settings: &crate::health::HealthSettings) {
            if let Some(store) = &self.store {
                report(
                    "save the Health Connect settings",
                    store.set_setting(HEALTH, settings),
                );
            }
        }

        pub fn save_ai_settings(&self, settings: &crate::ai::AiSettings) {
            if let Some(store) = &self.store {
                report("save the AI settings", store.set_setting(AI, settings));
            }
        }

        pub fn load_ai_settings(&self) -> Option<crate::ai::AiSettings> {
            report("load the AI settings", self.store.as_ref()?.setting(AI))?
        }

        // Store the service binding and key together. An old unscoped key
        // is available for review only, never for an automatic request.
        pub fn save_ai_access(&self, access: &crate::ai::Access) -> Result<(), String> {
            let error = "Could not save AI permissions on this device.";
            let dir = secrets_dir().ok_or(error)?;
            write_access(&dir, access).map_err(|_| error.into())
        }

        pub fn load_ai_access(&self) -> crate::ai::Access {
            secrets_dir()
                .as_deref()
                .map(|dir| read_access(dir, self.load_ai_settings().as_ref()))
                .unwrap_or_default()
        }

        /// Saves the second opinions still to apply, removing the file
        /// (and the photos in it) once there are none.
        pub fn save_second_opinions(&self, jobs: &[crate::second_opinion::Job]) {
            let Some(path) = secrets_dir().map(|d| d.join(SECOND_OPINIONS_FILE)) else {
                return;
            };
            let result = if jobs.is_empty() {
                if path.exists() {
                    std::fs::remove_file(&path)
                } else {
                    Ok(())
                }
            } else {
                serde_json::to_string(jobs)
                    .map_err(std::io::Error::other)
                    .and_then(|text| {
                        path.parent().map_or(Ok(()), std::fs::create_dir_all)?;
                        std::fs::write(&path, text)
                    })
            };
            if let Err(e) = result {
                warn!("could not save second opinions: {e}");
            }
        }

        pub fn load_second_opinions(&self) -> Vec<crate::second_opinion::Job> {
            secrets_dir()
                .map(|d| d.join(SECOND_OPINIONS_FILE))
                .and_then(|path| std::fs::read_to_string(path).ok())
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_default()
        }

        pub fn load_health(&self) -> Option<crate::health::HealthSettings> {
            report(
                "load the Health Connect settings",
                self.store.as_ref()?.setting(HEALTH),
            )?
        }

        pub fn delete_weigh_in(&self, weigh_in: &WeighIn) {
            if let Some(store) = &self.store {
                report("delete a weigh-in", store.delete_weigh_in(weigh_in));
            }
        }

        pub fn set_day_status(&self, date: NaiveDate, status: DayStatus) {
            if let Some(store) = &self.store {
                report("save the day status", store.set_day_status(date, status));
            }
        }

        pub fn save_settings(&self, profile: &Profile, goal: &Goal, program: &CoachedProgram) {
            if let Some(store) = &self.store {
                report("save the profile", store.set_setting(PROFILE, profile));
                report("save the goal", store.set_setting(GOAL, goal));
                report("save the program", store.set_setting(PROGRAM, program));
            }
        }

        /// Saves a custom food; returns its id (`custom:<n>`).
        pub fn insert_custom_food(&self, food: &Food) -> Option<String> {
            let id = report(
                "save a custom food",
                self.store.as_ref()?.insert_custom_food(food),
            )?;
            Some(format!("custom:{id}"))
        }

        /// Saves a recipe; returns its food id (`custom:<n>`).
        pub fn insert_recipe(&self, recipe: &Recipe) -> Option<String> {
            let id = report("save a recipe", self.store.as_ref()?.insert_recipe(recipe))?;
            Some(format!("custom:{id}"))
        }

        pub fn update_custom_food(&self, food: &Food) {
            if let (Some(store), Some(n)) = (&self.store, custom_id(&food.id)) {
                report("save a custom food", store.update_custom_food(n, food));
            }
        }

        pub fn update_recipe(&self, id: &str, recipe: &Recipe) {
            if let (Some(store), Some(n)) = (&self.store, custom_id(id)) {
                report("save a recipe", store.update_recipe(n, recipe));
            }
        }

        /// Every recipe, keyed by its food id (`custom:<n>`).
        pub fn recipes(&self) -> Vec<(String, Recipe)> {
            self.store
                .as_ref()
                .and_then(|s| report("load recipes", s.recipes()))
                .unwrap_or_default()
                .into_iter()
                .map(|(n, recipe)| (format!("custom:{n}"), recipe))
                .collect()
        }

        pub fn delete_custom_food(&self, id: &str) {
            let (Some(store), Some(n)) = (
                &self.store,
                id.strip_prefix("custom:").and_then(|n| n.parse().ok()),
            ) else {
                return;
            };
            report("delete a custom food", store.delete_custom_food(n));
        }

        pub fn custom_foods(&self) -> Vec<Food> {
            self.store
                .as_ref()
                .and_then(|s| report("load custom foods", s.custom_foods()))
                .unwrap_or_default()
        }

        pub fn insert_check_in(&self, check_in: &CheckIn) {
            if let Some(store) = &self.store {
                report("save a check-in", store.insert_check_in(check_in));
            }
        }

        pub fn save_prefs(&self, prefs: &crate::prefs::Prefs) {
            if let Some(store) = &self.store {
                report("save display settings", store.set_setting(PREFS, prefs));
            }
        }

        pub fn load_prefs(&self) -> Option<crate::prefs::Prefs> {
            report("load display settings", self.store.as_ref()?.setting(PREFS))?
        }

        pub fn save_coach_settings(&self, settings: &crate::state::CoachSettings) {
            if let Some(store) = &self.store {
                report(
                    "save the estimate settings",
                    store.set_setting(COACH_SETTINGS, settings),
                );
            }
        }

        pub fn save_manual_targets(&self, targets: Option<MacroTargets>) {
            if let Some(store) = &self.store {
                report(
                    "save the manual targets",
                    store.set_setting(MANUAL_TARGETS, &targets),
                );
            }
        }

        pub fn save_check_in_day(&self, day: &str) {
            if let Some(store) = &self.store {
                report(
                    "save the check-in day",
                    store.set_setting(CHECK_IN_DAY, &day),
                );
            }
        }

        pub fn load_check_in_day(&self) -> Option<String> {
            report(
                "load the check-in day",
                self.store.as_ref()?.setting::<String>(CHECK_IN_DAY),
            )?
        }

        pub fn set_favorite(&self, food: &Food, favorite: bool) {
            if let Some(store) = &self.store {
                report("save a favorite", store.set_favorite(food, favorite));
            }
        }

        pub fn favorites(&self) -> Vec<Food> {
            self.store
                .as_ref()
                .and_then(|s| report("load favorites", s.favorites()))
                .unwrap_or_default()
        }

        pub fn save_region(&self, code: &str) {
            if let Some(store) = &self.store {
                report("save the food region", store.set_setting(REGION, &code));
            }
        }

        pub fn load_region(&self) -> Option<String> {
            report(
                "load the food region",
                self.store.as_ref()?.setting::<String>(REGION),
            )?
        }

        /// Portable data only. Connections stay on this installation.
        pub fn snapshot(&self) -> Option<openmacro_store::Snapshot> {
            let mut data = report("read data for a backup", self.store.as_ref()?.snapshot())?;
            // Connections and their permission belong to this installation.
            for key in [AI, HEALTH] {
                data.settings.remove(key);
            }
            Some(data)
        }

        /// Replaces everything with a backup's contents.
        pub fn restore(&mut self, snapshot: &openmacro_store::Snapshot) -> Result<(), String> {
            let store = self
                .store
                .as_mut()
                .ok_or("There's no database on this device to restore into.")?;
            let mut data = snapshot.clone();
            for key in [AI, HEALTH] {
                data.settings.remove(key);
                if let Some(value) = store
                    .setting::<serde_json::Value>(key)
                    .map_err(|_| "Could not read device settings.")?
                {
                    data.settings.insert(key.into(), value);
                }
            }
            store
                .restore(&data)
                .map_err(|e| format!("Couldn't restore the backup: {e}"))
        }

        /// Replaces all history; returns the log with the ids it was saved under.
        pub fn replace_history(&mut self, data: &Data) -> Option<Vec<LogEntry>> {
            report(
                "replace saved history",
                self.store
                    .as_mut()?
                    .replace_history(&data.log, &data.weigh_ins, &data.day_status),
            )
        }
    }

    fn write_access(dir: &std::path::Path, access: &crate::ai::Access) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let temporary = dir.join("ai-access.tmp");
        let bytes = serde_json::to_vec(access)?;
        std::fs::write(&temporary, bytes)?;
        let result = std::fs::rename(&temporary, dir.join(AI_ACCESS_FILE));
        if result.is_err() {
            let _ = std::fs::remove_file(temporary);
        }
        result?;
        match std::fs::remove_file(dir.join(AI_KEY_FILE)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    fn read_access(
        dir: &std::path::Path,
        saved: Option<&crate::ai::AiSettings>,
    ) -> crate::ai::Access {
        match std::fs::read(dir.join(AI_ACCESS_FILE)) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                std::fs::read_to_string(dir.join(AI_KEY_FILE))
                    .ok()
                    .map(|value| value.trim().to_owned())
                    .filter(|v| !v.is_empty())
                    .map(|key| {
                        // Pin a legacy key before the user can change services.
                        // A failed migration must never enable automatic reuse.
                        let scoped = crate::ai::Access::legacy(key.clone(), saved);
                        if write_access(dir, &scoped).is_ok() {
                            scoped
                        } else {
                            crate::ai::Access::legacy(key, None)
                        }
                    })
                    .unwrap_or_default()
            }
            Err(_) => crate::ai::Access::default(),
        }
    }

    /// The row id in a `custom:<n>` food id.
    fn custom_id(id: &str) -> Option<i64> {
        id.strip_prefix("custom:")?.parse().ok()
    }

    /// The app's private data folder.
    #[cfg(target_os = "android")]
    pub fn data_dir() -> Option<PathBuf> {
        context_dir("getFilesDir")
    }

    /// A private folder that Android's automatic backup skips, for large
    /// files the app can recreate (the bundled food database).
    #[cfg(all(
        target_os = "android",
        any(feature = "bundled-foods", feature = "bundled-places")
    ))]
    pub fn no_backup_dir() -> Option<PathBuf> {
        context_dir("getNoBackupFilesDir")
    }

    #[cfg(all(
        not(any(target_os = "android", target_os = "ios")),
        any(feature = "bundled-foods", feature = "bundled-places")
    ))]
    pub fn no_backup_dir() -> Option<PathBuf> {
        data_dir()
    }

    /// Where secrets live: on Android, a private folder its automatic backup
    /// skips.
    #[cfg(target_os = "android")]
    fn secrets_dir() -> Option<PathBuf> {
        context_dir("getNoBackupFilesDir")
    }

    /// On iOS, a folder in the app's data that's excluded from iCloud and
    /// computer backups.
    #[cfg(target_os = "ios")]
    fn secrets_dir() -> Option<PathBuf> {
        let dir = data_dir()?.join("secrets");
        std::fs::create_dir_all(&dir).ok()?;
        if let Err(error) = crate::ios_storage::exclude_from_backup(&dir) {
            warn!("AI folder: {error}");
        }
        Some(dir)
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn secrets_dir() -> Option<PathBuf> {
        data_dir()
    }

    /// The app's own container on iOS (its sandbox).
    #[cfg(target_os = "ios")]
    fn home() -> Option<PathBuf> {
        std::env::var_os("HOME").map(PathBuf::from)
    }

    /// A folder from one of the Context's `File`-returning getters.
    #[cfg(target_os = "android")]
    fn context_dir(getter: &str) -> Option<PathBuf> {
        use jni::objects::{JObject, JString};

        let ctx = ndk_context::android_context();
        // SAFETY: ndk-context holds a valid JavaVM pointer and a global
        // reference to the Android context for the life of the process.
        let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) }.ok()?;
        let mut env = vm.attach_current_thread().ok()?;
        let context = unsafe { JObject::from_raw(ctx.context().cast()) };
        let dir = env
            .call_method(&context, getter, "()Ljava/io/File;", &[])
            .ok()?
            .l()
            .ok()?;
        let path = env
            .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
            .ok()?
            .l()
            .ok()?;
        let path: String = env.get_string(&JString::from(path)).ok()?.into();
        Some(PathBuf::from(path))
    }

    /// The app's private data folder: on iOS, Application Support in its
    /// container. Marked to skip automatic backups before opening SQLite.
    #[cfg(target_os = "ios")]
    pub fn data_dir() -> Option<PathBuf> {
        home().map(|home| home.join("Library/Application Support/openmacro"))
    }

    /// The app's private data folder.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub fn data_dir() -> Option<PathBuf> {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share"))
            })
            .map(|dir| dir.join("openmacro"))
    }

    #[cfg(test)]
    mod backup_tests {
        use super::*;

        /// Build a portable QA diary without opening a live profile, reading
        /// device settings or adding a demo switch to mobile release builds.
        fn example_diary(now: chrono::DateTime<chrono::Utc>) -> crate::backup::BackupFile {
            let data = crate::seed::demo(now.with_timezone(&chrono::Local).date_naive());
            let mut example = Persistence {
                store: Some(Store::open_in_memory().unwrap()),
                path: None,
            };
            example.replace_history(&data).unwrap();
            example.save_settings(&data.profile, &data.goal, &data.program);
            example.save_prefs(&crate::prefs::Prefs {
                setup: crate::prefs::Setup::Finished,
                ..Default::default()
            });
            crate::backup::BackupFile::new(example.snapshot().unwrap(), now)
        }

        #[test]
        fn example_diary_restores_without_device_connections() {
            let example = example_diary(chrono::Utc::now());
            let parsed = crate::backup::BackupFile::parse(&example.to_json()).unwrap();
            assert!(!parsed.data.settings.contains_key(AI));
            assert!(!parsed.data.settings.contains_key(HEALTH));
            assert!(parsed.data.settings.contains_key(PREFS));
            let mut device = Persistence {
                store: Some(Store::open_in_memory().unwrap()),
                path: None,
            };
            device.restore(&parsed.data).unwrap();
            let restored = device.load().unwrap();
            assert!(restored.log.len() > 100);
            assert_eq!(restored.log.len(), example.data.log.len());
            assert_eq!(restored.weigh_ins, example.data.weigh_ins);
            assert_eq!(
                device.load_prefs().unwrap().setup,
                crate::prefs::Setup::Finished
            );
        }

        #[test]
        #[ignore = "Set OPENMACRO_DEMO_OUTPUT to a new file for a test device"]
        fn write_example_diary() {
            use std::io::Write;
            let path =
                std::env::var_os("OPENMACRO_DEMO_OUTPUT").expect("Set OPENMACRO_DEMO_OUTPUT");
            let example = example_diary(chrono::Utc::now());
            std::fs::File::create_new(path)
                .expect("Choose a new output path")
                .write_all(example.to_json().as_bytes())
                .unwrap();
        }

        #[test]
        fn portable_backups_cannot_transfer_connections_or_replace_local_approval() {
            let mut device = Persistence {
                store: Some(Store::open_in_memory().unwrap()),
                path: None,
            };
            let local = crate::ai::AiSettings::default();
            device.save_ai_settings(&local);
            device.save_prefs(&crate::prefs::Prefs::default());
            let mut portable = device.snapshot().unwrap();
            assert!(!portable.settings.contains_key(AI));
            assert!(!portable.settings.contains_key(HEALTH));
            assert!(portable.settings.contains_key(PREFS));

            portable
                .settings
                .insert(HEALTH.into(), serde_json::json!({"enabled":true}));
            portable.settings.insert(
                AI.into(),
                serde_json::json!({"provider":"Custom","base_url":"https://example.org"}),
            );
            device.restore(&portable).unwrap();
            assert_eq!(device.load_ai_settings(), Some(local));
            assert!(device.load_health().is_none());
            assert!(device.load_prefs().is_some());
            let mut fresh = Persistence {
                store: Some(Store::open_in_memory().unwrap()),
                path: None,
            };
            fresh.restore(&portable).unwrap();
            assert!(fresh.load_ai_settings().is_none());
            assert!(fresh.load_health().is_none());
        }

        #[test]
        fn removing_an_old_key_cannot_fall_back_to_its_legacy_file() {
            let dir = std::env::temp_dir().join(format!(
                "om-access-{}-{}",
                std::process::id(),
                chrono::Utc::now().timestamp_micros()
            ));
            std::fs::create_dir(&dir).unwrap();
            let legacy = dir.join(AI_KEY_FILE);
            std::fs::write(&legacy, "sample-key").unwrap();
            let settings = crate::ai::AiSettings::default();
            let migrated = crate::ai::Access::legacy("sample-key".into(), Some(&settings));
            assert!(read_access(&dir, Some(&settings)) == migrated);
            assert!(!legacy.exists());
            assert!(read_access(&dir, None) == migrated);
            write_access(&dir, &crate::ai::Access::default()).unwrap();
            assert!(!legacy.exists());
            assert!(read_access(&dir, None) == crate::ai::Access::default());
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;

    /// The web preview keeps data in memory only.
    pub struct Persistence;

    impl Persistence {
        pub fn open() -> Self {
            Self
        }

        pub fn location(&self) -> Option<String> {
            None
        }

        pub fn load(&self) -> Option<Data> {
            None
        }

        pub fn insert_entry(&self, _entry: &LogEntry) -> Option<i64> {
            None
        }

        pub fn update_entry(&self, _entry: &LogEntry) -> bool {
            true
        }

        pub fn set_entries_deleted(&mut self, _ids: &[i64], _deleted: bool) -> bool {
            true
        }

        pub fn delete_entry(&self, _id: i64) {}

        pub fn insert_weigh_in(&self, _weigh_in: &WeighIn) {}

        pub fn insert_measurement(&self, _m: &Measurement) {}

        pub fn delete_measurement(&self, _m: &Measurement) {}

        pub fn measurements(&self) -> Vec<Measurement> {
            Vec::new()
        }

        pub fn delete_weigh_in(&self, _weigh_in: &WeighIn) {}

        pub fn set_day_status(&self, _date: NaiveDate, _status: DayStatus) {}

        pub fn save_settings(&self, _profile: &Profile, _goal: &Goal, _program: &CoachedProgram) {}

        pub fn replace_history(&mut self, _data: &Data) -> Option<Vec<LogEntry>> {
            None
        }

        pub fn insert_custom_food(&self, _food: &Food) -> Option<String> {
            None
        }

        pub fn insert_recipe(&self, _recipe: &Recipe) -> Option<String> {
            None
        }

        pub fn update_custom_food(&self, _food: &Food) {}

        pub fn update_recipe(&self, _id: &str, _recipe: &Recipe) {}

        pub fn recipes(&self) -> Vec<(String, Recipe)> {
            Vec::new()
        }

        pub fn delete_custom_food(&self, _id: &str) {}

        pub fn custom_foods(&self) -> Vec<Food> {
            Vec::new()
        }

        pub fn insert_check_in(&self, _check_in: &CheckIn) {}

        pub fn save_prefs(&self, _prefs: &crate::prefs::Prefs) {}

        pub fn save_ai_settings(&self, _settings: &crate::ai::AiSettings) {}

        pub fn load_ai_settings(&self) -> Option<crate::ai::AiSettings> {
            None
        }

        /// Web preview access lasts for the current session only.
        pub fn save_ai_access(&self, _access: &crate::ai::Access) -> Result<(), String> {
            Ok(())
        }

        pub fn save_second_opinions(&self, _jobs: &[crate::second_opinion::Job]) {}

        pub fn load_second_opinions(&self) -> Vec<crate::second_opinion::Job> {
            Vec::new()
        }

        pub fn load_ai_access(&self) -> crate::ai::Access {
            crate::ai::Access::default()
        }

        pub fn load_prefs(&self) -> Option<crate::prefs::Prefs> {
            None
        }

        pub fn save_coach_settings(&self, _settings: &crate::state::CoachSettings) {}

        pub fn save_manual_targets(&self, _targets: Option<MacroTargets>) {}

        pub fn save_check_in_day(&self, _day: &str) {}

        pub fn load_check_in_day(&self) -> Option<String> {
            None
        }

        pub fn set_favorite(&self, _food: &Food, _favorite: bool) {}

        pub fn favorites(&self) -> Vec<Food> {
            Vec::new()
        }

        pub fn save_region(&self, _code: &str) {}

        pub fn load_region(&self) -> Option<String> {
            None
        }
    }
}
