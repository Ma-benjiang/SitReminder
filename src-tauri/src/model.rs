use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Idle,
    Working,
    Prompted,
    Paused,
    Standing,
    Suspended,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Language {
    #[default]
    Zh,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PetDockEdge {
    #[default]
    None,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PetDockStatePayload {
    pub edge: PetDockEdge,
    pub tucked: bool,
    pub dragging: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PromptAnchorMode {
    #[default]
    Standalone,
    BubbleLeft,
    BubbleRight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptPlacementPayload {
    pub mode: PromptAnchorMode,
    pub tail_y: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct SettingsData {
    pub work_minutes: f64,
    pub stand_minutes: f64,
    pub idle_pause_minutes: f64,
    pub show_overlay: bool,
    pub pause_in_fullscreen: bool,
    pub play_sound: bool,
    pub show_mini_bar: bool,
    pub pet_edge_auto_hide: bool,
    pub use_custom_pet: bool,
    pub use_notification: bool,
    pub theme: ThemeMode,
    pub language: Language,
}

impl Default for SettingsData {
    fn default() -> Self {
        Self {
            work_minutes: 50.0,
            stand_minutes: 10.0,
            idle_pause_minutes: 2.0,
            show_overlay: true,
            pause_in_fullscreen: true,
            play_sound: true,
            show_mini_bar: true,
            pet_edge_auto_hide: true,
            use_custom_pet: false,
            use_notification: true,
            theme: ThemeMode::System,
            language: Language::Zh,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct DailyRecord {
    pub rounds: u32,
    pub stand_seconds: f64,
    pub sit_seconds: f64,
    pub stand_max_seconds: f64,
    pub stand_count: u32,
    pub last_stand_ts: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MiniBarPosition {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct PersistedStore {
    pub onboarding_completed: bool,
    pub settings: SettingsData,
    pub suspend_until_ts: Option<f64>,
    pub suspended_remaining: f64,
    pub suspend_from_prompted: bool,
    pub mini_bar_pos: Option<MiniBarPosition>,
    pub pet_dock_edge: PetDockEdge,
    pub days: BTreeMap<String, DailyRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayStatDto {
    pub date: String,
    pub label: String,
    pub full_date: String,
    pub is_today: bool,
    pub rounds: u32,
    pub stand_minutes: u32,
    pub sit_minutes: u32,
    pub stand_max_minutes: u32,
    pub stand_count: u32,
    pub average_stand_minutes: u32,
    pub stand_ratio_percent: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiSnapshot {
    pub phase: Phase,
    pub away: bool,
    pub sit_prompted: bool,
    pub prompt_preview: bool,
    pub onboarding_completed: bool,
    pub fullscreen_busy: bool,
    pub shortcut_registered: bool,
    pub work_elapsed_secs: f64,
    pub work_target_secs: f64,
    pub stood_secs: f64,
    pub stand_target_secs: f64,
    pub suspend_remaining_secs: f64,
    pub work_clock: String,
    pub overtime_clock: String,
    pub stand_clock: String,
    pub suspend_text: String,
    pub shortcut_label: String,
    pub platform: String,
    pub launch_at_login: bool,
    pub settings: SettingsData,
    pub today: DayStatDto,
    pub recent_7_days: Vec<DayStatDto>,
    pub week_rounds: u32,
    pub week_stand_minutes: u32,
    pub total_rounds: u32,
    pub total_stand_minutes: u32,
    pub active_days_30: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToastPayload {
    pub title: String,
    pub body: String,
    pub seconds: u64,
    pub variant: String,
}
