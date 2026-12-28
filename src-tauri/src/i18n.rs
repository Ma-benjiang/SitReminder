use crate::model::{Language, Phase, UiSnapshot};

pub fn window_title(label: &str, lang: Language) -> &'static str {
    match (label, lang) {
        ("minibar", Language::Zh) => "久坐提醒 · 桌宠",
        ("minibar", Language::En) => "SitReminder · Desktop Pet",
        ("prompt", Language::Zh) => "站立提醒",
        ("prompt", Language::En) => "Stand Reminder",
        ("toast", Language::Zh) => "轻提示",
        ("toast", Language::En) => "Notification",
        (_, Language::Zh) => "久坐提醒",
        (_, Language::En) => "SitReminder",
    }
}

pub fn format_suspend_duration(rem_secs: f64, clock: &str, lang: Language) -> String {
    let s = rem_secs.max(0.0) as u64;
    if s >= 3600 {
        let h = s / 3600;
        let m = (s % 3600) / 60;
        match lang {
            Language::Zh => {
                if m > 0 {
                    format!("{h} 小时 {m} 分")
                } else {
                    format!("{h} 小时")
                }
            }
            Language::En => {
                if m > 0 {
                    format!("{h}h {m}m")
                } else {
                    format!("{h}h")
                }
            }
        }
    } else {
        clock.to_string()
    }
}

pub fn format_stood_brief(stood_secs: f64, lang: Language) -> String {
    let s = stood_secs.max(0.0).round() as u64;
    if s < 60 {
        match lang {
            Language::Zh => format!("{s} 秒"),
            Language::En => format!("{s}s"),
        }
    } else {
        let m = s / 60;
        match lang {
            Language::Zh => format!("{m} 分钟"),
            Language::En => format!("{m} min"),
        }
    }
}

pub fn prompt_stand_up_title(lang: Language) -> String {
    match lang {
        Language::Zh => "该站起来办公了".into(),
        Language::En => "Time to stand up".into(),
    }
}

fn en_stands(count: u32) -> &'static str {
    if count == 1 {
        "stand"
    } else {
        "stands"
    }
}

pub fn prompt_stand_up_body(sit_minutes: u32, lang: Language) -> String {
    match lang {
        Language::Zh => {
            format!("已连续坐了 {sit_minutes} 分钟，站起来即可开始计时。")
        }
        Language::En => {
            format!("Sat for {sit_minutes} min. Stand up to start tracking.")
        }
    }
}

pub fn preview_prompt_title(lang: Language) -> String {
    match lang {
        Language::Zh => "站立提醒预览".into(),
        Language::En => "Stand reminder preview".into(),
    }
}

pub fn preview_prompt_body(lang: Language) -> String {
    match lang {
        Language::Zh => "这是一次提示效果预览，不会影响当前计时与统计数据。".into(),
        Language::En => "This is a visual preview only — timers and stats stay untouched.".into(),
    }
}

pub fn extend_sitting_title(minutes: u32, lang: Language) -> String {
    match lang {
        Language::Zh => format!("本轮顺延 {minutes} 分钟"),
        Language::En => format!("Deferred {minutes} min"),
    }
}

pub fn extend_sitting_body(shortcut: &str, shortcut_ok: bool, lang: Language) -> String {
    match (shortcut_ok, lang) {
        (true, Language::Zh) => format!("到点再次提醒，随时按 {shortcut} 开始站立。"),
        (false, Language::Zh) => "到点将再次提醒，也可通过托盘菜单开始站立。".into(),
        (true, Language::En) => format!("We'll remind you again, or press {shortcut} to stand."),
        (false, Language::En) => "We'll remind you again, or use the tray menu to stand.".into(),
    }
}

pub fn start_standing_title(lang: Language) -> String {
    match lang {
        Language::Zh => "已开始站立计时".into(),
        Language::En => "Standing timer started".into(),
    }
}

pub fn start_standing_body(
    shortcut: &str,
    show_pet: bool,
    shortcut_ok: bool,
    lang: Language,
) -> String {
    match (show_pet, shortcut_ok, lang) {
        (true, true, Language::Zh) => format!("坐下时双击桌宠或按 {shortcut} 结束本轮。"),
        (true, false, Language::Zh) => "坐下时双击桌宠或打开托盘菜单结束本轮。".into(),
        (false, true, Language::Zh) => format!("坐下时按 {shortcut} 或打开托盘菜单结束本轮。"),
        (false, false, Language::Zh) => "坐下时打开托盘菜单确认坐下，开启下一轮。".into(),
        (true, true, Language::En) => format!("Double-click the pet or press {shortcut} when seated."),
        (true, false, Language::En) => "Double-click the pet or use the tray menu when seated.".into(),
        (false, true, Language::En) => format!("Press {shortcut} or use the tray menu when seated."),
        (false, false, Language::En) => "Use the tray menu to confirm when you sit back down.".into(),
    }
}

pub fn prompt_sit_down_notify_title(lang: Language) -> String {
    match lang {
        Language::Zh => "站立已达标，回来坐下即可开启下一轮".into(),
        Language::En => "Standing goal reached — sit back down when ready".into(),
    }
}

pub fn prompt_sit_down_toast_title(lang: Language) -> String {
    match lang {
        Language::Zh => "站立已达标".into(),
        Language::En => "Standing goal reached".into(),
    }
}

pub fn prompt_sit_down_body(
    stood_minutes: u32,
    shortcut: &str,
    show_pet: bool,
    shortcut_ok: bool,
    lang: Language,
) -> String {
    match (show_pet, shortcut_ok, lang) {
        (true, true, Language::Zh) => {
            format!("已站 {stood_minutes} 分钟，双击桌宠或按 {shortcut} 开启下一轮。")
        }
        (true, false, Language::Zh) => {
            format!("已站 {stood_minutes} 分钟，双击桌宠或打开托盘菜单开启下一轮。")
        }
        (false, true, Language::Zh) => {
            format!("已站 {stood_minutes} 分钟，按 {shortcut} 或从托盘开启下一轮。")
        }
        (false, false, Language::Zh) => {
            format!("已站 {stood_minutes} 分钟，打开托盘菜单确认坐下开启下一轮。")
        }
        (true, true, Language::En) => {
            format!("Stood {stood_minutes}m. Double-click pet or press {shortcut} for the next round.")
        }
        (true, false, Language::En) => {
            format!("Stood {stood_minutes}m. Double-click pet or use tray menu for the next round.")
        }
        (false, true, Language::En) => {
            format!("Stood {stood_minutes}m. Press {shortcut} or use tray menu for the next round.")
        }
        (false, false, Language::En) => {
            format!("Stood {stood_minutes}m. Use the tray menu to start the next round.")
        }
    }
}

pub fn confirm_sit_title(lang: Language) -> String {
    match lang {
        Language::Zh => "已坐下，开始新一轮".into(),
        Language::En => "Seated — new round started".into(),
    }
}

pub fn confirm_sit_body(stood_secs: f64, next_minutes: u32, lang: Language) -> String {
    let stood_text = format_stood_brief(stood_secs, lang);
    match lang {
        Language::Zh => format!("本轮站立 {stood_text}，{next_minutes} 分钟后提醒站立。"),
        Language::En => {
            format!("Stood for {stood_text}. Next stand reminder in {next_minutes} min.")
        }
    }
}

pub fn reset_sitting_title(lang: Language) -> String {
    match lang {
        Language::Zh => "已重置本轮计时".into(),
        Language::En => "Sitting timer reset".into(),
    }
}

pub fn reset_sitting_body(work_minutes: u32, lang: Language) -> String {
    match lang {
        Language::Zh => format!("从 00:00 重新累计，{work_minutes} 分钟后提醒站立。"),
        Language::En => format!("Restarted from 00:00. Stand reminder in {work_minutes} min."),
    }
}

pub fn stand_more_title(minutes: u32, lang: Language) -> String {
    match lang {
        Language::Zh => format!("再多站 {minutes} 分钟"),
        Language::En => format!("Stand {minutes} min longer"),
    }
}

pub fn stand_more_body(lang: Language) -> String {
    match lang {
        Language::Zh => "达标后将轻声提醒坐下。".into(),
        Language::En => "We'll gently notify you once reached.".into(),
    }
}

pub fn resumed_title(lang: Language) -> String {
    match lang {
        Language::Zh => "免打扰已结束".into(),
        Language::En => "Reminders resumed".into(),
    }
}

pub fn resumed_body(work_minutes: u32, lang: Language) -> String {
    match lang {
        Language::Zh => format!("恢复每 {work_minutes} 分钟提醒你起身站立。"),
        Language::En => format!("Back to reminding every {work_minutes} min."),
    }
}

pub fn stand_cancelled_title(lang: Language) -> String {
    match lang {
        Language::Zh => "已取消本次站立".into(),
        Language::En => "Standing cancelled".into(),
    }
}

pub fn stand_cancelled_body(lang: Language) -> String {
    match lang {
        Language::Zh => "站立不足 15 秒，不计入统计，已恢复原计时。".into(),
        Language::En => "Under 15s — not counted; sitting timer restored.".into(),
    }
}

pub fn autostart_error_title(lang: Language) -> String {
    match lang {
        Language::Zh => "未能更新开机自启".into(),
        Language::En => "Couldn't update launch at login".into(),
    }
}

pub fn autostart_error_body(lang: Language) -> String {
    match lang {
        Language::Zh => "请检查系统权限或在系统设置中手动添加启动项。".into(),
        Language::En => "Check system permissions or add the app manually in login items.".into(),
    }
}

pub fn format_tray_mins(secs: f64, lang: Language) -> String {
    let s = secs.max(0.0) as u64;
    if s < 60 {
        match lang {
            Language::Zh => "<1 分".into(),
            Language::En => "<1m".into(),
        }
    } else {
        let m = s / 60;
        match lang {
            Language::Zh => format!("{m} 分"),
            Language::En => format!("{m}m"),
        }
    }
}

pub fn tray_title_and_tooltip(snap: &UiSnapshot) -> (String, String) {
    let lang = snap.settings.language;
    let title = match (snap.phase, lang) {
        (Phase::Idle, Language::Zh) => " 未开始".into(),
        (Phase::Idle, Language::En) => " Idle".into(),
        (Phase::Working, Language::Zh) => {
            let m = format_tray_mins(snap.work_elapsed_secs, lang);
            if snap.away {
                format!(" 离开 · {m}")
            } else {
                format!(" 已坐 {m}")
            }
        }
        (Phase::Working, Language::En) => {
            let m = format_tray_mins(snap.work_elapsed_secs, lang);
            if snap.away {
                format!(" Away · {m}")
            } else {
                format!(" Sat {m}")
            }
        }
        (Phase::Prompted, Language::Zh) => " 该站了".into(),
        (Phase::Prompted, Language::En) => " Stand".into(),
        (Phase::Paused, Language::Zh) => " 已暂停".into(),
        (Phase::Paused, Language::En) => " Paused".into(),
        (Phase::Standing, Language::Zh) => {
            let m = format_tray_mins(snap.stood_secs, lang);
            if snap.sit_prompted {
                format!(" 该坐了 · {m}")
            } else if snap.away {
                format!(" 离开 · {m}")
            } else {
                format!(" 站立 {m}")
            }
        }
        (Phase::Standing, Language::En) => {
            let m = format_tray_mins(snap.stood_secs, lang);
            if snap.sit_prompted {
                format!(" Sit · {m}")
            } else if snap.away {
                format!(" Away · {m}")
            } else {
                format!(" Stood {m}")
            }
        }
        (Phase::Suspended, Language::Zh) => {
            if snap.suspend_remaining_secs >= 3600.0 {
                " 免打扰".into()
            } else {
                let rem_m = (snap.suspend_remaining_secs / 60.0).ceil().max(1.0) as u64;
                format!(" 免打扰 {rem_m} 分")
            }
        }
        (Phase::Suspended, Language::En) => {
            if snap.suspend_remaining_secs >= 3600.0 {
                " Quiet".into()
            } else {
                let rem_m = (snap.suspend_remaining_secs / 60.0).ceil().max(1.0) as u64;
                format!(" Quiet {rem_m}m")
            }
        }
    };

    let tooltip = match lang {
        Language::Zh => format!(
            "久坐提醒 · {}\n今日：站立 {} 次 · 共 {} 分钟",
            status_line_minute_bucket(snap),
            snap.today.rounds,
            snap.today.stand_minutes
        ),
        Language::En => format!(
            "SitReminder · {}\nToday: {} {} · {} min",
            status_line_minute_bucket(snap),
            snap.today.rounds,
            en_stands(snap.today.rounds),
            snap.today.stand_minutes
        ),
    };
    (title, tooltip)
}

pub fn status_line_compact(snap: &UiSnapshot) -> String {
    let lang = snap.settings.language;
    let target_m = (snap.work_target_secs / 60.0).round().max(1.0) as u32;
    match (snap.phase, lang) {
        (Phase::Idle, Language::Zh) => "未开始".into(),
        (Phase::Idle, Language::En) => "Idle".into(),
        (Phase::Working, Language::Zh) => {
            if snap.away {
                format!("已离开座位，计时冻结 · 已坐 {}", snap.work_clock)
            } else {
                format!("就坐计时 · 已坐 {}（{target_m} 分钟时提醒）", snap.work_clock)
            }
        }
        (Phase::Working, Language::En) => {
            if snap.away {
                format!("Away from desk, frozen · Sat {}", snap.work_clock)
            } else {
                format!(
                    "Sitting · {} elapsed (reminds at {target_m}m)",
                    snap.work_clock
                )
            }
        }
        (Phase::Prompted, Language::Zh) => format!(
            "该站起来办公了 · 已坐 {}，超时 {}",
            snap.work_clock, snap.overtime_clock
        ),
        (Phase::Prompted, Language::En) => format!(
            "Time to stand · Sat {} (+{})",
            snap.work_clock, snap.overtime_clock
        ),
        (Phase::Paused, Language::Zh) => format!("计时已暂停 · 已坐 {}", snap.work_clock),
        (Phase::Paused, Language::En) => format!("Timer paused · Sat {}", snap.work_clock),
        (Phase::Standing, Language::Zh) => {
            if snap.sit_prompted {
                format!("已站 {} · 可随时坐下", snap.stand_clock)
            } else if snap.away {
                format!("已离开座位，站立冻结 · 已站 {}", snap.stand_clock)
            } else {
                format!("站立办公中 · 已站 {}", snap.stand_clock)
            }
        }
        (Phase::Standing, Language::En) => {
            if snap.sit_prompted {
                format!("Stood {} · Ready to sit", snap.stand_clock)
            } else if snap.away {
                format!("Away from desk, standing frozen · {}", snap.stand_clock)
            } else {
                format!("Standing · {}", snap.stand_clock)
            }
        }
        (Phase::Suspended, Language::Zh) => format!("免打扰中 · {} 后自动恢复", snap.suspend_text),
        (Phase::Suspended, Language::En) => {
            format!("Do Not Disturb · resumes in {}", snap.suspend_text)
        }
    }
}

pub fn status_line_minute_bucket(snap: &UiSnapshot) -> String {
    let lang = snap.settings.language;
    let target_m = (snap.work_target_secs / 60.0).round().max(1.0) as u32;
    let sit_m = (snap.work_elapsed_secs / 60.0) as u32;
    let stand_m = (snap.stood_secs / 60.0) as u32;
    match (snap.phase, lang) {
        (Phase::Idle, Language::Zh) => "未开始".into(),
        (Phase::Idle, Language::En) => "Idle".into(),
        (Phase::Working, Language::Zh) => {
            if snap.away {
                format!("已离开座位，计时冻结 · 已坐 {sit_m} 分钟")
            } else {
                format!("就坐计时 · 已坐 {sit_m} 分钟（{target_m} 分钟时提醒）")
            }
        }
        (Phase::Working, Language::En) => {
            if snap.away {
                format!("Away from desk, frozen · Sat {sit_m}m")
            } else {
                format!("Sitting · {sit_m}m elapsed (reminds at {target_m}m)")
            }
        }
        (Phase::Prompted, Language::Zh) => {
            let over_m = ((snap.work_elapsed_secs - snap.work_target_secs).max(0.0) / 60.0) as u32;
            format!("该站起来办公了 · 已坐 {sit_m} 分钟，超时 {over_m} 分钟")
        }
        (Phase::Prompted, Language::En) => {
            let over_m = ((snap.work_elapsed_secs - snap.work_target_secs).max(0.0) / 60.0) as u32;
            format!("Time to stand · Sat {sit_m}m (+{over_m}m)")
        }
        (Phase::Paused, Language::Zh) => format!("计时已暂停 · 已坐 {sit_m} 分钟"),
        (Phase::Paused, Language::En) => format!("Timer paused · Sat {sit_m}m"),
        (Phase::Standing, Language::Zh) => {
            if snap.sit_prompted {
                format!("已站 {stand_m} 分钟 · 可随时坐下")
            } else if snap.away {
                format!("已离开座位，站立冻结 · 已站 {stand_m} 分钟")
            } else {
                format!("站立办公中 · 已站 {stand_m} 分钟")
            }
        }
        (Phase::Standing, Language::En) => {
            if snap.sit_prompted {
                format!("Stood {stand_m}m · Ready to sit")
            } else if snap.away {
                format!("Away from desk, standing frozen · {stand_m}m")
            } else {
                format!("Standing · {stand_m}m")
            }
        }
        (Phase::Suspended, Language::Zh) => {
            let rem_m = (snap.suspend_remaining_secs / 60.0).ceil().max(1.0) as u64;
            let text = if rem_m >= 60 {
                let h = rem_m / 60;
                let m = rem_m % 60;
                if m > 0 {
                    format!("{h} 小时 {m} 分")
                } else {
                    format!("{h} 小时")
                }
            } else {
                format!("{rem_m} 分钟")
            };
            format!("免打扰中 · 约 {text}后自动恢复")
        }
        (Phase::Suspended, Language::En) => {
            let rem_m = (snap.suspend_remaining_secs / 60.0).ceil().max(1.0) as u64;
            let text = if rem_m >= 60 {
                let h = rem_m / 60;
                let m = rem_m % 60;
                if m > 0 {
                    format!("{h}h {m}m")
                } else {
                    format!("{h}h")
                }
            } else {
                format!("{rem_m}m")
            };
            format!("Do Not Disturb · resumes in ~{text}")
        }
    }
}

pub struct MenuStrings {
    pub pause_timer: &'static str,
    pub resume_timer: &'static str,
    pub stand_now: String,
    pub reset_sitting_away: &'static str,
    pub reset_sitting_still: &'static str,
    pub stand_up_confirm: &'static str,
    pub sit_5: &'static str,
    pub sit_10: &'static str,
    pub confirm_sit_due: String,
    pub confirm_sit: String,
    pub stand_more_5: &'static str,
    pub start_work: &'static str,
    pub resume_dnd: &'static str,
    pub extend_dnd_30: &'static str,
    pub dnd_menu: &'static str,
    pub dnd_30: &'static str,
    pub dnd_60: &'static str,
    pub dnd_120: &'static str,
    pub dnd_tomorrow: &'static str,
    pub stat_today: String,
    pub show_minibar: &'static str,
    pub pet_timer_menu: &'static str,
    pub pet_timer_hover: &'static str,
    pub pet_timer_always: &'static str,
    pub pet_timer_hidden: &'static str,
    pub theme_menu: &'static str,
    pub theme_system: &'static str,
    pub theme_dark: &'static str,
    pub theme_light: &'static str,
    pub open_stats: &'static str,
    pub open_settings: &'static str,
    pub quit: &'static str,
}

pub fn menu_strings(snap: &UiSnapshot) -> MenuStrings {
    let sc = &snap.shortcut_label;
    let lang = snap.settings.language;
    match lang {
        Language::Zh => MenuStrings {
            pause_timer: "暂停计时",
            resume_timer: "继续计时",
            stand_now: format!("现在就站起来办公（{sc}）"),
            reset_sitting_away: "重新计时（我刚离开过）",
            reset_sitting_still: "重新计时（我还坐着）",
            stand_up_confirm: "我站起来了，开始站立计时",
            sit_5: "再坐 5 分钟",
            sit_10: "再坐 10 分钟",
            confirm_sit_due: format!("我已经坐下了，开始下一轮（{sc}）"),
            confirm_sit: format!("坐下了，开始下一轮（{sc}）"),
            stand_more_5: "再多站 5 分钟",
            start_work: "开始计时",
            resume_dnd: "结束免打扰",
            extend_dnd_30: "延长免打扰 30 分钟",
            dnd_menu: "免打扰",
            dnd_30: "免打扰 30 分钟",
            dnd_60: "免打扰 1 小时",
            dnd_120: "免打扰 2 小时",
            dnd_tomorrow: "免打扰至早 8 点",
            stat_today: format!(
                "今日：站立 {} 次 · 共 {} 分钟",
                snap.today.rounds, snap.today.stand_minutes
            ),
            show_minibar: "显示桌面桌宠",
            pet_timer_menu: "桌宠时间",
            pet_timer_hover: "悬停显示",
            pet_timer_always: "常驻显示",
            pet_timer_hidden: "隐藏",
            theme_menu: "外观模式",
            theme_system: "跟随系统",
            theme_dark: "深色",
            theme_light: "浅色",
            open_stats: "统计…",
            open_settings: "设置…",
            quit: "退出久坐提醒",
        },
        Language::En => MenuStrings {
            pause_timer: "Pause timer",
            resume_timer: "Resume timer",
            stand_now: format!("Stand up now ({sc})"),
            reset_sitting_away: "Reset timer (was away)",
            reset_sitting_still: "Reset timer (still seated)",
            stand_up_confirm: "I'm standing — start timer",
            sit_5: "Sit 5 more min",
            sit_10: "Sit 10 more min",
            confirm_sit_due: format!("I'm seated — next round ({sc})"),
            confirm_sit: format!("Sit down — next round ({sc})"),
            stand_more_5: "Stand 5 more min",
            start_work: "Start timer",
            resume_dnd: "Resume reminders",
            extend_dnd_30: "Extend quiet mode 30 min",
            dnd_menu: "Do Not Disturb",
            dnd_30: "Quiet for 30 min",
            dnd_60: "Quiet for 1 hour",
            dnd_120: "Quiet for 2 hours",
            dnd_tomorrow: "Mute until 8:00 AM",
            stat_today: format!(
                "Today: {} {} · {} min",
                snap.today.rounds,
                en_stands(snap.today.rounds),
                snap.today.stand_minutes
            ),
            show_minibar: "Show desktop pet",
            pet_timer_menu: "Pet timer",
            pet_timer_hover: "Show on hover",
            pet_timer_always: "Always show",
            pet_timer_hidden: "Hidden",
            theme_menu: "Appearance",
            theme_system: "Match System",
            theme_dark: "Dark",
            theme_light: "Light",
            open_stats: "Analytics…",
            open_settings: "Preferences…",
            quit: "Quit SitReminder",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{DailyRecord, PersistedStore};
    use crate::state::AppEngine;
    use crate::storage::format_day_key;
    use chrono::NaiveDate;

    #[test]
    fn english_pluralization_and_concise_toast_copy() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let mut store = PersistedStore::default();
        store.onboarding_completed = true;
        store.settings.language = Language::En;

        for (rounds, expected) in [(0, "0 stands"), (1, "1 stand"), (2, "2 stands")] {
            store.days.insert(
                format_day_key(today),
                DailyRecord {
                    rounds,
                    stand_seconds: 600.0,
                    ..Default::default()
                },
            );
            let engine = AppEngine::new(store.clone(), 1000.0);
            let snap = engine.snapshot(1000.0, today);
            let (_, tooltip) = tray_title_and_tooltip(&snap);
            let menu = menu_strings(&snap);
            assert!(
                tooltip.contains(expected),
                "tooltip `{tooltip}` missing `{expected}`"
            );
            assert!(
                menu.stat_today.contains(expected),
                "menu `{}` missing `{expected}`",
                menu.stat_today
            );
        }

        // Verify English toast bodies stay concise for 2-line 356x74 cards
        assert!(start_standing_body("Ctrl+Alt+S", true, true, Language::En).len() <= 72);
        assert!(prompt_sit_down_body(10, "Ctrl+Alt+S", true, true, Language::En).len() <= 85);
        assert!(stand_cancelled_body(Language::En).len() <= 60);
        assert!(extend_sitting_body("Ctrl+Alt+S", true, Language::En).len() <= 72);

        // Conditional hints omit pet / shortcut when disabled or unregistered
        let no_pet_no_sc = start_standing_body("Ctrl+Alt+S", false, false, Language::En);
        assert!(!no_pet_no_sc.contains("pet") && !no_pet_no_sc.contains("Ctrl+Alt+S"));

        // Long mute formats in hours cleanly in minute-bucket status line
        let mut engine_dnd = AppEngine::new(store, 1000.0);
        engine_dnd.suspend(840.0, 1000.0, today);
        let dnd_snap = engine_dnd.snapshot(1000.0, today);
        let bucket = status_line_minute_bucket(&dnd_snap);
        assert!(bucket.contains("14h"), "expected ~14h in `{bucket}`");
    }
}
