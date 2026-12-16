use crate::model::{DailyRecord, DayStatDto, PersistedStore};
use chrono::{Duration, Local, NaiveDate};
use std::fs;
use std::path::{Path, PathBuf};

const DATA_FILE_NAME: &str = "sitreminder-data.json";

pub fn data_file_path(config_dir: &Path) -> PathBuf {
    config_dir.join(DATA_FILE_NAME)
}

pub fn load_store(config_dir: &Path) -> PersistedStore {
    let path = data_file_path(config_dir);
    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str::<PersistedStore>(&content).unwrap_or_default(),
        Err(_) => PersistedStore::default(),
    }
}

pub fn save_store(config_dir: &Path, store: &PersistedStore) -> Result<(), String> {
    fs::create_dir_all(config_dir).map_err(|e| format!("create config dir failed: {e}"))?;
    let path = data_file_path(config_dir);
    let tmp = config_dir.join(format!("{DATA_FILE_NAME}.tmp"));
    let json =
        serde_json::to_string_pretty(store).map_err(|e| format!("serialize store failed: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("write tmp store failed: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("rename tmp store failed: {e}"))?;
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
