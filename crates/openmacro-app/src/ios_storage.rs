//! iPhone storage. Keep the diary and the app's own exports separate
//! from documents someone else has placed in the Files folder.
use std::path::Path;

#[cfg(target_os = "ios")]
use objc2_foundation::{NSNumber, NSString, NSURL};
#[cfg(target_os = "ios")]
use std::path::PathBuf;

#[cfg(target_os = "ios")]
pub fn documents() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Documents"))
}

#[cfg(target_os = "ios")]
pub fn exclude_from_backup(path: &Path) -> Result<(), String> {
    use objc2_foundation::NSURLIsExcludedFromBackupKey;

    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let yes = NSNumber::numberWithBool(true);
    // SAFETY: Foundation defines this resource key and expects an NSNumber.
    unsafe { url.setResourceValue_forKey_error(Some(&yes), NSURLIsExcludedFromBackupKey) }
        .map_err(|_| "Couldn't mark the file to skip automatic backup.".to_string())
}

#[cfg(target_os = "ios")]
fn available_bytes(dir: &Path) -> Option<u64> {
    use objc2_foundation::NSURLVolumeAvailableCapacityForImportantUsageKey;

    let url = NSURL::fileURLWithPath(&NSString::from_str(&dir.to_string_lossy()));
    let mut value = None;
    // SAFETY: Foundation owns the static key. This value is an NSNumber,
    // which we check before reading the result.
    unsafe {
        url.getResourceValue_forKey_error(
            &mut value,
            NSURLVolumeAvailableCapacityForImportantUsageKey,
        )
    }
    .ok()?;
    Some(value?.downcast_ref::<NSNumber>()?.unsignedLongLongValue())
}

fn check_space(available: Option<u64>, needed: u64) -> Result<(), String> {
    if available.is_some_and(|bytes| bytes < needed) {
        return Err("Free up space on this iPhone, then try saving again.".into());
    }
    // Capacity is advisory. Always handle an actual write failure too.
    Ok(())
}

#[cfg(target_os = "ios")]
pub fn save_exports(files: &[crate::export::ExportFile]) -> Result<(), String> {
    use std::io::Write;

    let dir = documents().ok_or("No folder to save to.")?;
    std::fs::create_dir_all(&dir).map_err(|_| "Couldn't open the OpenMacro folder.")?;
    let needed = files.iter().map(|f| f.contents.len() as u64).sum();
    check_space(available_bytes(&dir), needed)?;
    for file in files {
        // Keep the last good file intact if this export fails or is interrupted.
        let error = || {
            format!(
                "Couldn't save {}. Check the available space on this iPhone.",
                file.name
            )
        };
        let mut temp = tempfile::NamedTempFile::new_in(&dir).map_err(|_| error())?;
        exclude_from_backup(temp.path())?;
        temp.write_all(file.contents.as_bytes())
            .map_err(|_| error())?;
        temp.as_file().sync_all().map_err(|_| error())?;
        exclude_from_backup(temp.path())?;
        let path = dir.join(&file.name);
        temp.persist(&path).map_err(|_| error())?;
        exclude_from_backup(&path)?;
    }
    Ok(())
}

#[cfg(any(test, feature = "bundled-foods", feature = "bundled-places"))]
fn old_copy(name: &str, database: &str) -> bool {
    name.strip_prefix(database)
        .and_then(|s| s.strip_prefix('-'))
        .and_then(|s| s.strip_suffix(".db").or_else(|| s.strip_suffix(".partial")))
        .is_some_and(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Only called after opening the corresponding read-only app resource.
#[cfg(all(
    target_os = "ios",
    any(feature = "bundled-foods", feature = "bundled-places")
))]
pub fn remove_legacy_cache(database: &str) {
    let Some(home) = std::env::var_os("HOME") else {
        return;
    };
    let cache = PathBuf::from(home).join("Library/Caches/openmacro");
    if let Ok(entries) = std::fs::read_dir(cache) {
        for entry in entries.flatten() {
            if old_copy(&entry.file_name().to_string_lossy(), database)
                && entry.file_type().is_ok_and(|ty| ty.is_file())
            {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

fn export_date(name: &str, prefix: &str, suffix: &str) -> Option<chrono::NaiveDate> {
    let date = name.strip_prefix(prefix)?.strip_suffix(suffix)?;
    (date.len() == 10).then(|| chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())?
}

#[cfg(target_os = "ios")]
pub fn latest_backup() -> Option<chrono::NaiveDate> {
    std::fs::read_dir(documents()?)
        .ok()?
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|ty| ty.is_file()))
        .filter_map(|e| export_date(e.file_name().to_str()?, "openmacro-backup-", ".json"))
        .max()
}

#[cfg(target_os = "ios")]
pub fn read_backup(date: chrono::NaiveDate) -> Result<crate::backup::BackupFile, String> {
    let path = documents()
        .ok_or("No folder to read from.")?
        .join(format!("openmacro-backup-{date}.json"));
    if !path.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
        return Err("That backup has moved. Choose a file to restore.".into());
    }
    let text = std::fs::read_to_string(path)
        .map_err(|_| "Couldn't open that backup. Choose a different file.")?;
    crate::backup::BackupFile::parse(&text)
}

/// Recognise precisely the filenames produced by earlier app versions.
fn is_export(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    [
        ("openmacro-backup-", ".json"),
        ("openmacro-food-log-", ".csv"),
        ("openmacro-weigh-ins-", ".csv"),
        ("openmacro-daily-", ".csv"),
    ]
    .iter()
    .any(|(prefix, suffix)| export_date(name, prefix, suffix).is_some())
}

#[cfg(target_os = "ios")]
pub fn prepare(dir: &Path) {
    use dioxus::logger::tracing::warn;

    // Mark the parent, so both existing and future database sidecars and
    // queued photo files inherit the same backup policy.
    if let Err(error) = exclude_from_backup(dir) {
        warn!("private directory: {error}");
    }
    let Some(entries) = documents().and_then(|path| std::fs::read_dir(path).ok()) else {
        return;
    };
    for entry in entries.flatten() {
        if is_export(&entry.path()) && entry.file_type().is_ok_and(|ty| ty.is_file()) {
            if let Err(error) = exclude_from_backup(&entry.path()) {
                warn!("previous export: {error}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_cleanup_only_targets_a_replaced_database() {
        assert!(old_copy("foods-7c0645c1166698e1.db", "foods"));
        assert!(old_copy("places-9a3bf9f3e16eb139.partial", "places"));
        for name in [
            "foods-custom.db",
            "places-9a3bf9f3e16eb139.db",
            "foods-7c0645c1166698e1.db-wal",
            "openmacro.db",
        ] {
            assert!(!old_copy(name, "foods"));
        }
    }

    #[test]
    fn only_recognises_openmacro_export_filenames() {
        for name in [
            "openmacro-backup-2026-10-15.json",
            "openmacro-weigh-ins-2026-10-15.csv",
            "openmacro-daily-2026-10-15.csv",
            "openmacro-food-log-2026-10-15.csv",
        ] {
            assert!(is_export(Path::new(name)));
        }
        for name in [
            "notes.json",
            "openmacro-backup-2026-10-15.csv",
            "openmacro-backup-2026-10-15-copy.json",
            "openmacro-daily-2026-14-31.csv",
            "openmacro-daily-today.csv",
        ] {
            assert!(!is_export(Path::new(name)));
        }
    }

    #[test]
    fn insufficient_space_stops_the_export_before_writing() {
        assert!(check_space(Some(599), 600).is_err());
        assert!(check_space(Some(600), 600).is_ok());
        assert!(check_space(None, 600).is_ok());
    }
}
