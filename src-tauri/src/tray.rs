use crate::i18n;
use crate::model::{Phase, ThemeMode, UiSnapshot};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};

#[derive(Default)]
pub struct TrayCache {
    pub last_title: String,
    pub last_tooltip: String,
    pub last_menu_sig: String,
}

#[cfg(target_os = "macos")]
fn load_tray_icon() -> Option<Image<'static>> {
    Image::from_bytes(include_bytes!("../icons/tray-icon.png")).ok()
}

#[cfg(not(target_os = "macos"))]
fn load_tray_icon() -> Option<Image<'static>> {
    Image::from_bytes(include_bytes!("../icons/tray-icon-win.png")).ok()
}

pub fn menu_signature(snap: &UiSnapshot) -> String {
    format!(
        "{:?}|{}|{}|{}|{:?}|{:?}|{}|{}|{}",
        snap.phase,
        snap.away,
        snap.sit_prompted,
        snap.settings.show_mini_bar,
        snap.settings.theme,
        snap.settings.language,
        snap.today.rounds,
        snap.today.stand_minutes,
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
    let (title, tooltip) = i18n::tray_title_and_tooltip(snap);

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip(&tooltip)
        .show_menu_on_left_click(true)
        .on_menu_event(move |app, event| {
            on_menu_action(app, event.id().as_ref());
        })
        .on_tray_icon_event(|_tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                // Menu opens automatically via show_menu_on_left_click(true)
            }
        });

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
    let (title, tooltip) = i18n::tray_title_and_tooltip(snap);
    let sig = menu_signature(snap);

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
        (nt, ntt, nm)
    };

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
