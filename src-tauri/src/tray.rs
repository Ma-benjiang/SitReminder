use crate::i18n;
use crate::model::{PetTimerDisplay, Phase, ThemeMode, UiSnapshot};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Manager, Runtime};

#[derive(Default)]
pub struct TrayCache {
    pub last_title: String,
    pub last_tooltip: String,
    pub last_menu_sig: String,
    #[cfg(target_os = "windows")]
    pub last_win_taskbar_light: Option<bool>,
    #[cfg(target_os = "windows")]
    pub theme_poll_counter: u32,
}

#[cfg(target_os = "windows")]
fn read_personalize_dword(value_name: &str) -> Option<u32> {
    use std::ffi::c_void;
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD,
    };

    let subkey: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0"
        .encode_utf16()
        .collect();
    let val_wide: Vec<u16> = value_name
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut data: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            val_wide.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut data as *mut u32).cast::<c_void>(),
            &mut size,
        )
    };
    if status == ERROR_SUCCESS {
        Some(data)
    } else {
        None
    }
}

#[cfg(target_os = "windows")]
fn detect_windows_taskbar_light() -> Option<bool> {
    // SystemUsesLightTheme controls the Windows 10/11 taskbar & system tray surface;
    // fall back to AppsUseLightTheme if unavailable on older builds.
    read_personalize_dword("SystemUsesLightTheme")
        .or_else(|| read_personalize_dword("AppsUseLightTheme"))
        .map(|v| v != 0)
}

#[cfg(target_os = "macos")]
fn load_tray_icon() -> Option<Image<'static>> {
    Image::from_bytes(include_bytes!("../icons/tray-icon.png")).ok()
}

#[cfg(target_os = "windows")]
fn load_tray_icon_for_taskbar(taskbar_light: Option<bool>) -> Option<Image<'static>> {
    let bytes: &'static [u8] = match taskbar_light {
        Some(false) => include_bytes!("../icons/tray-icon-win-dark.png"),
        Some(true) => include_bytes!("../icons/tray-icon-win-light.png"),
        None => include_bytes!("../icons/tray-icon-win.png"),
    };
    Image::from_bytes(bytes)
        .ok()
        .or_else(|| Image::from_bytes(include_bytes!("../icons/tray-icon-win.png")).ok())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn load_tray_icon() -> Option<Image<'static>> {
    Image::from_bytes(include_bytes!("../icons/tray-icon-win.png")).ok()
}

/// Safely truncate a tray tooltip to Win32 `NOTIFYICONDATAW.szTip`'s 127 UTF-16 code unit limit
/// (128 u16 buffer including NUL terminator) on a clean character boundary.
#[allow(dead_code)]
pub fn truncate_win32_tooltip(text: &str) -> String {
    const MAX_UTF16_UNITS: usize = 127;
    if text.encode_utf16().count() <= MAX_UTF16_UNITS {
        return text.to_string();
    }
    let mut out = String::new();
    let mut units = 0usize;
    for ch in text.chars() {
        let len = ch.len_utf16();
        if units + len > MAX_UTF16_UNITS - 1 {
            break;
        }
        out.push(ch);
        units += len;
    }
    let trimmed = out.trim_end_matches(|c: char| c.is_whitespace() || c == '·' || c == ',');
    format!("{trimmed}…")
}

pub fn menu_signature(snap: &UiSnapshot) -> String {
    format!(
        "{:?}|{}|{}|{}|{:?}|{:?}|{:?}|{}|{}|{}|{}|{}|{}",
        snap.phase,
        snap.away,
        snap.sit_prompted,
        snap.settings.show_mini_bar,
        snap.settings.pet_timer_display,
        snap.settings.theme,
        snap.settings.language,
        snap.today.date,
        snap.today.rounds,
        snap.today.stand_minutes,
        snap.shortcut_registered,
        snap.shortcut_label,
        i18n::status_line_minute_bucket(snap),
    )
}

pub fn build_context_menu<R: Runtime>(
    app: &AppHandle<R>,
    snap: &UiSnapshot,
    exact_clock: bool,
) -> tauri::Result<Menu<R>> {
    let status_text = if exact_clock {
        i18n::status_line_compact(snap)
    } else {
        i18n::status_line_minute_bucket(snap)
    };
    let strings = i18n::menu_strings(snap);

    let head = MenuItem::with_id(app, "status_header", &status_text, false, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;

    let menu = Menu::new(app)?;
    menu.append(&head)?;
    menu.append(&sep1)?;

    match snap.phase {
        Phase::Working => {
            menu.append(&MenuItem::with_id(
                app,
                "toggle_pause",
                strings.pause_timer,
                true,
                None::<&str>,
            )?)?;
            menu.append(&MenuItem::with_id(
                app,
                "stand_now",
                &strings.stand_now,
                true,
                None::<&str>,
            )?)?;
            menu.append(&MenuItem::with_id(
                app,
                "reset_sitting",
                strings.reset_sitting_away,
                true,
                None::<&str>,
            )?)?;
        }
        Phase::Paused => {
            menu.append(&MenuItem::with_id(
                app,
                "toggle_pause",
                strings.resume_timer,
                true,
                None::<&str>,
            )?)?;
            menu.append(&MenuItem::with_id(
                app,
                "stand_now",
                &strings.stand_now,
                true,
                None::<&str>,
            )?)?;
            menu.append(&MenuItem::with_id(
                app,
                "reset_sitting",
                strings.reset_sitting_away,
                true,
                None::<&str>,
            )?)?;
        }
        Phase::Prompted => {
            menu.append(&MenuItem::with_id(
                app,
                "stand_up",
                strings.stand_up_confirm,
                true,
                None::<&str>,
            )?)?;
            menu.append(&MenuItem::with_id(
                app,
                "sit_5",
                strings.sit_5,
                true,
                None::<&str>,
            )?)?;
            menu.append(&MenuItem::with_id(
                app,
                "sit_10",
                strings.sit_10,
                true,
                None::<&str>,
            )?)?;
            menu.append(&MenuItem::with_id(
                app,
                "reset_sitting",
                strings.reset_sitting_still,
                true,
                None::<&str>,
            )?)?;
        }
        Phase::Standing => {
            let label = if snap.sit_prompted {
                &strings.confirm_sit_due
            } else {
                &strings.confirm_sit
            };
            menu.append(&MenuItem::with_id(
                app,
                "confirm_sit",
                label,
                true,
                None::<&str>,
            )?)?;
            menu.append(&MenuItem::with_id(
                app,
                "stand_more_5",
                strings.stand_more_5,
                true,
                None::<&str>,
            )?)?;
        }
        Phase::Idle => {
            menu.append(&MenuItem::with_id(
                app,
                "start_work",
                strings.start_work,
                true,
                None::<&str>,
            )?)?;
        }
        Phase::Suspended => {
            menu.append(&MenuItem::with_id(
                app,
                "resume_suspend",
                strings.resume_dnd,
                true,
                None::<&str>,
            )?)?;
            menu.append(&MenuItem::with_id(
                app,
                "extend_suspend_30",
                strings.extend_dnd_30,
                true,
                None::<&str>,
            )?)?;
        }
    }

    if snap.phase != Phase::Suspended {
        let s30 = MenuItem::with_id(app, "suspend_30", strings.dnd_30, true, None::<&str>)?;
        let s60 = MenuItem::with_id(app, "suspend_60", strings.dnd_60, true, None::<&str>)?;
        let s120 = MenuItem::with_id(app, "suspend_120", strings.dnd_120, true, None::<&str>)?;
        let stom = MenuItem::with_id(
            app,
            "suspend_tomorrow",
            strings.dnd_tomorrow,
            true,
            None::<&str>,
        )?;
        let sub = Submenu::with_items(app, strings.dnd_menu, true, &[&s30, &s60, &s120, &stom])?;
        menu.append(&sub)?;
    }

    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(
        app,
        "stat_today",
        &strings.stat_today,
        false,
        None::<&str>,
    )?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;

    menu.append(&CheckMenuItem::with_id(
        app,
        "toggle_mini_bar",
        strings.show_minibar,
        true,
        snap.settings.show_mini_bar,
        None::<&str>,
    )?)?;
    if snap.settings.show_mini_bar {
        let pt_hover = CheckMenuItem::with_id(
            app,
            "pet_timer_hover",
            strings.pet_timer_hover,
            true,
            snap.settings.pet_timer_display == PetTimerDisplay::Hover,
            None::<&str>,
        )?;
        let pt_always = CheckMenuItem::with_id(
            app,
            "pet_timer_always",
            strings.pet_timer_always,
            true,
            snap.settings.pet_timer_display == PetTimerDisplay::Always,
            None::<&str>,
        )?;
        let pt_hidden = CheckMenuItem::with_id(
            app,
            "pet_timer_hidden",
            strings.pet_timer_hidden,
            true,
            snap.settings.pet_timer_display == PetTimerDisplay::Hidden,
            None::<&str>,
        )?;
        let pet_timer_sub = Submenu::with_items(
            app,
            strings.pet_timer_menu,
            true,
            &[&pt_hover, &pt_always, &pt_hidden],
        )?;
        menu.append(&pet_timer_sub)?;
    }
    let t_sys = CheckMenuItem::with_id(
        app,
        "theme_system",
        strings.theme_system,
        true,
        snap.settings.theme == ThemeMode::System,
        None::<&str>,
    )?;
    let t_dark = CheckMenuItem::with_id(
        app,
        "theme_dark",
        strings.theme_dark,
        true,
        snap.settings.theme == ThemeMode::Dark,
        None::<&str>,
    )?;
    let t_light = CheckMenuItem::with_id(
        app,
        "theme_light",
        strings.theme_light,
        true,
        snap.settings.theme == ThemeMode::Light,
        None::<&str>,
    )?;
    let theme_sub = Submenu::with_items(app, strings.theme_menu, true, &[&t_sys, &t_dark, &t_light])?;
    menu.append(&theme_sub)?;
    menu.append(&MenuItem::with_id(
        app,
        "open_stats",
        strings.open_stats,
        true,
        None::<&str>,
    )?)?;
    menu.append(&MenuItem::with_id(
        app,
        "open_settings",
        strings.open_settings,
        true,
        Some("CmdOrCtrl+,"),
    )?)?;
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(
        app,
        "quit_app",
        strings.quit,
        true,
        Some("CmdOrCtrl+Q"),
    )?)?;

    Ok(menu)
}

pub const TRAY_ID: &str = "main-tray";

pub fn setup_tray(
    app: &AppHandle,
    snap: &UiSnapshot,
    on_menu_action: impl Fn(&AppHandle, &str) + Send + Sync + 'static,
) -> tauri::Result<TrayIcon> {
    let menu = build_context_menu(app, snap, false)?;
    let (title, raw_tooltip) = i18n::tray_title_and_tooltip(snap);
    #[cfg(target_os = "windows")]
    let tooltip = truncate_win32_tooltip(&raw_tooltip);
    #[cfg(not(target_os = "windows"))]
    let tooltip = raw_tooltip;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip(&tooltip)
        .show_menu_on_left_click(true)
        .on_menu_event(move |app, event| {
            on_menu_action(app, event.id().as_ref());
        });

    #[cfg(target_os = "windows")]
    {
        let taskbar_light = detect_windows_taskbar_light();
        if let Some(cache) = app.try_state::<std::sync::Mutex<TrayCache>>() {
            if let Ok(mut guard) = cache.lock() {
                guard.last_win_taskbar_light = taskbar_light;
            }
        }
        if let Some(icon) = load_tray_icon_for_taskbar(taskbar_light) {
            builder = builder.icon(icon);
        }
    }
    #[cfg(not(target_os = "windows"))]
    if let Some(icon) = load_tray_icon() {
        builder = builder.icon(icon);
    }

    #[cfg(target_os = "macos")]
    {
        builder = builder.icon_as_template(true).title(&title);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = title;

    builder.build(app)
}

pub fn update_tray(app: &AppHandle, snap: &UiSnapshot) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };
    let cache = app.state::<std::sync::Mutex<TrayCache>>();
    let (title, raw_tooltip) = i18n::tray_title_and_tooltip(snap);
    #[cfg(target_os = "windows")]
    let tooltip = truncate_win32_tooltip(&raw_tooltip);
    #[cfg(not(target_os = "windows"))]
    let tooltip = raw_tooltip;
    let sig = menu_signature(snap);

    #[cfg(target_os = "windows")]
    let mut new_win_icon_theme: Option<Option<bool>> = None;

    let (need_title, need_tooltip, need_menu) = {
        let mut guard = cache.lock().unwrap();
        let nt = guard.last_title != title;
        let ntt = guard.last_tooltip != tooltip;
        let nm = guard.last_menu_sig != sig;
        if nt {
            guard.last_title = title.clone();
        }
        if ntt {
            guard.last_tooltip = tooltip.clone();
        }
        if nm {
            guard.last_menu_sig = sig;
        }
        #[cfg(target_os = "windows")]
        {
            guard.theme_poll_counter = guard.theme_poll_counter.wrapping_add(1);
            if nm || guard.theme_poll_counter % 10 == 0 {
                let current_light = detect_windows_taskbar_light();
                if current_light != guard.last_win_taskbar_light {
                    guard.last_win_taskbar_light = current_light;
                    new_win_icon_theme = Some(current_light);
                }
            }
        }
        (nt, ntt, nm)
    };

    #[cfg(target_os = "windows")]
    if let Some(taskbar_light) = new_win_icon_theme {
        if let Some(icon) = load_tray_icon_for_taskbar(taskbar_light) {
            let _ = tray.set_icon(Some(icon));
        }
    }

    if need_title {
        #[cfg(target_os = "macos")]
        let _ = tray.set_title(Some(&title));
    }
    if need_tooltip {
        let _ = tray.set_tooltip(Some(&tooltip));
    }
    if need_menu {
        if let Ok(menu) = build_context_menu(app, snap, false) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::PersistedStore;
    use crate::state::AppEngine;
    use chrono::NaiveDate;

    #[test]
    fn win32_tooltip_truncation_respects_utf16_127_limit() {
        let short = "SitReminder · Sitting 12:00\nToday: 1 stand · 10 min";
        assert_eq!(truncate_win32_tooltip(short), short);

        let long_ascii = "a".repeat(200);
        let t_ascii = truncate_win32_tooltip(&long_ascii);
        assert!(t_ascii.encode_utf16().count() <= 127);
        assert!(t_ascii.ends_with('…'));

        // Emoji uses 2 UTF-16 code units (surrogate pair)
        let long_emoji = "🐾".repeat(80);
        let t_emoji = truncate_win32_tooltip(&long_emoji);
        assert!(t_emoji.encode_utf16().count() <= 127);
        assert!(t_emoji.ends_with('…'));
    }

    #[test]
    fn menu_signature_tracks_date_and_shortcut_changes() {
        let mut store = PersistedStore::default();
        store.onboarding_completed = true;
        let mut engine = AppEngine::new(store, 1000.0);

        let d1 = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let d2 = NaiveDate::from_ymd_opt(2026, 12, 17).unwrap();
        let sig1 = menu_signature(&engine.snapshot(1000.0, d1));
        let sig2 = menu_signature(&engine.snapshot(1000.0, d2));
        assert_ne!(sig1, sig2, "midnight date rollover must invalidate tray menu");

        engine.shortcut_registered = false;
        let sig3 = menu_signature(&engine.snapshot(1000.0, d2));
        assert_ne!(sig2, sig3, "shortcut state change must invalidate tray menu");

        engine.set_pet_timer_display(PetTimerDisplay::Always);
        let sig4 = menu_signature(&engine.snapshot(1000.0, d2));
        assert_ne!(sig3, sig4, "pet timer display change must invalidate tray menu");
    }
}
