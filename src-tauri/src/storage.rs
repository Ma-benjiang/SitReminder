use crate::model::{DailyRecord, DayStatDto, PersistedStore};
use chrono::{Duration, Local, NaiveDate};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

const DATA_FILE_NAME: &str = "sitreminder-data.json";
const DATA_BAK_NAME: &str = "sitreminder-data.json.bak";
const DATA_CORRUPT_NAME: &str = "sitreminder-data.json.corrupt";
const CUSTOM_PET_FILE_NAME: &str = "custom-pet-sprite.png";
const MAX_CUSTOM_PET_BYTES: usize = 16 * 1024 * 1024;
const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

fn write_atomic_synced(path: &Path, tmp: &Path, bytes: &[u8]) -> Result<(), String> {
    {
        let mut file = File::create(tmp).map_err(|e| format!("create tmp failed: {e}"))?;
        file.write_all(bytes)
            .map_err(|e| format!("write tmp failed: {e}"))?;
        file.sync_all()
            .map_err(|e| format!("sync tmp failed: {e}"))?;
    }
    if let Err(err) = fs::rename(tmp, path) {
        std::thread::sleep(std::time::Duration::from_millis(25));
        fs::rename(tmp, path).map_err(|e2| format!("rename tmp failed: {err}; retry: {e2}"))?;
    }
    Ok(())
}

pub fn data_file_path(config_dir: &Path) -> PathBuf {
    config_dir.join(DATA_FILE_NAME)
}

pub fn custom_pet_path(config_dir: &Path) -> PathBuf {
    config_dir.join(CUSTOM_PET_FILE_NAME)
}

pub fn save_custom_pet_bytes(config_dir: &Path, bytes: &[u8]) -> Result<(), String> {
    if bytes.is_empty() {
        return Err("Custom sprite file is empty".into());
    }
    if bytes.len() > MAX_CUSTOM_PET_BYTES {
        return Err("Custom sprite exceeds 16 MB limit".into());
    }
    if bytes.len() < PNG_SIGNATURE.len() || bytes[..PNG_SIGNATURE.len()] != PNG_SIGNATURE {
        return Err("Custom sprite must be a valid PNG stream".into());
    }
    fs::create_dir_all(config_dir).map_err(|e| format!("create config dir failed: {e}"))?;
    let path = custom_pet_path(config_dir);
    let tmp = config_dir.join(format!("{CUSTOM_PET_FILE_NAME}.tmp"));
    write_atomic_synced(&path, &tmp, bytes)?;
    Ok(())
}

pub fn load_custom_pet_bytes(config_dir: &Path) -> Option<Vec<u8>> {
    let path = custom_pet_path(config_dir);
    let bytes = fs::read(path).ok()?;
    if bytes.len() >= PNG_SIGNATURE.len() && bytes[..PNG_SIGNATURE.len()] == PNG_SIGNATURE {
        Some(bytes)
    } else {
        None
    }
}

pub fn delete_custom_pet(config_dir: &Path) {
    let path = custom_pet_path(config_dir);
    let _ = fs::remove_file(path);
}

pub fn load_store(config_dir: &Path) -> PersistedStore {
    let path = data_file_path(config_dir);
    let bak = config_dir.join(DATA_BAK_NAME);
    if let Ok(content) = fs::read_to_string(&path) {
        match serde_json::from_str::<PersistedStore>(&content) {
            Ok(parsed) => return parsed,
            Err(err) => {
                eprintln!("Corrupt store JSON at {}: {err}", path.display());
                let corrupt = config_dir.join(DATA_CORRUPT_NAME);
                let _ = fs::copy(&path, &corrupt);
            }
        }
    }
    if let Ok(bak_content) = fs::read_to_string(&bak) {
        if let Ok(parsed) = serde_json::from_str::<PersistedStore>(&bak_content) {
            eprintln!("Recovered store from backup {}", bak.display());
            return parsed;
        }
    }
    PersistedStore::default()
}

pub fn save_store(config_dir: &Path, store: &PersistedStore) -> Result<(), String> {
    fs::create_dir_all(config_dir).map_err(|e| format!("create config dir failed: {e}"))?;
    let path = data_file_path(config_dir);
    let tmp = config_dir.join(format!("{DATA_FILE_NAME}.tmp"));
    let bak = config_dir.join(DATA_BAK_NAME);
    let json =
        serde_json::to_string_pretty(store).map_err(|e| format!("serialize store failed: {e}"))?;
    if path.exists() {
        let _ = fs::copy(&path, &bak);
    }
    write_atomic_synced(&path, &tmp, json.as_bytes())?;
    Ok(())
}

pub fn today_date_local() -> NaiveDate {
    Local::now().date_naive()
}

pub fn format_day_key(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

pub fn day_stat_from_record(
    date: NaiveDate,
    today: NaiveDate,
    rec: Option<&DailyRecord>,
) -> DayStatDto {
    let r = rec.cloned().unwrap_or_default();
    let avg_secs = if r.stand_count > 0 {
        r.stand_seconds / f64::from(r.stand_count)
    } else {
        0.0
    };
    let active_total = r.stand_seconds + r.sit_seconds;
    let stand_ratio_percent = if active_total >= 1.0 {
        Some(((r.stand_seconds / active_total) * 100.0).round() as u32)
    } else {
        None
    };
    DayStatDto {
        date: format_day_key(date),
        label: date.format("%-m/%-d").to_string(),
        full_date: date.format("%m-%d").to_string(),
        is_today: date == today,
        rounds: r.rounds,
        stand_minutes: (r.stand_seconds / 60.0).round() as u32,
        sit_minutes: (r.sit_seconds / 60.0).round() as u32,
        stand_max_minutes: (r.stand_max_seconds / 60.0).round() as u32,
        stand_count: r.stand_count,
        average_stand_minutes: (avg_secs / 60.0).round() as u32,
        stand_ratio_percent,
    }
}

pub fn recent_days(store: &PersistedStore, today: NaiveDate, count: i64) -> Vec<DayStatDto> {
    (0..count)
        .rev()
        .map(|offset| {
            let d = today - Duration::days(offset);
            let key = format_day_key(d);
            day_stat_from_record(d, today, store.days.get(&key))
        })
        .collect()
}

pub fn last_n_days_summary(store: &PersistedStore, today: NaiveDate, count: i64) -> (u32, u32) {
    let start = today - Duration::days(count - 1);
    let mut rounds = 0u32;
    let mut stand_secs = 0.0f64;
    for (key, rec) in &store.days {
        if let Ok(d) = NaiveDate::parse_from_str(key, "%Y-%m-%d") {
            if d >= start && d <= today {
                rounds += rec.rounds;
                stand_secs += rec.stand_seconds;
            }
        }
    }
    (rounds, (stand_secs / 60.0).round() as u32)
}

pub fn total_stats(store: &PersistedStore) -> (u32, u32) {
    let mut rounds = 0u32;
    let mut stand_secs = 0.0f64;
    for rec in store.days.values() {
        rounds += rec.rounds;
        stand_secs += rec.stand_seconds;
    }
    (rounds, (stand_secs / 60.0).round() as u32)
}

pub fn active_days_last(store: &PersistedStore, today: NaiveDate, count: i64) -> u32 {
    let start = today - Duration::days(count - 1);
    store
        .days
        .iter()
        .filter(|(key, rec)| {
            rec.stand_seconds > 0.0
                && NaiveDate::parse_from_str(key, "%Y-%m-%d")
                    .map(|d| d >= start && d <= today)
                    .unwrap_or(false)
        })
        .count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{PetDockEdge, PetTimerDisplay};

    #[test]
    fn custom_pet_storage_roundtrip_and_png_validation() {
        let unique = format!(
            "sitreminder-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let dir = std::env::temp_dir().join(unique);
        let _ = fs::remove_dir_all(&dir);

        // Reject invalid non-PNG payloads
        assert!(save_custom_pet_bytes(&dir, b"").is_err());
        assert!(save_custom_pet_bytes(&dir, b"not-a-png-stream").is_err());

        // Valid PNG header roundtrip
        let mut valid_png = PNG_SIGNATURE.to_vec();
        valid_png.extend_from_slice(&[0, 0, 0, 13, b'I', b'H', b'D', b'R']);
        assert!(save_custom_pet_bytes(&dir, &valid_png).is_ok());
        assert_eq!(load_custom_pet_bytes(&dir).as_deref(), Some(valid_png.as_slice()));

        delete_custom_pet(&dir);
        assert!(load_custom_pet_bytes(&dir).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn v2_persisted_store_migrates_cleanly_to_v3() {
        let v2_json = r#"{
          "onboardingCompleted": true,
          "settings": {
            "workMinutes": 45,
            "standMinutes": 12,
            "idlePauseMinutes": 3,
            "showOverlay": true,
            "pauseInFullscreen": true,
            "playSound": false,
            "showMiniBar": true,
            "useNotification": true,
            "theme": "dark",
            "language": "en"
          },
          "miniBarPos": { "x": 1200, "y": 700 },
          "days": {}
        }"#;

        let migrated: PersistedStore = serde_json::from_str(v2_json).unwrap();
        assert!(migrated.onboarding_completed);
        assert_eq!(migrated.settings.work_minutes, 45.0);
        assert!(migrated.settings.show_mini_bar);
        assert!(migrated.settings.pet_edge_auto_hide);
        assert_eq!(migrated.settings.pet_timer_display, PetTimerDisplay::Hover);
        assert_eq!(migrated.settings.pet_preset, "default");
        assert!(!migrated.settings.use_custom_pet);
        assert_eq!(migrated.pet_dock_edge, PetDockEdge::None);
        assert_eq!(migrated.mini_bar_pos.unwrap().scale, None);
    }

    #[test]
    fn corrupt_primary_store_is_quarantined_and_falls_back_to_backup() {
        let unique = format!(
            "sitreminder-store-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let dir = std::env::temp_dir().join(unique);
        let _ = fs::remove_dir_all(&dir);

        let mut store1 = PersistedStore::default();
        store1.onboarding_completed = true;
        store1.settings.work_minutes = 40.0;
        save_store(&dir, &store1).unwrap();

        let mut store2 = store1.clone();
        store2.settings.work_minutes = 55.0;
        save_store(&dir, &store2).unwrap();

        // Corrupt the primary file -> should preserve .corrupt and recover previous valid .bak
        fs::write(data_file_path(&dir), "{broken-json").unwrap();
        let loaded = load_store(&dir);
        assert!(loaded.onboarding_completed);
        assert_eq!(loaded.settings.work_minutes, 40.0);
        assert!(dir.join(DATA_CORRUPT_NAME).exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
