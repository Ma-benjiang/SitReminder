use crate::i18n;
use crate::model::{
    Language, PersistedStore, PetTimerDisplay, Phase, SettingsData, ThemeMode, ToastPayload,
    UiSnapshot,
};
use crate::sound::SoundKind;
use crate::storage::{
    active_days_last, day_stat_from_record, format_day_key, last_n_days_summary, recent_days,
    total_stats,
};
use chrono::{DateTime, Duration, Local, NaiveDate, NaiveTime, TimeZone};

#[derive(Debug, Clone, PartialEq)]
pub enum SideEffect {
    PlaySound(SoundKind),
    Beep,
    ShowPrompt,
    HidePrompt,
    ShowToast(ToastPayload),
    SendNotificationOrToast {
        notify_title: String,
        fallback_toast: ToastPayload,
    },
    SyncMiniBar,
    SyncTheme(ThemeMode),
    SyncLanguage(Language),
    Persist,
}

pub const PROMPT_AUTO_DISMISS_SECS: f64 = 90.0;

fn sanitize_f64(value: f64, fallback: f64, min: f64, max: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback.clamp(min, max)
    }
}

pub fn sanitize_pet_preset(raw: &str) -> String {
    match raw {
        "default" | "usagi" | "hedgehog" | "labubu" | "miku" | "paimon" | "frieren" => {
            raw.to_string()
        }
        _ => "default".into(),
    }
}

pub struct AppEngine {
    pub store: PersistedStore,
    pub store_dirty: bool,
    pub phase: Phase,
    pub work_elapsed: f64,
    pub sit_extra_minutes: f64,
    pub pre_stand_work_elapsed: Option<f64>,
    pub pre_stand_sit_extra: f64,
    pub stand_start_ts: Option<f64>,
    pub stand_start_day: Option<NaiveDate>,
    pub last_stand_tick_ts: Option<f64>,
    pub stand_extra_minutes: f64,
    pub sit_prompted: bool,
    pub prompt_preview: bool,
    pub prompt_hovered: bool,
    prompt_paused_remaining: Option<f64>,
    pub paused_remaining: f64,
    pub away: bool,
    pub prompt_auto_dismiss_at: Option<f64>,
    pub stand_nudge_at: Option<f64>,
    pub fullscreen_busy: bool,
    pub shortcut_registered: bool,
    pub launch_at_login: bool,
}

impl AppEngine {
    pub fn new(mut store: PersistedStore, now_ts: f64) -> Self {
        let mut store_dirty = false;
        let mut phase = if store.onboarding_completed {
            Phase::Working
        } else {
            Phase::Idle
        };
        if let Some(until) = store.suspend_until_ts {
            if until > now_ts && store.onboarding_completed {
                phase = Phase::Suspended;
            } else {
                store.suspend_until_ts = None;
                store_dirty = true;
            }
        }
        Self {
            store,
            store_dirty,
            phase,
            work_elapsed: 0.0,
            sit_extra_minutes: 0.0,
            pre_stand_work_elapsed: None,
            pre_stand_sit_extra: 0.0,
            stand_start_ts: None,
            stand_start_day: None,
            last_stand_tick_ts: None,
            stand_extra_minutes: 0.0,
            sit_prompted: false,
            prompt_preview: false,
            prompt_hovered: false,
            prompt_paused_remaining: None,
            paused_remaining: 0.0,
            away: false,
            prompt_auto_dismiss_at: None,
            stand_nudge_at: None,
            fullscreen_busy: false,
            shortcut_registered: true,
            launch_at_login: false,
        }
    }

    pub fn work_target_secs(&self) -> f64 {
        (self.store.settings.work_minutes.round().max(1.0) + self.sit_extra_minutes) * 60.0
    }

    pub fn stand_target_secs(&self) -> f64 {
        (self.store.settings.stand_minutes + self.stand_extra_minutes) * 60.0
    }

    pub fn remaining_work(&self) -> f64 {
        (self.work_target_secs() - self.work_elapsed).max(0.0)
    }

    pub fn stood_secs(&self, now_ts: f64) -> f64 {
        match self.stand_start_ts {
            Some(start) => (now_ts - start).max(0.0),
            None => 0.0,
        }
    }

    pub fn suspend_remaining_secs(&self, now_ts: f64) -> f64 {
        match self.store.suspend_until_ts {
            Some(until) => (until - now_ts).max(0.0),
            None => 0.0,
        }
    }

    pub fn away_reset_threshold_secs(&self) -> f64 {
        let pause_mins = self.store.settings.idle_pause_minutes;
        let stand_mins = self.store.settings.stand_minutes.clamp(5.0, 15.0);
        stand_mins.max(pause_mins) * 60.0
    }

    fn clear_prompt_auto_dismiss(&mut self) {
        self.prompt_auto_dismiss_at = None;
        self.prompt_hovered = false;
        self.prompt_paused_remaining = None;
    }

    pub fn set_prompt_hovered(&mut self, hovered: bool, now_ts: f64) {
        if self.prompt_hovered == hovered {
            return;
        }
        self.prompt_hovered = hovered;
        if hovered {
            if let Some(dismiss_at) = self.prompt_auto_dismiss_at {
                self.prompt_paused_remaining = Some((dismiss_at - now_ts).max(1.0));
            }
        } else if let Some(rem) = self.prompt_paused_remaining.take() {
            if self.prompt_auto_dismiss_at.is_some() {
                self.prompt_auto_dismiss_at = Some(now_ts + rem);
            }
        }
    }

    pub fn tick(
        &mut self,
        now_ts: f64,
        dt_secs: f64,
        idle_secs: f64,
        fullscreen_busy: bool,
        today: NaiveDate,
    ) -> Vec<SideEffect> {
        self.tick_with_lock(now_ts, dt_secs, idle_secs, fullscreen_busy, false, today)
    }

    pub fn tick_with_lock(
        &mut self,
        now_ts: f64,
        dt_secs: f64,
        idle_secs: f64,
        fullscreen_busy: bool,
        workstation_locked: bool,
        today: NaiveDate,
    ) -> Vec<SideEffect> {
        let mut effects = Vec::new();
        if dt_secs <= 0.0 {
            return effects;
        }

        let reset_threshold = self.away_reset_threshold_secs();
        let prev_fs = self.fullscreen_busy;
        self.away =
            workstation_locked || idle_secs >= self.store.settings.idle_pause_minutes * 60.0;
        self.fullscreen_busy = self.store.settings.pause_in_fullscreen && fullscreen_busy;
        if prev_fs != self.fullscreen_busy && self.store.settings.show_mini_bar {
            effects.push(SideEffect::SyncMiniBar);
        }

        // 合盖休眠 / 长时间挂起回来：这段时间不算久坐，超过阈值则直接开启新一轮
        if dt_secs > 30.0 {
            if let Some(s) = self.stand_start_ts {
                self.stand_start_ts = Some(s + dt_secs);
            }
            if self.phase == Phase::Standing && dt_secs >= 30.0 * 60.0 {
                effects.extend(self.auto_finish_standing_silently(now_ts, today));
                return effects;
            }
            if dt_secs >= reset_threshold {
                match self.phase {
                    Phase::Working => {
                        self.work_elapsed = 0.0;
                        self.sit_extra_minutes = 0.0;
                    }
                    Phase::Prompted => {
                        self.work_elapsed = 0.0;
                        self.sit_extra_minutes = 0.0;
                        self.clear_prompt_auto_dismiss();
                        self.phase = Phase::Working;
                        effects.push(SideEffect::HidePrompt);
                    }
                    Phase::Paused => {
                        self.work_elapsed = 0.0;
                        self.sit_extra_minutes = 0.0;
                        self.paused_remaining = self.work_target_secs();
                    }
                    Phase::Suspended => {
                        self.store.suspended_remaining = 0.0;
                        self.store.suspend_from_prompted = false;
                        self.store_dirty = true;
                    }
                    Phase::Idle | Phase::Standing => {}
                }
            }
            if self.phase == Phase::Suspended {
                if let Some(until) = self.store.suspend_until_ts {
                    if now_ts >= until {
                        effects.extend(self.resume_from_suspension(true, now_ts));
                    }
                }
            }
            return effects;
        }

        if self.phase == Phase::Suspended {
            if let Some(until) = self.store.suspend_until_ts {
                if now_ts < until {
                    return effects;
                }
            }
            effects.extend(self.resume_from_suspension(true, now_ts));
        }

        if self.away && idle_secs >= reset_threshold {
            match self.phase {
                Phase::Working if self.work_elapsed > 0.0 || self.sit_extra_minutes > 0.0 => {
                    self.work_elapsed = 0.0;
                    self.sit_extra_minutes = 0.0;
                }
                Phase::Prompted => {
                    self.work_elapsed = 0.0;
                    self.sit_extra_minutes = 0.0;
                    self.clear_prompt_auto_dismiss();
                    self.phase = Phase::Working;
                    effects.push(SideEffect::HidePrompt);
                }
                Phase::Standing if idle_secs >= reset_threshold.max(15.0 * 60.0) => {
                    if let Some(s) = self.stand_start_ts {
                        self.stand_start_ts = Some(s + dt_secs);
                    }
                    effects.extend(self.auto_finish_standing_silently(now_ts, today));
                    return effects;
                }
                _ => {}
            }
        }

        let day_key = format_day_key(today);
        match self.phase {
            Phase::Working => {
                if !self.away {
                    self.work_elapsed += dt_secs;
                    let rec = self.store.days.entry(day_key).or_default();
                    rec.sit_seconds += dt_secs;
                    self.store_dirty = true;
                    if self.work_elapsed >= self.work_target_secs() && !self.fullscreen_busy {
                        effects.extend(self.prompt_stand_up(now_ts));
                    }
                }
            }
            Phase::Prompted => {
                if !self.away {
                    self.work_elapsed += dt_secs;
                    let rec = self.store.days.entry(day_key).or_default();
                    rec.sit_seconds += dt_secs;
                    self.store_dirty = true;
                }
                if self.fullscreen_busy {
                    self.clear_prompt_auto_dismiss();
                    self.phase = Phase::Working;
                    effects.push(SideEffect::HidePrompt);
                } else if let Some(dismiss_at) = self.prompt_auto_dismiss_at {
                    if self.prompt_hovered {
                        if let Some(rem) = self.prompt_paused_remaining {
                            self.prompt_auto_dismiss_at = Some(now_ts + rem);
                        } else {
                            self.prompt_auto_dismiss_at = Some(dismiss_at + dt_secs);
                        }
                    } else if now_ts >= dismiss_at {
                        effects.extend(self.extend_sitting(5.0, true));
                    }
                }
            }
            Phase::Standing => {
                if self.away {
                    if let Some(s) = self.stand_start_ts {
                        self.stand_start_ts = Some(s + dt_secs);
                    }
                } else {
                    let stand_key = format_day_key(self.stand_start_day.unwrap_or(today));
                    let rec = self.store.days.entry(stand_key).or_default();
                    rec.stand_seconds += dt_secs;
                    self.store_dirty = true;
                    self.last_stand_tick_ts = Some(now_ts);
                    let elapsed = self.stood_secs(now_ts);
                    if !self.sit_prompted && elapsed >= self.stand_target_secs() {
                        if !self.fullscreen_busy {
                            self.sit_prompted = true;
                            effects.extend(self.prompt_sit_down(now_ts, elapsed));
                        }
                    } else if self.sit_prompted {
                        if self.fullscreen_busy && self.prompt_auto_dismiss_at.is_some() {
                            self.clear_prompt_auto_dismiss();
                            effects.push(SideEffect::HidePrompt);
                        } else if let Some(dismiss_at) = self.prompt_auto_dismiss_at {
                            if self.prompt_hovered {
                                if let Some(rem) = self.prompt_paused_remaining {
                                    self.prompt_auto_dismiss_at = Some(now_ts + rem);
                                } else {
                                    self.prompt_auto_dismiss_at = Some(dismiss_at + dt_secs);
                                }
                            } else if now_ts >= dismiss_at {
                                self.clear_prompt_auto_dismiss();
                                self.stand_nudge_at = Some(now_ts + 15.0 * 60.0);
                                effects.push(SideEffect::HidePrompt);
                            }
                        } else if let Some(nudge_at) = self.stand_nudge_at {
                            if now_ts >= nudge_at && !self.fullscreen_busy {
                                self.stand_nudge_at = None;
                                effects.extend(self.prompt_sit_down(now_ts, elapsed));
                            }
                        }
                    }
                }
            }
            Phase::Idle | Phase::Paused | Phase::Suspended => {}
        }

        effects
    }

    fn record_or_undo_standing(&mut self, stood: f64, now_ts: f64, today: NaiveDate) -> bool {
        let stat_key = format_day_key(self.stand_start_day.unwrap_or(today));
        if stood >= 15.0 {
            let sub_tick = if self.away {
                0.0
            } else {
                self.last_stand_tick_ts
                    .map(|t| (now_ts - t).clamp(0.0, 2.0))
                    .unwrap_or(0.0)
            };
            let rec = self.store.days.entry(stat_key).or_default();
            rec.stand_seconds += sub_tick;
            rec.stand_count += 1;
            if stood > rec.stand_max_seconds {
                rec.stand_max_seconds = stood;
            }
            rec.last_stand_ts = Some(now_ts as i64);
            self.store_dirty = true;
            true
        } else {
            if let Some(rec) = self.store.days.get_mut(&stat_key) {
                rec.rounds = rec.rounds.saturating_sub(1);
                rec.stand_seconds = (rec.stand_seconds - stood).max(0.0);
                self.store_dirty = true;
            }
            false
        }
    }

    fn auto_finish_standing_silently(
        &mut self,
        now_ts: f64,
        today: NaiveDate,
    ) -> Vec<SideEffect> {
        let stood = self.stood_secs(now_ts);
        self.record_or_undo_standing(stood, now_ts, today);
        let mut effects = self.begin_work();
        effects.push(SideEffect::Persist);
        effects
    }

    pub fn begin_work(&mut self) -> Vec<SideEffect> {
        let mut effects = vec![SideEffect::HidePrompt];
        if !self.store.onboarding_completed {
            self.store.onboarding_completed = true;
            self.store_dirty = true;
            effects.push(SideEffect::SyncMiniBar);
            effects.push(SideEffect::Persist);
        }
        self.phase = Phase::Working;
        self.work_elapsed = 0.0;
        self.sit_extra_minutes = 0.0;
        self.pre_stand_work_elapsed = None;
        self.pre_stand_sit_extra = 0.0;
        self.stand_start_ts = None;
        self.stand_start_day = None;
        self.last_stand_tick_ts = None;
        self.stand_extra_minutes = 0.0;
        self.sit_prompted = false;
        self.prompt_preview = false;
        self.clear_prompt_auto_dismiss();
        self.stand_nudge_at = None;
        effects
    }

    fn emit_corner_or_notification(
        &mut self,
        now_ts: f64,
        sound: SoundKind,
        notify_title: String,
        fallback_toast: ToastPayload,
    ) -> Vec<SideEffect> {
        let mut effects = vec![SideEffect::HidePrompt];
        if self.store.settings.play_sound {
            effects.push(SideEffect::PlaySound(sound));
        }
        if self.store.settings.show_overlay {
            self.prompt_preview = false;
            self.clear_prompt_auto_dismiss();
            self.prompt_auto_dismiss_at = Some(now_ts + PROMPT_AUTO_DISMISS_SECS);
            effects.push(SideEffect::ShowPrompt);
        } else if self.store.settings.use_notification {
            effects.push(SideEffect::SendNotificationOrToast {
                notify_title,
                fallback_toast,
            });
        } else {
            effects.push(SideEffect::ShowToast(fallback_toast));
        }
        effects
    }

    pub fn prompt_stand_up(&mut self, now_ts: f64) -> Vec<SideEffect> {
        self.phase = Phase::Prompted;
        self.prompt_preview = false;
        self.clear_prompt_auto_dismiss();
        let lang = self.store.settings.language;
        let sit = (self.work_elapsed / 60.0) as u32;
        let title = i18n::prompt_stand_up_title(lang);
        let body = i18n::prompt_stand_up_body(sit, lang);
        let fallback = ToastPayload {
            title: title.clone(),
            body,
            seconds: 8,
            variant: "primary".into(),
        };
        self.emit_corner_or_notification(now_ts, SoundKind::Chime, title, fallback)
    }

    pub fn extend_sitting(&mut self, minutes: f64, announce: bool) -> Vec<SideEffect> {
        if !matches!(self.phase, Phase::Working | Phase::Prompted | Phase::Paused)
            || !minutes.is_finite()
            || minutes <= 0.0
        {
            return Vec::new();
        }
        let clamped_mins = minutes.min(240.0);
        self.sit_extra_minutes += clamped_mins;
        if self.phase == Phase::Paused {
            self.paused_remaining += clamped_mins * 60.0;
        } else {
            self.phase = Phase::Working;
        }
        self.prompt_preview = false;
        self.clear_prompt_auto_dismiss();
        let mut effects = vec![SideEffect::HidePrompt];
        if announce {
            let lang = self.store.settings.language;
            effects.push(SideEffect::ShowToast(ToastPayload {
                title: i18n::extend_sitting_title(clamped_mins as u32, lang),
                body: i18n::extend_sitting_body(platform_shortcut(), self.shortcut_registered, lang),
                seconds: 3,
                variant: "muted".into(),
            }));
        }
        effects
    }

    pub fn start_standing(&mut self, now_ts: f64, today: NaiveDate) -> Vec<SideEffect> {
        if !matches!(self.phase, Phase::Working | Phase::Prompted | Phase::Paused) {
            return Vec::new();
        }
        self.pre_stand_work_elapsed = Some(self.work_elapsed);
        self.pre_stand_sit_extra = self.sit_extra_minutes;
        self.phase = Phase::Standing;
        self.stand_start_ts = Some(now_ts);
        self.stand_start_day = Some(today);
        self.last_stand_tick_ts = Some(now_ts);
        self.stand_extra_minutes = 0.0;
        self.sit_prompted = false;
        self.prompt_preview = false;
        self.clear_prompt_auto_dismiss();
        self.stand_nudge_at = None;

        let rec = self.store.days.entry(format_day_key(today)).or_default();
        rec.rounds += 1;
        self.store_dirty = true;

        let mut effects = vec![SideEffect::HidePrompt, SideEffect::Persist];
        if self.store.settings.play_sound {
            effects.push(SideEffect::PlaySound(SoundKind::Start));
        }
        let lang = self.store.settings.language;
        effects.push(SideEffect::ShowToast(ToastPayload {
            title: i18n::start_standing_title(lang),
            body: i18n::start_standing_body(
                platform_shortcut(),
                self.store.settings.show_mini_bar,
                self.shortcut_registered,
                lang,
            ),
            seconds: 3,
            variant: "primary".into(),
        }));
        effects
    }

    fn prompt_sit_down(&mut self, now_ts: f64, elapsed: f64) -> Vec<SideEffect> {
        let lang = self.store.settings.language;
        let minutes = (elapsed / 60.0) as u32;
        let notify_title = i18n::prompt_sit_down_notify_title(lang);
        let fallback = ToastPayload {
            title: i18n::prompt_sit_down_toast_title(lang),
            body: i18n::prompt_sit_down_body(
                minutes,
                platform_shortcut(),
                self.store.settings.show_mini_bar,
                self.shortcut_registered,
                lang,
            ),
            seconds: 8,
            variant: "primary".into(),
        };
        self.emit_corner_or_notification(now_ts, SoundKind::Confirm, notify_title, fallback)
    }

    pub fn confirm_sit_down(&mut self, now_ts: f64, today: NaiveDate) -> Vec<SideEffect> {
        if self.phase != Phase::Standing {
            return Vec::new();
        }
        let stood = self.stood_secs(now_ts);
        let lang = self.store.settings.language;

        if !self.record_or_undo_standing(stood, now_ts, today) {
            let restored_elapsed = self.pre_stand_work_elapsed.take().unwrap_or(0.0);
            let restored_extra = self.pre_stand_sit_extra;
            self.pre_stand_sit_extra = 0.0;

            let mut effects = self.begin_work();
            self.sit_extra_minutes = restored_extra;
            self.work_elapsed = restored_elapsed;
            if self.work_elapsed >= self.work_target_secs() {
                self.sit_extra_minutes += 5.0;
            }
            effects.push(SideEffect::Persist);
            effects.push(SideEffect::ShowToast(ToastPayload {
                title: i18n::stand_cancelled_title(lang),
                body: i18n::stand_cancelled_body(lang),
                seconds: 3,
                variant: "muted".into(),
            }));
            return effects;
        }

        self.pre_stand_work_elapsed = None;
        self.pre_stand_sit_extra = 0.0;

        let next = self.store.settings.work_minutes.round().max(1.0) as u32;

        let mut effects = vec![SideEffect::HidePrompt, SideEffect::Persist];
        if self.store.settings.play_sound {
            effects.push(SideEffect::PlaySound(SoundKind::Confirm));
        }
        effects.push(SideEffect::ShowToast(ToastPayload {
            title: i18n::confirm_sit_title(lang),
            body: i18n::confirm_sit_body(stood, next, lang),
            seconds: 4,
            variant: "success".into(),
        }));
        effects.extend(self.begin_work());
        effects
    }

    pub fn toggle_pause(&mut self) -> Vec<SideEffect> {
        match self.phase {
            Phase::Working => {
                self.paused_remaining = self.remaining_work();
                self.phase = Phase::Paused;
            }
            Phase::Paused => {
                self.work_elapsed = (self.work_target_secs() - self.paused_remaining).max(0.0);
                self.phase = Phase::Working;
            }
            _ => {}
        }
        Vec::new()
    }

    pub fn reset_sitting(&mut self) -> Vec<SideEffect> {
        if !matches!(self.phase, Phase::Working | Phase::Paused | Phase::Prompted) {
            return Vec::new();
        }
        self.work_elapsed = 0.0;
        self.sit_extra_minutes = 0.0;
        self.pre_stand_work_elapsed = None;
        self.pre_stand_sit_extra = 0.0;
        self.prompt_preview = false;
        self.clear_prompt_auto_dismiss();
        if self.phase == Phase::Paused {
            self.paused_remaining = self.work_target_secs();
        }
        let mut effects = Vec::new();
        if self.phase == Phase::Prompted {
            self.phase = Phase::Working;
            effects.push(SideEffect::HidePrompt);
        }
        let m = self.store.settings.work_minutes.round().max(1.0) as u32;
        let lang = self.store.settings.language;
        effects.push(SideEffect::ShowToast(ToastPayload {
            title: i18n::reset_sitting_title(lang),
            body: i18n::reset_sitting_body(m, lang),
            seconds: 3,
            variant: "muted".into(),
        }));
        effects
    }

    pub fn stand_more(&mut self, minutes: f64) -> Vec<SideEffect> {
        if self.phase != Phase::Standing || !minutes.is_finite() || minutes <= 0.0 {
            return Vec::new();
        }
        let clamped_mins = minutes.min(120.0);
        self.stand_extra_minutes += clamped_mins;
        self.sit_prompted = false;
        self.clear_prompt_auto_dismiss();
        self.stand_nudge_at = None;
        let lang = self.store.settings.language;
        vec![
            SideEffect::HidePrompt,
            SideEffect::ShowToast(ToastPayload {
                title: i18n::stand_more_title(clamped_mins as u32, lang),
                body: i18n::stand_more_body(lang),
                seconds: 3,
                variant: "primary".into(),
            }),
        ]
    }

    pub fn suspend(&mut self, minutes: f64, now_ts: f64, today: NaiveDate) -> Vec<SideEffect> {
        if !minutes.is_finite() || minutes <= 0.0 {
            return Vec::new();
        }
        let clamped_mins = minutes.min(24.0 * 60.0);
        self.store.suspend_from_prompted = self.phase == Phase::Prompted;
        match self.phase {
            Phase::Working => {
                self.store.suspended_remaining = self.remaining_work();
            }
            Phase::Paused => {
                self.store.suspended_remaining = self.paused_remaining;
            }
            Phase::Standing => {
                let stood = self.stood_secs(now_ts);
                if self.record_or_undo_standing(stood, now_ts, today) {
                    self.work_elapsed = 0.0;
                    self.sit_extra_minutes = 0.0;
                    self.store.suspended_remaining = 0.0;
                } else if let Some(prev_elapsed) = self.pre_stand_work_elapsed {
                    self.work_elapsed = prev_elapsed;
                    self.sit_extra_minutes = self.pre_stand_sit_extra;
                    self.store.suspended_remaining = self.remaining_work();
                } else {
                    self.store.suspended_remaining = 0.0;
                }
                self.pre_stand_work_elapsed = None;
                self.pre_stand_sit_extra = 0.0;
                self.stand_start_ts = None;
                self.stand_start_day = None;
                self.last_stand_tick_ts = None;
                self.stand_extra_minutes = 0.0;
                self.sit_prompted = false;
                self.stand_nudge_at = None;
            }
            Phase::Prompted | Phase::Idle | Phase::Suspended => {}
        }
        self.prompt_preview = false;
        self.clear_prompt_auto_dismiss();
        self.store.suspend_until_ts = Some(now_ts + clamped_mins * 60.0);
        self.store_dirty = true;
        self.phase = Phase::Suspended;
        vec![SideEffect::HidePrompt, SideEffect::Persist]
    }

    pub fn suspend_until_tomorrow(&mut self, now_local: DateTime<Local>) -> Vec<SideEffect> {
        let local_date = now_local.date_naive();
        let eight_am = NaiveTime::from_hms_opt(8, 0, 0).unwrap();
        let target_date = if now_local.time() < eight_am {
            local_date
        } else {
            local_date + Duration::days(1)
        };
        let naive = target_date.and_time(eight_am);
        let target_ts = Local
            .from_local_datetime(&naive)
            .earliest()
            .map(|dt| dt.timestamp() as f64)
            .unwrap_or_else(|| now_local.timestamp() as f64 + 8.0 * 3600.0);
        let now_ts = now_local.timestamp() as f64;
        let minutes = ((target_ts - now_ts) / 60.0).max(1.0);
        self.suspend(minutes, now_ts, local_date)
    }

    pub fn extend_suspend(&mut self, minutes: f64) -> Vec<SideEffect> {
        if !minutes.is_finite() || minutes <= 0.0 {
            return Vec::new();
        }
        if let Some(until) = self.store.suspend_until_ts {
            self.store.suspend_until_ts = Some(until + minutes.min(24.0 * 60.0) * 60.0);
            self.store_dirty = true;
            return vec![SideEffect::Persist];
        }
        Vec::new()
    }

    pub fn resume_from_suspension(&mut self, announce: bool, now_ts: f64) -> Vec<SideEffect> {
        let saved_left = self.store.suspended_remaining;
        self.store.suspended_remaining = 0.0;
        self.store.suspend_until_ts = None;
        self.store_dirty = true;

        if self.phase == Phase::Suspended {
            if self.store.suspend_from_prompted {
                self.store.suspend_from_prompted = false;
                if self.fullscreen_busy {
                    self.phase = Phase::Working;
                    self.work_elapsed = self.work_elapsed.max(self.work_target_secs());
                    return vec![SideEffect::Persist];
                }
                let mut effects = self.prompt_stand_up(now_ts);
                effects.push(SideEffect::Persist);
                return effects;
            }
            self.phase = Phase::Working;
            let target = self.work_target_secs();
            let left = if saved_left > 5.0 {
                saved_left.min(target)
            } else {
                target
            };
            self.work_elapsed = (target - left).max(0.0);
        }

        let mut effects = vec![SideEffect::Persist];
        if announce && !self.fullscreen_busy {
            let m = self.store.settings.work_minutes.round().max(1.0) as u32;
            let lang = self.store.settings.language;
            effects.push(SideEffect::ShowToast(ToastPayload {
                title: i18n::resumed_title(lang),
                body: i18n::resumed_body(m, lang),
                seconds: 3,
                variant: "muted".into(),
            }));
        }
        effects
    }

    pub fn handle_shortcut(&mut self, now_ts: f64, today: NaiveDate) -> Vec<SideEffect> {
        match self.phase {
            Phase::Working | Phase::Prompted | Phase::Paused => self.start_standing(now_ts, today),
            Phase::Standing => self.confirm_sit_down(now_ts, today),
            Phase::Idle | Phase::Suspended => vec![SideEffect::Beep],
        }
    }

    pub fn toggle_stand_sit(&mut self, now_ts: f64, today: NaiveDate) -> Vec<SideEffect> {
        match self.phase {
            Phase::Working | Phase::Prompted | Phase::Paused => self.start_standing(now_ts, today),
            Phase::Standing => self.confirm_sit_down(now_ts, today),
            Phase::Idle | Phase::Suspended => Vec::new(),
        }
    }

    pub fn set_use_custom_pet(&mut self, enabled: bool) -> Vec<SideEffect> {
        if self.store.settings.use_custom_pet == enabled {
            return Vec::new();
        }
        self.store.settings.use_custom_pet = enabled;
        self.store_dirty = true;
        vec![SideEffect::Persist]
    }

    pub fn update_settings(&mut self, next: SettingsData, now_ts: f64) -> Vec<SideEffect> {
        let prev_mini_bar = self.store.settings.show_mini_bar;
        let prev_edge_auto_hide = self.store.settings.pet_edge_auto_hide;
        let prev_fs = self.fullscreen_busy;
        let prev_theme = self.store.settings.theme;
        let prev_lang = self.store.settings.language;
        let prev = &self.store.settings;
        self.store.settings = SettingsData {
            work_minutes: sanitize_f64(next.work_minutes, prev.work_minutes, 10.0, 180.0),
            stand_minutes: sanitize_f64(next.stand_minutes, prev.stand_minutes, 1.0, 30.0),
            idle_pause_minutes: sanitize_f64(
                next.idle_pause_minutes,
                prev.idle_pause_minutes,
                1.0,
                15.0,
            ),
            show_overlay: next.show_overlay,
            pause_in_fullscreen: next.pause_in_fullscreen,
            play_sound: next.play_sound,
            show_mini_bar: next.show_mini_bar,
            pet_edge_auto_hide: next.pet_edge_auto_hide,
            pet_timer_display: next.pet_timer_display,
            pet_preset: sanitize_pet_preset(&next.pet_preset),
            use_custom_pet: next.use_custom_pet,
            use_notification: next.use_notification,
            theme: next.theme,
            language: next.language,
        };
        self.store_dirty = true;

        if !self.store.settings.pause_in_fullscreen {
            self.fullscreen_busy = false;
        }

        let mut effects = vec![SideEffect::Persist];
        if prev_mini_bar != self.store.settings.show_mini_bar
            || prev_edge_auto_hide != self.store.settings.pet_edge_auto_hide
            || (prev_fs != self.fullscreen_busy && self.store.settings.show_mini_bar)
        {
            effects.push(SideEffect::SyncMiniBar);
        }
        if prev_theme != self.store.settings.theme {
            effects.push(SideEffect::SyncTheme(self.store.settings.theme));
        }
        if prev_lang != self.store.settings.language {
            effects.push(SideEffect::SyncLanguage(self.store.settings.language));
        }

        match self.phase {
            Phase::Working => {
                if self.work_elapsed >= self.work_target_secs() && !self.fullscreen_busy {
                    effects.extend(self.prompt_stand_up(now_ts));
                }
            }
            Phase::Paused => {
                self.paused_remaining = self.remaining_work();
            }
            Phase::Prompted => {
                if self.work_elapsed < self.work_target_secs() {
                    self.phase = Phase::Working;
                    self.clear_prompt_auto_dismiss();
                    effects.push(SideEffect::HidePrompt);
                }
            }
            Phase::Standing => {
                let stood = self.stood_secs(now_ts);
                if self.sit_prompted && stood < self.stand_target_secs() {
                    self.sit_prompted = false;
                    self.stand_nudge_at = None;
                    if self.prompt_auto_dismiss_at.is_some() {
                        self.clear_prompt_auto_dismiss();
                        effects.push(SideEffect::HidePrompt);
                    }
                }
                if !self.sit_prompted && stood >= self.stand_target_secs() && !self.fullscreen_busy
                {
                    self.sit_prompted = true;
                    effects.extend(self.prompt_sit_down(now_ts, stood));
                }
            }
            Phase::Idle | Phase::Suspended => {}
        }

        effects
    }

    pub fn reset_recommended_settings(&mut self, now_ts: f64) -> Vec<SideEffect> {
        let mut recommended = SettingsData::default();
        recommended.language = self.store.settings.language;
        recommended.theme = self.store.settings.theme;
        recommended.pet_preset = self.store.settings.pet_preset.clone();
        recommended.use_custom_pet = self.store.settings.use_custom_pet;
        self.update_settings(recommended, now_ts)
    }

    pub fn toggle_mini_bar(&mut self) -> Vec<SideEffect> {
        self.store.settings.show_mini_bar = !self.store.settings.show_mini_bar;
        self.store_dirty = true;
        vec![SideEffect::SyncMiniBar, SideEffect::Persist]
    }

    pub fn set_pet_timer_display(&mut self, next: PetTimerDisplay) -> Vec<SideEffect> {
        if self.store.settings.pet_timer_display == next {
            return Vec::new();
        }
        self.store.settings.pet_timer_display = next;
        self.store_dirty = true;
        vec![SideEffect::Persist]
    }

    pub fn set_theme(&mut self, next: ThemeMode) -> Vec<SideEffect> {
        if self.store.settings.theme == next {
            return Vec::new();
        }
        self.store.settings.theme = next;
        self.store_dirty = true;
        vec![SideEffect::SyncTheme(next), SideEffect::Persist]
    }

    pub fn complete_onboarding(&mut self) -> Vec<SideEffect> {
        let first_time = !self.store.onboarding_completed;
        self.store.onboarding_completed = true;
        if first_time {
            self.store_dirty = true;
        }
        self.prompt_preview = false;
        let mut effects = vec![SideEffect::HidePrompt];
        if self.phase == Phase::Idle {
            effects.extend(self.begin_work());
        }
        if first_time {
            effects.push(SideEffect::SyncMiniBar);
            effects.push(SideEffect::Persist);
        }
        effects
    }

    /// 预览提醒效果，不污染真实计时状态与统计数据
    pub fn trigger_test_prompt(&mut self) -> Vec<SideEffect> {
        let mut effects = Vec::new();
        if self.store.settings.play_sound {
            effects.push(SideEffect::PlaySound(SoundKind::Chime));
        }

        let lang = self.store.settings.language;
        if self.store.settings.show_overlay {
            if self.phase != Phase::Prompted {
                self.prompt_preview = true;
            }
            effects.push(SideEffect::ShowPrompt);
        } else {
            let title = i18n::preview_prompt_title(lang);
            let body = i18n::preview_prompt_body(lang);
            let fallback = ToastPayload {
                title: title.clone(),
                body,
                seconds: 6,
                variant: "primary".into(),
            };
            if self.store.settings.use_notification {
                effects.push(SideEffect::SendNotificationOrToast {
                    notify_title: title,
                    fallback_toast: fallback,
                });
            } else {
                effects.push(SideEffect::ShowToast(fallback));
            }
        }
        effects
    }

    pub fn dismiss_prompt_card(&mut self, now_ts: f64) -> Vec<SideEffect> {
        if self.prompt_preview {
            self.prompt_preview = false;
            self.prompt_hovered = false;
            return vec![SideEffect::HidePrompt];
        }
        if self.phase == Phase::Prompted {
            return self.extend_sitting(5.0, true);
        }
        if self.phase == Phase::Standing {
            self.clear_prompt_auto_dismiss();
            self.stand_nudge_at = Some(now_ts + 15.0 * 60.0);
            return vec![SideEffect::HidePrompt];
        }
        self.prompt_hovered = false;
        vec![SideEffect::HidePrompt]
    }

    pub fn snapshot(&self, now_ts: f64, today: NaiveDate) -> UiSnapshot {
        let stood = self.stood_secs(now_ts);
        let suspend_rem = self.suspend_remaining_secs(now_ts);
        let overtime = (self.work_elapsed - self.work_target_secs()).max(0.0);

        let today_key = format_day_key(today);
        let today_dto = day_stat_from_record(today, today, self.store.days.get(&today_key));
        let recent_7 = recent_days(&self.store, today, 7);
        let (week_rounds, week_stand_minutes) = last_n_days_summary(&self.store, today, 7);
        let (total_rounds, total_stand_minutes) = total_stats(&self.store);
        let active_days_30 = active_days_last(&self.store, today, 30);

        let suspend_clock = format_clock(suspend_rem);
        let suspend_text =
            i18n::format_suspend_duration(suspend_rem, &suspend_clock, self.store.settings.language);

        let prompt_auto_dismiss_ratio = if self.prompt_preview {
            None
        } else {
            self.prompt_auto_dismiss_at.map(|dismiss_at| {
                let rem = if self.prompt_hovered {
                    self.prompt_paused_remaining
                        .unwrap_or_else(|| (dismiss_at - now_ts).max(0.0))
                } else {
                    (dismiss_at - now_ts).max(0.0)
                };
                (rem / PROMPT_AUTO_DISMISS_SECS).clamp(0.0, 1.0)
            })
        };

        UiSnapshot {
            phase: self.phase,
            away: self.away,
            sit_prompted: self.sit_prompted,
            prompt_preview: self.prompt_preview,
            prompt_hovered: self.prompt_hovered,
            prompt_auto_dismiss_ratio,
            onboarding_completed: self.store.onboarding_completed,
            fullscreen_busy: self.fullscreen_busy,
            shortcut_registered: self.shortcut_registered,
            work_elapsed_secs: self.work_elapsed,
            work_target_secs: self.work_target_secs(),
            stood_secs: stood,
            stand_target_secs: self.stand_target_secs(),
            suspend_remaining_secs: suspend_rem,
            work_clock: format_clock(self.work_elapsed),
            overtime_clock: format_clock(overtime),
            stand_clock: format_clock(stood),
            suspend_text,
            shortcut_label: platform_shortcut().into(),
            platform: platform_name().into(),
            launch_at_login: self.launch_at_login,
            settings: self.store.settings.clone(),
            today: today_dto,
            recent_7_days: recent_7,
            week_rounds,
            week_stand_minutes,
            total_rounds,
            total_stand_minutes,
            active_days_30,
        }
    }
}

pub fn format_clock(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{:02}:{:02}", s / 60, s % 60)
}

fn platform_shortcut() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌃⌥S"
    } else {
        "Ctrl+Alt+S"
    }
}

fn platform_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "other"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_date() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 16).unwrap()
    }

    fn new_engine(now: f64) -> AppEngine {
        let mut store = PersistedStore::default();
        store.onboarding_completed = true;
        AppEngine::new(store, now)
    }

    #[test]
    fn working_transitions_to_prompted_and_auto_extends_after_90s() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.work_minutes = 10.0;

        let mut t = 1000.0;
        for _ in 0..20 {
            t += 29.95;
            engine.tick(t, 29.95, 0.0, false, test_date());
        }
        assert_eq!(engine.phase, Phase::Working);

        t += 5.0;
        let fx = engine.tick(t, 5.0, 0.0, false, test_date());
        assert_eq!(engine.phase, Phase::Prompted);
        assert!(fx.contains(&SideEffect::ShowPrompt));

        let sit_before = engine.work_elapsed;
        for _ in 0..3 {
            t += 25.0;
            engine.tick(t, 25.0, 0.0, false, test_date());
        }
        assert!(engine.work_elapsed > sit_before + 70.0);
        assert_eq!(engine.phase, Phase::Prompted);

        t += 20.0;
        let fx2 = engine.tick(t, 20.0, 0.0, false, test_date());
        assert_eq!(engine.phase, Phase::Working);
        assert_eq!(engine.sit_extra_minutes, 5.0);
        assert!(fx2.contains(&SideEffect::HidePrompt));
    }

    #[test]
    fn away_freezes_sitting_and_sleep_skips_duration() {
        let mut engine = new_engine(1000.0);

        engine.tick(1005.0, 5.0, 300.0, false, test_date());
        assert!(engine.away);
        assert_eq!(engine.work_elapsed, 0.0);

        engine.start_standing(1005.0, test_date());
        assert_eq!(engine.phase, Phase::Standing);
        engine.tick(1605.0, 600.0, 0.0, false, test_date());

        assert!((engine.stood_secs(1605.0) - 0.0).abs() < 0.001);
        let rec = &engine.store.days["2026-12-16"];
        assert_eq!(rec.rounds, 1);
        assert_eq!(rec.stand_seconds, 0.0);
    }

    #[test]
    fn standing_prompts_sit_down_and_records_stats() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.stand_minutes = 1.0;

        engine.start_standing(1000.0, test_date());
        assert_eq!(engine.phase, Phase::Standing);
        assert!(!engine.sit_prompted);

        engine.tick(1025.0, 25.0, 0.0, false, test_date());
        engine.tick(1050.0, 25.0, 0.0, false, test_date());
        let fx = engine.tick(1065.0, 15.0, 0.0, false, test_date());
        assert!(engine.sit_prompted);
        assert!(fx.contains(&SideEffect::ShowPrompt));

        engine.tick(1070.0, 5.0, 0.0, false, test_date());
        let fx_sit = engine.confirm_sit_down(1070.0, test_date());
        assert_eq!(engine.phase, Phase::Working);
        assert_eq!(engine.work_elapsed, 0.0);
        assert!(fx_sit.contains(&SideEffect::Persist));

        let rec = &engine.store.days["2026-12-16"];
        assert_eq!(rec.rounds, 1);
        assert_eq!(rec.stand_count, 1);
        assert!((rec.stand_max_seconds - 70.0).abs() < 0.01);
        assert!((rec.stand_seconds - 70.0).abs() < 0.01);
    }

    #[test]
    fn suspension_persists_across_restart_and_resumes_remaining() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.work_minutes = 50.0;
        engine.work_elapsed = 20.0 * 60.0;

        engine.suspend(30.0, 1000.0, test_date());
        assert_eq!(engine.phase, Phase::Suspended);

        let restarted = AppEngine::new(engine.store.clone(), 1600.0);
        assert_eq!(restarted.phase, Phase::Suspended);

        let mut resumed = restarted;
        let fx = resumed.tick(2800.5, 0.5, 0.0, false, test_date());
        assert_eq!(resumed.phase, Phase::Working);
        assert!((resumed.work_elapsed - 20.0 * 60.0).abs() < 1.0);
        assert!(fx.iter().any(|e| matches!(e, SideEffect::ShowToast(_))));
    }

    #[test]
    fn settings_update_applies_immediately() {
        let mut engine = new_engine(1000.0);
        engine.work_elapsed = 15.0 * 60.0;

        let mut next = engine.store.settings.clone();
        next.work_minutes = 10.0;
        let fx = engine.update_settings(next, 1000.0);
        assert_eq!(engine.phase, Phase::Prompted);
        assert!(fx.contains(&SideEffect::ShowPrompt));

        let mut next2 = engine.store.settings.clone();
        next2.work_minutes = 25.0;
        let fx2 = engine.update_settings(next2, 1010.0);
        assert_eq!(engine.phase, Phase::Working);
        assert!(fx2.contains(&SideEffect::HidePrompt));
    }

    #[test]
    fn stats_aggregation_handles_7_and_30_days() {
        let mut engine = new_engine(1000.0);
        let today = test_date();
        for offset in 0..10 {
            let d = today - Duration::days(offset);
            engine.store.days.insert(
                format_day_key(d),
                crate::model::DailyRecord {
                    rounds: 2,
                    stand_seconds: 600.0,
                    sit_seconds: 3000.0,
                    stand_max_seconds: 360.0,
                    stand_count: 2,
                    last_stand_ts: Some(1000),
                },
            );
        }
        let snap = engine.snapshot(1000.0, today);
        assert_eq!(snap.recent_7_days.len(), 7);
        assert_eq!(snap.week_rounds, 14);
        assert_eq!(snap.week_stand_minutes, 70);
        assert_eq!(snap.total_rounds, 20);
        assert_eq!(snap.total_stand_minutes, 100);
        assert_eq!(snap.active_days_30, 10);
        assert_eq!(snap.today.stand_ratio_percent, Some(17));
    }

    #[test]
    fn theme_system_mode_and_set_theme() {
        let mut engine = new_engine(1000.0);
        assert_eq!(engine.store.settings.theme, ThemeMode::System);

        let fx = engine.set_theme(ThemeMode::Dark);
        assert_eq!(engine.store.settings.theme, ThemeMode::Dark);
        assert_eq!(
            fx,
            vec![SideEffect::SyncTheme(ThemeMode::Dark), SideEffect::Persist]
        );

        let fx2 = engine.set_theme(ThemeMode::Light);
        assert_eq!(engine.store.settings.theme, ThemeMode::Light);
        assert_eq!(
            fx2,
            vec![SideEffect::SyncTheme(ThemeMode::Light), SideEffect::Persist]
        );

        // No-op when setting same theme
        assert!(engine.set_theme(ThemeMode::Light).is_empty());

        let mut next = engine.store.settings.clone();
        next.theme = ThemeMode::System;
        let fx4 = engine.update_settings(next, 1000.0);
        assert_eq!(engine.store.settings.theme, ThemeMode::System);
        assert!(fx4.contains(&SideEffect::SyncTheme(ThemeMode::System)));
        assert!(fx4.contains(&SideEffect::Persist));
    }

    #[test]
    fn test_prompt_preview_does_not_mutate_timer_or_stats() {
        let mut engine = new_engine(1000.0);
        engine.work_elapsed = 320.0;

        let fx = engine.trigger_test_prompt();
        assert_eq!(engine.phase, Phase::Working);
        assert!(engine.prompt_preview);
        assert_eq!(engine.work_elapsed, 320.0);
        assert!(fx.contains(&SideEffect::ShowPrompt));

        let fx2 = engine.dismiss_prompt_card(1010.0);
        assert!(!engine.prompt_preview);
        assert_eq!(engine.phase, Phase::Working);
        assert_eq!(engine.sit_extra_minutes, 0.0);
        assert_eq!(fx2, vec![SideEffect::HidePrompt]);
    }

    #[test]
    fn language_update_and_english_copy() {
        let mut engine = new_engine(1000.0);
        assert_eq!(engine.store.settings.language, Language::Zh);

        let mut next = engine.store.settings.clone();
        next.language = Language::En;
        let fx = engine.update_settings(next, 1000.0);
        assert_eq!(engine.store.settings.language, Language::En);
        assert!(fx.contains(&SideEffect::SyncLanguage(Language::En)));
        assert!(fx.contains(&SideEffect::Persist));

        let fx_stand = engine.start_standing(1000.0, test_date());
        let toast = fx_stand
            .iter()
            .find_map(|e| match e {
                SideEffect::ShowToast(t) => Some(t),
                _ => None,
            })
            .unwrap();
        assert_eq!(toast.title, "Standing timer started");
    }

    #[test]
    fn first_launch_starts_idle_until_onboarding_completes() {
        let engine_idle = AppEngine::new(PersistedStore::default(), 1000.0);
        assert_eq!(engine_idle.phase, Phase::Idle);
        assert!(!engine_idle.store.onboarding_completed);

        let mut engine = engine_idle;
        let fx = engine.complete_onboarding();
        assert!(engine.store.onboarding_completed);
        assert_eq!(engine.phase, Phase::Working);
        assert!(fx.contains(&SideEffect::SyncMiniBar));
        assert!(fx.contains(&SideEffect::Persist));
    }

    #[test]
    fn reopening_onboarding_does_not_reset_active_timer() {
        let mut engine = new_engine(1000.0);
        engine.work_elapsed = 450.0;
        let fx = engine.complete_onboarding();
        assert_eq!(engine.phase, Phase::Working);
        assert_eq!(engine.work_elapsed, 450.0);
        assert!(!fx.contains(&SideEffect::SyncMiniBar));
    }

    #[test]
    fn short_stand_formats_seconds() {
        let mut engine = new_engine(1000.0);
        engine.start_standing(1000.0, test_date());
        let fx = engine.confirm_sit_down(1042.0, test_date());
        let toast = fx
            .iter()
            .find_map(|e| match e {
                SideEffect::ShowToast(t) => Some(t),
                _ => None,
            })
            .unwrap();
        assert!(toast.body.contains("42 秒"));
    }

    #[test]
    fn rounding_consistency_between_today_week_and_total() {
        let mut engine = new_engine(1000.0);
        let today = test_date();
        engine.store.days.insert(
            format_day_key(today),
            crate::model::DailyRecord {
                rounds: 1,
                stand_seconds: 155.0,
                sit_seconds: 840.0,
                stand_max_seconds: 155.0,
                stand_count: 1,
                last_stand_ts: Some(1000),
            },
        );
        let snap = engine.snapshot(1000.0, today);
        assert_eq!(snap.today.stand_minutes, 3);
        assert_eq!(snap.week_stand_minutes, 3);
        assert_eq!(snap.total_stand_minutes, 3);
    }

    #[test]
    fn long_away_auto_resets_sitting_round() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.stand_minutes = 10.0;
        engine.store.settings.idle_pause_minutes = 2.0;
        engine.work_elapsed = 42.0 * 60.0;
        engine.sit_extra_minutes = 5.0;

        // 3 minutes away: freezes progress, does not reset
        engine.tick(1005.0, 5.0, 180.0, false, test_date());
        assert!(engine.away);
        assert_eq!(engine.work_elapsed, 42.0 * 60.0);
        assert_eq!(engine.sit_extra_minutes, 5.0);

        // 10+ minutes away: counts as a real break and starts a fresh round
        engine.tick(1010.0, 5.0, 600.0, false, test_date());
        assert!(engine.away);
        assert_eq!(engine.phase, Phase::Working);
        assert_eq!(engine.work_elapsed, 0.0);
        assert_eq!(engine.sit_extra_minutes, 0.0);
    }

    #[test]
    fn long_sleep_auto_resets_sitting_and_stale_prompt() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.stand_minutes = 10.0;
        engine.work_elapsed = 50.0 * 60.0;
        engine.prompt_stand_up(1000.0);
        assert_eq!(engine.phase, Phase::Prompted);

        let fx = engine.tick(1900.0, 900.0, 0.0, false, test_date());
        assert_eq!(engine.phase, Phase::Working);
        assert_eq!(engine.work_elapsed, 0.0);
        assert_eq!(engine.sit_extra_minutes, 0.0);
        assert!(engine.prompt_auto_dismiss_at.is_none());
        assert!(fx.contains(&SideEffect::HidePrompt));
    }

    #[test]
    fn accidental_short_stand_restores_sitting_progress_and_stats() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.work_minutes = 50.0;
        engine.work_elapsed = 50.0 * 60.0;

        engine.start_standing(1000.0, test_date());
        engine.tick(1008.0, 8.0, 0.0, false, test_date());
        assert_eq!(engine.store.days["2026-12-16"].rounds, 1);

        let fx = engine.confirm_sit_down(1008.0, test_date());
        assert_eq!(engine.phase, Phase::Working);
        assert_eq!(engine.work_elapsed, 50.0 * 60.0);
        // Should add a 5-min buffer since work_elapsed >= 50 min, avoiding instant re-nag
        assert_eq!(engine.sit_extra_minutes, 5.0);
        assert!(engine.remaining_work() > 290.0);

        let rec = &engine.store.days["2026-12-16"];
        assert_eq!(rec.rounds, 0);
        assert_eq!(rec.stand_count, 0);
        assert!((rec.stand_seconds - 0.0).abs() < 0.001);
        assert!(!fx.contains(&SideEffect::PlaySound(SoundKind::Confirm)));
    }

    #[test]
    fn deferred_target_reflected_in_status_lines() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.work_minutes = 50.0;
        engine.extend_sitting(5.0, false);

        let snap = engine.snapshot(1000.0, test_date());
        let compact = i18n::status_line_compact(&snap);
        let bucket = i18n::status_line_minute_bucket(&snap);
        assert!(compact.contains("55"));
        assert!(bucket.contains("55"));
    }

    #[test]
    fn test_prompt_preview_does_not_mask_live_prompt() {
        let mut engine = new_engine(1000.0);
        engine.work_elapsed = 50.0 * 60.0;
        engine.prompt_stand_up(1000.0);
        assert_eq!(engine.phase, Phase::Prompted);
        assert!(!engine.prompt_preview);

        let fx = engine.trigger_test_prompt();
        assert!(!engine.prompt_preview);
        assert!(fx.contains(&SideEffect::ShowPrompt));
    }

    #[test]
    fn standing_away_freezes_and_long_away_auto_finishes() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.stand_minutes = 10.0;
        engine.store.settings.idle_pause_minutes = 2.0;

        engine.start_standing(1000.0, test_date());
        engine.tick(1060.0, 20.0, 0.0, false, test_date());
        assert!((engine.stood_secs(1060.0) - 60.0).abs() < 0.01);

        // Short away (3m): freezes stood duration & stops accumulating stand_seconds
        engine.tick(1065.0, 5.0, 180.0, false, test_date());
        assert!(engine.away);
        assert!((engine.stood_secs(1065.0) - 60.0).abs() < 0.01);

        // Long away (>= 15m): silently closes the standing round & starts clean sitting round
        let fx = engine.tick(1070.0, 5.0, 900.0, false, test_date());
        assert_eq!(engine.phase, Phase::Working);
        assert_eq!(engine.work_elapsed, 0.0);
        assert!(fx.contains(&SideEffect::HidePrompt));
        assert!(fx.contains(&SideEffect::Persist));
        assert!(!fx.iter().any(|e| matches!(e, SideEffect::ShowToast(_))));

        let rec = &engine.store.days["2026-12-16"];
        assert_eq!(rec.rounds, 1);
        assert_eq!(rec.stand_count, 1);
        assert!((rec.stand_max_seconds - 60.0).abs() < 0.01);
    }

    #[test]
    fn standing_goal_shows_corner_card_and_re_nudges_if_forgotten() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.stand_minutes = 1.0;

        engine.start_standing(1000.0, test_date());
        let fx = engine.tick(1061.0, 1.0, 0.0, false, test_date());
        assert!(engine.sit_prompted);
        assert!(fx.contains(&SideEffect::ShowPrompt));
        assert!(fx.contains(&SideEffect::PlaySound(SoundKind::Confirm)));

        // Auto-hides at 90s and schedules 15m follow-up nudge
        let fx_hide = engine.tick(1152.0, 1.0, 0.0, false, test_date());
        assert!(fx_hide.contains(&SideEffect::HidePrompt));
        assert!(engine.stand_nudge_at.is_some());

        // Advance right past 15m follow-up without user clicking Sit down
        let nudge_t = 1152.0 + 15.0 * 60.0;
        let fx_nudge = engine.tick(nudge_t, 1.0, 0.0, false, test_date());
        assert!(fx_nudge.contains(&SideEffect::ShowPrompt));
        assert!(engine.stand_nudge_at.is_none());
    }

    #[test]
    fn fullscreen_defers_prompts_and_triggers_after_exit() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.work_minutes = 10.0;
        engine.work_elapsed = 9.0 * 60.0 + 55.0;

        // Reaching target during fullscreen keeps counting silently without showing prompt
        let fx_fs = engine.tick(1010.0, 10.0, 0.0, true, test_date());
        assert_eq!(engine.phase, Phase::Working);
        assert!(engine.fullscreen_busy);
        assert!(!fx_fs.contains(&SideEffect::ShowPrompt));

        // Exiting fullscreen immediately pops the deferred reminder
        let fx_exit = engine.tick(1011.0, 1.0, 0.0, false, test_date());
        assert_eq!(engine.phase, Phase::Prompted);
        assert!(!engine.fullscreen_busy);
        assert!(fx_exit.contains(&SideEffect::ShowPrompt));
    }

    #[test]
    fn fullscreen_interrupts_and_hides_visible_prompt() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.work_minutes = 10.0;
        engine.work_elapsed = 10.0 * 60.0;
        engine.prompt_stand_up(1000.0);
        assert_eq!(engine.phase, Phase::Prompted);

        let fx = engine.tick(1005.0, 5.0, 0.0, true, test_date());
        assert_eq!(engine.phase, Phase::Working);
        assert!(fx.contains(&SideEffect::HidePrompt));

        let fx_after = engine.tick(1006.0, 1.0, 0.0, false, test_date());
        assert_eq!(engine.phase, Phase::Prompted);
        assert!(fx_after.contains(&SideEffect::ShowPrompt));
    }

    #[test]
    fn fullscreen_syncs_pet_visibility_on_enter_and_exit() {
        let mut engine = new_engine(1000.0);
        assert!(engine.store.settings.show_mini_bar);
        assert!(engine.store.settings.pause_in_fullscreen);

        let fx_enter = engine.tick(1002.0, 2.0, 0.0, true, test_date());
        assert!(engine.fullscreen_busy);
        assert!(fx_enter.contains(&SideEffect::SyncMiniBar));

        // Staying in fullscreen does not spam SyncMiniBar
        let fx_stay = engine.tick(1004.0, 2.0, 0.0, true, test_date());
        assert!(!fx_stay.contains(&SideEffect::SyncMiniBar));

        let fx_exit = engine.tick(1006.0, 2.0, 0.0, false, test_date());
        assert!(!engine.fullscreen_busy);
        assert!(fx_exit.contains(&SideEffect::SyncMiniBar));
    }

    #[test]
    fn pet_edge_auto_hide_setting_persists_and_syncs() {
        let mut engine = new_engine(1000.0);
        assert!(engine.store.settings.pet_edge_auto_hide);

        let mut next = engine.store.settings.clone();
        next.pet_edge_auto_hide = false;
        let fx = engine.update_settings(next, 1000.0);
        assert!(!engine.store.settings.pet_edge_auto_hide);
        assert!(fx.contains(&SideEffect::SyncMiniBar));
        assert!(fx.contains(&SideEffect::Persist));
    }

    #[test]
    fn sleep_wake_with_input_clears_away_immediately() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.idle_pause_minutes = 2.0;
        engine.work_elapsed = 300.0;

        engine.tick(1001.0, 1.0, 150.0, false, test_date());
        assert!(engine.away);

        // Sleep / suspension gap (>30s) followed by active input clears away immediately
        engine.tick(1046.0, 45.0, 0.2, false, test_date());
        assert!(!engine.away);
    }

    #[test]
    fn hover_pauses_prompt_auto_dismiss_for_stand_and_sit_prompts() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.work_minutes = 10.0;
        engine.work_elapsed = 10.0 * 60.0;

        engine.prompt_stand_up(1000.0);
        assert_eq!(engine.phase, Phase::Prompted);
        assert!(!engine.prompt_hovered);

        // Advance 45s -> half remaining
        engine.tick(1045.0, 20.0, 0.0, false, test_date());
        let snap_mid = engine.snapshot(1045.0, test_date());
        assert!((snap_mid.prompt_auto_dismiss_ratio.unwrap() - 0.5).abs() < 0.02);

        // Hover pauses countdown even well past original 1090.0 deadline
        engine.set_prompt_hovered(true, 1045.0);
        let mut t = 1045.0;
        for _ in 0..6 {
            t += 20.0;
            engine.tick(t, 20.0, 0.0, false, test_date());
        }
        assert_eq!(engine.phase, Phase::Prompted);
        let snap_hovered = engine.snapshot(t, test_date());
        assert!(snap_hovered.prompt_hovered);
        assert!((snap_hovered.prompt_auto_dismiss_ratio.unwrap() - 0.5).abs() < 0.02);

        // Unhover resumes remaining 45s
        engine.set_prompt_hovered(false, t);
        engine.tick(t + 20.0, 20.0, 0.0, false, test_date());
        engine.tick(t + 40.0, 20.0, 0.0, false, test_date());
        assert_eq!(engine.phase, Phase::Prompted);

        let fx = engine.tick(t + 46.0, 6.0, 0.0, false, test_date());
        assert_eq!(engine.phase, Phase::Working);
        assert!(!engine.prompt_hovered);
        assert!(fx.contains(&SideEffect::HidePrompt));

        // Also verify sit-down prompt hover pause during Standing
        engine.store.settings.stand_minutes = 1.0;
        engine.start_standing(2000.0, test_date());
        engine.tick(2061.0, 1.0, 0.0, false, test_date());
        assert!(engine.sit_prompted);
        assert!(engine.prompt_auto_dismiss_at.is_some());

        engine.set_prompt_hovered(true, 2080.0);
        let fx_stay = engine.tick(2200.0, 10.0, 0.0, false, test_date());
        assert!(!fx_stay.contains(&SideEffect::HidePrompt));
        assert!(engine.prompt_auto_dismiss_at.is_some());

        engine.set_prompt_hovered(false, 2200.0);
        let fx_hide = engine.tick(2272.0, 10.0, 0.0, false, test_date());
        assert!(fx_hide.contains(&SideEffect::HidePrompt));
        assert!(!engine.prompt_hovered);
    }

    #[test]
    fn late_night_mute_until_eight_am_targets_today_not_tomorrow() {
        let mut engine = new_engine(1000.0);
        let late_night_naive = NaiveDate::from_ymd_opt(2026, 12, 16)
            .unwrap()
            .and_hms_opt(1, 30, 0)
            .unwrap();
        let late_night = Local.from_local_datetime(&late_night_naive).earliest().unwrap();
        engine.suspend_until_tomorrow(late_night);
        let rem_secs = engine.suspend_remaining_secs(late_night.timestamp() as f64);
        // 01:30 -> 08:00 same day = 6.5h = 23,400s (not 30.5h!)
        assert!(
            (rem_secs - 6.5 * 3600.0).abs() < 60.0,
            "expected ~6.5h until today 08:00, got {}s",
            rem_secs
        );

        let mut engine_eve = new_engine(1000.0);
        let evening_naive = NaiveDate::from_ymd_opt(2026, 12, 16)
            .unwrap()
            .and_hms_opt(22, 30, 0)
            .unwrap();
        let evening = Local.from_local_datetime(&evening_naive).earliest().unwrap();
        engine_eve.suspend_until_tomorrow(evening);
        let rem_eve = engine_eve.suspend_remaining_secs(evening.timestamp() as f64);
        // 22:30 -> 08:00 next day = 9.5h = 34,200s
        assert!(
            (rem_eve - 9.5 * 3600.0).abs() < 60.0,
            "expected ~9.5h until tomorrow 08:00, got {}s",
            rem_eve
        );
    }

    #[test]
    fn suspend_while_standing_finalizes_valid_stand_and_clears_state() {
        let mut engine = new_engine(1000.0);
        let today = test_date();
        engine.start_standing(1000.0, today);
        engine.tick(1030.0, 30.0, 0.0, false, today);
        engine.tick(1060.0, 30.0, 0.0, false, today);

        let fx = engine.suspend(30.0, 1060.0, today);
        assert_eq!(engine.phase, Phase::Suspended);
        assert!(engine.stand_start_ts.is_none());
        assert!(!engine.sit_prompted);
        assert_eq!(engine.stand_extra_minutes, 0.0);
        assert!(engine.stand_nudge_at.is_none());
        assert!(fx.contains(&SideEffect::HidePrompt));
        assert!(fx.contains(&SideEffect::Persist));

        let rec = &engine.store.days["2026-12-16"];
        assert_eq!(rec.rounds, 1);
        assert_eq!(rec.stand_count, 1);
        assert!((rec.stand_max_seconds - 60.0).abs() < 0.01);

        // Resuming starts a clean sitting round
        engine.resume_from_suspension(false, 2860.0);
        assert_eq!(engine.phase, Phase::Working);
        assert_eq!(engine.work_elapsed, 0.0);
    }

    #[test]
    fn suspend_while_short_standing_undoes_accidental_stand_and_preserves_sitting() {
        let mut engine = new_engine(1000.0);
        let today = test_date();
        engine.store.settings.work_minutes = 50.0;
        engine.work_elapsed = 15.0 * 60.0;

        engine.start_standing(1000.0, today);
        engine.tick(1008.0, 8.0, 0.0, false, today);

        engine.suspend(30.0, 1008.0, today);
        assert_eq!(engine.phase, Phase::Suspended);
        assert!(engine.stand_start_ts.is_none());

        let rec = &engine.store.days["2026-12-16"];
        assert_eq!(rec.rounds, 0);
        assert_eq!(rec.stand_count, 0);
        assert!(rec.stand_seconds.abs() < 0.01);

        // Resuming preserves the 15 min of prior sitting progress
        engine.resume_from_suspension(false, 2808.0);
        assert_eq!(engine.phase, Phase::Working);
        assert!((engine.work_elapsed - 15.0 * 60.0).abs() < 1.0);
    }

    #[test]
    fn workstation_locked_freezes_immediately_and_resets_only_after_threshold() {
        let mut engine = new_engine(1000.0);
        let today = test_date();
        engine.store.settings.idle_pause_minutes = 2.0;
        engine.store.settings.stand_minutes = 10.0; // reset threshold = 600s
        engine.work_elapsed = 20.0 * 60.0;

        // 20s quick Win+L lock: immediately freezes sitting without resetting round
        engine.tick_with_lock(1020.0, 20.0, 20.0, false, true, today);
        assert!(engine.away);
        assert_eq!(engine.work_elapsed, 20.0 * 60.0);

        // Long lock (>= 10 min): naturally resets round
        engine.tick_with_lock(1600.0, 20.0, 600.0, false, true, today);
        assert!(engine.away);
        assert_eq!(engine.work_elapsed, 0.0);

        // Unlock immediately clears away
        engine.tick_with_lock(1601.0, 1.0, 0.0, false, false, today);
        assert!(!engine.away);
        assert!((engine.work_elapsed - 1.0).abs() < 0.01);
    }

    #[test]
    fn phase_guards_prevent_double_click_corrupting_rounds() {
        let mut engine = new_engine(1000.0);
        let today = test_date();

        // Double confirm_sit_down after valid stand must not trigger accidental undo
        engine.start_standing(1000.0, today);
        engine.tick(1030.0, 30.0, 0.0, false, today);
        engine.tick(1060.0, 30.0, 0.0, false, today);
        assert!(!engine.confirm_sit_down(1060.0, today).is_empty());
        assert_eq!(engine.phase, Phase::Working);
        assert!(engine.confirm_sit_down(1060.1, today).is_empty());
        assert_eq!(engine.store.days["2026-12-16"].rounds, 1);
        assert_eq!(engine.store.days["2026-12-16"].stand_count, 1);

        // Double start_standing must not increment rounds twice
        assert!(!engine.start_standing(1100.0, today).is_empty());
        assert!(engine.start_standing(1100.1, today).is_empty());
        assert_eq!(engine.store.days["2026-12-16"].rounds, 2);

        // extend_sitting must ignore Standing phase and non-finite inputs
        assert!(engine.extend_sitting(5.0, true).is_empty());
        assert_eq!(engine.phase, Phase::Standing);
        engine.confirm_sit_down(1200.0, today);
        assert!(engine.extend_sitting(f64::NAN, true).is_empty());
        assert!(engine.extend_sitting(-5.0, true).is_empty());
        assert!(engine.stand_more(5.0).is_empty());

        // Sanitize NaN/Inf in update_settings
        let mut bad = engine.store.settings.clone();
        bad.work_minutes = f64::NAN;
        bad.stand_minutes = f64::INFINITY;
        bad.idle_pause_minutes = -10.0;
        engine.update_settings(bad, 1200.0);
        assert_eq!(engine.store.settings.work_minutes, 60.0);
        assert_eq!(engine.store.settings.stand_minutes, 10.0);
        assert_eq!(engine.store.settings.idle_pause_minutes, 1.0);
    }

    #[test]
    fn reset_sitting_while_paused_resets_paused_remaining() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.work_minutes = 50.0;
        engine.work_elapsed = 40.0 * 60.0;

        engine.toggle_pause();
        assert_eq!(engine.phase, Phase::Paused);
        engine.reset_sitting();
        assert_eq!(engine.work_elapsed, 0.0);
        assert!((engine.paused_remaining - 50.0 * 60.0).abs() < 0.01);

        engine.toggle_pause();
        assert_eq!(engine.phase, Phase::Working);
        assert!((engine.work_elapsed - 0.0).abs() < 0.01);
    }

    #[test]
    fn midnight_rollover_and_subtick_flush_preserve_stand_invariants() {
        let mut engine = new_engine(1000.0);
        let day1 = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let day2 = NaiveDate::from_ymd_opt(2026, 12, 17).unwrap();

        engine.start_standing(1000.0, day1);
        engine.tick(1030.0, 30.0, 0.0, false, day1);
        engine.tick(1060.0, 30.0, 0.0, false, day1);
        // Cross midnight at tick and finish on day2 (with 0.5s sub-tick delta)
        engine.tick(1090.0, 30.0, 0.0, false, day2);
        engine.tick(1120.0, 30.0, 0.0, false, day2);
        engine.confirm_sit_down(1120.5, day2);

        let rec1 = &engine.store.days["2026-12-16"];
        assert_eq!(rec1.rounds, 1);
        assert_eq!(rec1.stand_count, 1);
        assert!((rec1.stand_max_seconds - 120.5).abs() < 0.01);
        assert!(rec1.stand_seconds >= rec1.stand_max_seconds - 0.001);
        assert!(!engine.store.days.contains_key("2026-12-17"));

        // Short accidental stand across midnight rolls back day1 cleanly
        engine.start_standing(2000.0, day1);
        engine.tick(2008.0, 8.0, 0.0, false, day2);
        engine.confirm_sit_down(2008.0, day2);
        assert_eq!(engine.store.days["2026-12-16"].rounds, 1);
    }

    #[test]
    fn dnd_from_prompted_resuming_in_fullscreen_stays_silent() {
        let mut engine = new_engine(1000.0);
        engine.store.settings.work_minutes = 10.0;
        engine.work_elapsed = 10.0 * 60.0;
        engine.prompt_stand_up(1000.0);
        assert_eq!(engine.phase, Phase::Prompted);

        engine.suspend(1.0, 1000.0, test_date());
        assert!(engine.store.suspend_from_prompted);

        // Expire while fullscreen is active: no chime, no ShowPrompt, no toast
        let fx = engine.tick(1061.0, 0.5, 0.0, true, test_date());
        assert_eq!(engine.phase, Phase::Working);
        assert!(!engine.store.suspend_from_prompted);
        assert!(!fx.contains(&SideEffect::ShowPrompt));
        assert!(!fx.iter().any(|e| matches!(e, SideEffect::PlaySound(_))));
        assert!(!fx.iter().any(|e| matches!(e, SideEffect::ShowToast(_))));

        // Exiting fullscreen surfaces the reminder immediately
        let fx_exit = engine.tick(1062.0, 1.0, 0.0, false, test_date());
        assert_eq!(engine.phase, Phase::Prompted);
        assert!(fx_exit.contains(&SideEffect::ShowPrompt));
    }

    #[test]
    fn tray_start_work_completes_first_run_onboarding() {
        let mut engine = AppEngine::new(PersistedStore::default(), 1000.0);
        assert_eq!(engine.phase, Phase::Idle);
        let fx = engine.begin_work();
        assert!(engine.store.onboarding_completed);
        assert_eq!(engine.phase, Phase::Working);
        assert!(fx.contains(&SideEffect::SyncMiniBar));
        assert!(fx.contains(&SideEffect::Persist));
    }

    #[test]
    fn pet_preset_selection_and_sanitization() {
        let mut engine = new_engine(1000.0);
        assert_eq!(engine.store.settings.pet_preset, "default");

        let mut next = engine.store.settings.clone();
        next.pet_preset = "usagi".into();
        let fx = engine.update_settings(next, 1000.0);
        assert_eq!(engine.store.settings.pet_preset, "usagi");
        assert!(engine.store_dirty);
        assert!(fx.contains(&SideEffect::Persist));

        let mut invalid = engine.store.settings.clone();
        invalid.pet_preset = "../../evil-preset".into();
        engine.update_settings(invalid, 1010.0);
        assert_eq!(engine.store.settings.pet_preset, "default");

        for valid in ["hedgehog", "labubu", "miku", "paimon", "frieren"] {
            assert_eq!(sanitize_pet_preset(valid), valid);
        }
    }

    #[test]
    fn recommended_defaults_and_reset_preserve_identity() {
        let defaults = SettingsData::default();
        assert_eq!(defaults.work_minutes, 60.0);
        assert_eq!(defaults.stand_minutes, 10.0);
        assert_eq!(defaults.idle_pause_minutes, 5.0);
        assert!(defaults.show_overlay);
        assert!(defaults.pause_in_fullscreen);
        assert!(defaults.show_mini_bar);
        assert!(defaults.pet_edge_auto_hide);
        assert_eq!(defaults.pet_timer_display, PetTimerDisplay::Hover);

        let mut engine = new_engine(1000.0);
        engine.store.settings.language = Language::En;
        engine.store.settings.theme = ThemeMode::Light;
        engine.store.settings.pet_preset = "usagi".into();
        engine.store.settings.use_custom_pet = false;
        engine.store.settings.work_minutes = 90.0;
        engine.store.settings.stand_minutes = 20.0;
        engine.store.settings.idle_pause_minutes = 1.0;
        engine.store.settings.show_overlay = false;
        engine.store.settings.play_sound = false;
        engine.store.settings.pet_timer_display = PetTimerDisplay::Always;

        let fx = engine.reset_recommended_settings(1000.0);
        assert_eq!(engine.store.settings.work_minutes, 60.0);
        assert_eq!(engine.store.settings.stand_minutes, 10.0);
        assert_eq!(engine.store.settings.idle_pause_minutes, 5.0);
        assert!(engine.store.settings.show_overlay);
        assert!(engine.store.settings.play_sound);
        assert_eq!(engine.store.settings.pet_timer_display, PetTimerDisplay::Hover);
        assert_eq!(engine.store.settings.language, Language::En);
        assert_eq!(engine.store.settings.theme, ThemeMode::Light);
        assert_eq!(engine.store.settings.pet_preset, "usagi");
        assert!(fx.contains(&SideEffect::Persist));
    }

    #[test]
    fn pet_timer_display_updates_and_persists() {
        let mut engine = new_engine(1000.0);
        assert_eq!(engine.store.settings.pet_timer_display, PetTimerDisplay::Hover);

        assert!(engine.set_pet_timer_display(PetTimerDisplay::Hover).is_empty());

        let fx_always = engine.set_pet_timer_display(PetTimerDisplay::Always);
        assert_eq!(engine.store.settings.pet_timer_display, PetTimerDisplay::Always);
        assert_eq!(fx_always, vec![SideEffect::Persist]);

        let fx_hidden = engine.set_pet_timer_display(PetTimerDisplay::Hidden);
        assert_eq!(engine.store.settings.pet_timer_display, PetTimerDisplay::Hidden);
        assert_eq!(fx_hidden, vec![SideEffect::Persist]);

        let mut next = engine.store.settings.clone();
        next.pet_timer_display = PetTimerDisplay::Always;
        engine.update_settings(next, 1010.0);
        assert_eq!(engine.store.settings.pet_timer_display, PetTimerDisplay::Always);

        let fx_hover = engine.set_pet_timer_display(PetTimerDisplay::Hover);
        assert_eq!(engine.store.settings.pet_timer_display, PetTimerDisplay::Hover);
        assert_eq!(fx_hover, vec![SideEffect::Persist]);
    }
}
