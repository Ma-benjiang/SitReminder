mod fullscreen;
mod i18n;
mod idle;
mod model;
mod power;
mod sound;
mod state;
mod storage;
mod tray;
mod windows;

use crate::model::{
    Language, PetDockEdge, PetDockStatePayload, PetTimerDisplay, Phase, SettingsData, ThemeMode,
    ToastPayload, UiSnapshot,
};
use crate::state::{AppEngine, SideEffect};
use crate::tray::TrayCache;
use crate::windows::WindowTracker;
use chrono::Local;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, RunEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt as AutostartExt};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_notification::{NotificationExt, PermissionState};

pub struct SharedRuntime {
    pub engine: Mutex<AppEngine>,
    pub persist_lock: Mutex<()>,
    pub config_dir: PathBuf,
    pub should_quit: AtomicBool,
    pub last_tick_ts: Mutex<f64>,
    pub last_persist_ts: Mutex<f64>,
    pub _app_activity: power::AppActivityGuard,
}

fn now_unix_secs() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn refresh_autostart_flag(app: &AppHandle, engine: &mut AppEngine) {
    engine.launch_at_login = app.autolaunch().is_enabled().unwrap_or(false);
}

fn persist_now(rt: &SharedRuntime, force: bool) {
    let _io = rt.persist_lock.lock().unwrap();
    let store = {
        let mut guard = rt.engine.lock().unwrap();
        if !force && !guard.store_dirty {
            return;
        }
        guard.store_dirty = false;
        guard.store.clone()
    };
    if let Err(err) = storage::save_store(&rt.config_dir, &store) {
        eprintln!("Failed to persist store: {err}");
        if let Ok(mut guard) = rt.engine.lock() {
            guard.store_dirty = true;
        }
    }
}

fn emit_state(app: &AppHandle, snap: &UiSnapshot, tracker: &WindowTracker, force_all: bool) {
    if force_all {
        let _ = app.emit("state-updated", snap);
        return;
    }
    if tracker.minibar_ready.load(Ordering::SeqCst)
        && !tracker.pet_suppressed_by_prompt.load(Ordering::SeqCst)
    {
        let _ = app.emit_to("minibar", "state-updated", snap);
    }
    if tracker.prompt_visible.load(Ordering::SeqCst) {
        let _ = app.emit_to("prompt", "state-updated", snap);
    }
    if app
        .get_webview_window("main")
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false)
    {
        let _ = app.emit_to("main", "state-updated", snap);
    }
}

fn execute_effects(app: &AppHandle, effects: Vec<SideEffect>) {
    let rt = app.state::<SharedRuntime>();
    let tracker = app.state::<WindowTracker>();
    let mut need_persist = false;
    let mut need_sync_minibar = false;
    let mut need_sync_theme: Option<ThemeMode> = None;
    let mut need_sync_language: Option<Language> = None;
    let mut prompt_action: Option<bool> = None;

    for eff in &effects {
        match eff {
            SideEffect::ShowPrompt => prompt_action = Some(true),
            SideEffect::HidePrompt => prompt_action = Some(false),
            _ => {}
        }
    }

    for eff in effects {
        match eff {
            SideEffect::PlaySound(kind) => sound::play(kind),
            SideEffect::Beep => sound::beep(),
            SideEffect::ShowPrompt | SideEffect::HidePrompt => {}
            SideEffect::ShowToast(payload) => windows::show_toast(app, payload, &tracker),
            SideEffect::SendNotificationOrToast {
                notify_title,
                fallback_toast,
            } => {
                let granted = match app.notification().permission_state() {
                    Ok(PermissionState::Granted) => true,
                    Ok(PermissionState::Prompt | PermissionState::PromptWithRationale) => matches!(
                        app.notification().request_permission(),
                        Ok(PermissionState::Granted)
                    ),
                    _ => false,
                };
                let sent = granted
                    && app
                        .notification()
                        .builder()
                        .title(&notify_title)
                        .body(&fallback_toast.body)
                        .show()
                        .is_ok();
                if !sent {
                    windows::show_toast(app, fallback_toast, &tracker);
                }
            }
            SideEffect::SyncMiniBar => need_sync_minibar = true,
            SideEffect::SyncTheme(mode) => need_sync_theme = Some(mode),
            SideEffect::SyncLanguage(lang) => need_sync_language = Some(lang),
            SideEffect::Persist => need_persist = true,
        }
    }

    match prompt_action {
        Some(true) => windows::show_prompt(app, &tracker),
        Some(false) => {
            let restore_pet = {
                let guard = rt.engine.lock().unwrap();
                guard.store.settings.show_mini_bar
                    && guard.store.onboarding_completed
                    && !guard.fullscreen_busy
            };
            windows::hide_prompt(app, restore_pet, &tracker);
        }
        None => {}
    }

    if let Some(mode) = need_sync_theme {
        windows::sync_theme(app, mode);
    }

    if let Some(lang) = need_sync_language {
        windows::sync_language(app, lang);
    }

    if need_sync_minibar {
        let (show, pos, edge, auto_hide) = {
            let guard = rt.engine.lock().unwrap();
            (
                guard.store.settings.show_mini_bar
                    && guard.store.onboarding_completed
                    && !guard.fullscreen_busy,
                guard.store.mini_bar_pos,
                guard.store.pet_dock_edge,
                guard.store.settings.pet_edge_auto_hide,
            )
        };
        windows::sync_minibar_visibility(app, show, pos, edge, auto_hide, &tracker);
    }

    if need_persist {
        persist_now(&rt, true);
    }
}

fn publish_snapshot(app: &AppHandle) {
    let rt = app.state::<SharedRuntime>();
    let tracker = app.state::<WindowTracker>();
    let now = now_unix_secs();
    let today = storage::today_date_local();
    let snap = {
        let guard = rt.engine.lock().unwrap();
        guard.snapshot(now, today)
    };
    tray::update_tray(app, &snap);
    emit_state(app, &snap, &tracker, true);
}

fn emit_state_to_minibar(app: &AppHandle) {
    let rt = app.state::<SharedRuntime>();
    let now = now_unix_secs();
    let today = storage::today_date_local();
    let snap = {
        let guard = rt.engine.lock().unwrap();
        guard.snapshot(now, today)
    };
    let _ = app.emit_to("minibar", "state-updated", &snap);
}

fn run_engine_op<F>(app: &AppHandle, op: F) -> UiSnapshot
where
    F: FnOnce(&mut AppEngine, f64) -> Vec<SideEffect>,
{
    let rt = app.state::<SharedRuntime>();
    let tracker = app.state::<WindowTracker>();
    let now = now_unix_secs();
    let today = storage::today_date_local();
    let (effects, snap) = {
        let mut guard = rt.engine.lock().unwrap();
        let fx = op(&mut guard, now);
        let snap = guard.snapshot(now, today);
        (fx, snap)
    };
    execute_effects(app, effects);
    tray::update_tray(app, &snap);
    emit_state(app, &snap, &tracker, true);
    snap
}

fn handle_menu_id(app: &AppHandle, id: &str) {
    let today = storage::today_date_local();
    match id {
        "start_work" => {
            run_engine_op(app, |e, _| e.begin_work());
        }
        "toggle_pause" => {
            run_engine_op(app, |e, _| e.toggle_pause());
        }
        "stand_now" | "stand_up" => {
            run_engine_op(app, |e, now| e.start_standing(now, today));
        }
        "reset_sitting" => {
            run_engine_op(app, |e, _| e.reset_sitting());
        }
        "sit_5" => {
            run_engine_op(app, |e, _| e.extend_sitting(5.0, true));
        }
        "sit_10" => {
            run_engine_op(app, |e, _| e.extend_sitting(10.0, true));
        }
        "confirm_sit" => {
            run_engine_op(app, |e, now| e.confirm_sit_down(now, today));
        }
        "stand_more_5" => {
            run_engine_op(app, |e, _| e.stand_more(5.0));
        }
        "suspend_30" => {
            run_engine_op(app, |e, now| e.suspend(30.0, now, today));
        }
        "suspend_60" => {
            run_engine_op(app, |e, now| e.suspend(60.0, now, today));
        }
        "suspend_120" => {
            run_engine_op(app, |e, now| e.suspend(120.0, now, today));
        }
        "suspend_tomorrow" => {
            let local_now = Local::now();
            run_engine_op(app, |e, _| e.suspend_until_tomorrow(local_now));
        }
        "extend_suspend_30" => {
            run_engine_op(app, |e, _| e.extend_suspend(30.0));
        }
        "resume_suspend" => {
            run_engine_op(app, |e, now| e.resume_from_suspension(false, now));
        }
        "toggle_mini_bar" => {
            run_engine_op(app, |e, _| e.toggle_mini_bar());
        }
        "pet_timer_hover" => {
            run_engine_op(app, |e, _| e.set_pet_timer_display(PetTimerDisplay::Hover));
        }
        "pet_timer_always" => {
            run_engine_op(app, |e, _| e.set_pet_timer_display(PetTimerDisplay::Always));
        }
        "pet_timer_hidden" => {
            run_engine_op(app, |e, _| e.set_pet_timer_display(PetTimerDisplay::Hidden));
        }
        "theme_system" => {
            run_engine_op(app, |e, _| e.set_theme(ThemeMode::System));
        }
        "theme_dark" => {
            run_engine_op(app, |e, _| e.set_theme(ThemeMode::Dark));
        }
        "theme_light" => {
            run_engine_op(app, |e, _| e.set_theme(ThemeMode::Light));
        }
        "open_stats" => {
            open_main(app, "stats");
            publish_snapshot(app);
        }
        "open_settings" => {
            open_main(app, "settings");
            publish_snapshot(app);
        }
        "quit_app" => {
            let rt = app.state::<SharedRuntime>();
            let tracker = app.state::<WindowTracker>();
            rt.should_quit.store(true, Ordering::SeqCst);
            tracker.wake_dock_watcher();
            persist_now(&rt, true);
            app.exit(0);
        }
        _ => {}
    }
}

fn current_appearance(app: &AppHandle) -> (ThemeMode, Language) {
    let rt = app.state::<SharedRuntime>();
    let guard = rt.engine.lock().unwrap();
    (guard.store.settings.theme, guard.store.settings.language)
}

fn finalize_main_hide(app: &AppHandle) {
    let should_complete = {
        let rt = app.state::<SharedRuntime>();
        let guard = rt.engine.lock().unwrap();
        !guard.store.onboarding_completed || guard.prompt_preview
    };
    if should_complete {
        let _ = run_engine_op(app, |e, _| e.complete_onboarding());
    }
}

fn open_main(app: &AppHandle, tab: &str) {
    let (mode, lang) = {
        let rt = app.state::<SharedRuntime>();
        let mut guard = rt.engine.lock().unwrap();
        refresh_autostart_flag(app, &mut guard);
        (guard.store.settings.theme, guard.store.settings.language)
    };
    windows::open_main_window(app, tab, mode, lang, |app_h| {
        finalize_main_hide(app_h);
    });
}

fn toggle_autostart_internal(app: &AppHandle) -> bool {
    let al = app.autolaunch();
    let current = al.is_enabled().unwrap_or(false);
    let res = if current { al.disable() } else { al.enable() };
    if res.is_err() {
        let tracker = app.state::<WindowTracker>();
        let (_, lang) = current_appearance(app);
        windows::show_toast(
            app,
            ToastPayload {
                title: i18n::autostart_error_title(lang),
                body: i18n::autostart_error_body(lang),
                seconds: 6,
                variant: "muted".into(),
            },
            &tracker,
        );
    }
    al.is_enabled().unwrap_or(current)
}

#[tauri::command]
fn get_state(app: AppHandle) -> UiSnapshot {
    let rt = app.state::<SharedRuntime>();
    let now = now_unix_secs();
    let today = storage::today_date_local();
    let guard = rt.engine.lock().unwrap();
    guard.snapshot(now, today)
}

#[tauri::command]
fn get_latest_toast(app: AppHandle) -> Option<ToastPayload> {
    let tracker = app.state::<WindowTracker>();
    tracker.latest_toast.lock().ok().and_then(|g| g.clone())
}

#[tauri::command]
fn start_work(app: AppHandle) -> UiSnapshot {
    run_engine_op(&app, |e, _| e.begin_work())
}

#[tauri::command]
fn toggle_pause(app: AppHandle) -> UiSnapshot {
    run_engine_op(&app, |e, _| e.toggle_pause())
}

#[tauri::command]
fn start_standing(app: AppHandle) -> UiSnapshot {
    let today = storage::today_date_local();
    run_engine_op(&app, |e, now| e.start_standing(now, today))
}

#[tauri::command]
fn confirm_sit_down(app: AppHandle) -> UiSnapshot {
    let today = storage::today_date_local();
    run_engine_op(&app, |e, now| e.confirm_sit_down(now, today))
}

#[tauri::command]
fn extend_sitting(app: AppHandle, minutes: f64) -> UiSnapshot {
    run_engine_op(&app, |e, _| e.extend_sitting(minutes, true))
}

#[tauri::command]
fn stand_more(app: AppHandle, minutes: f64) -> UiSnapshot {
    run_engine_op(&app, |e, _| e.stand_more(minutes))
}

#[tauri::command]
fn reset_sitting(app: AppHandle) -> UiSnapshot {
    run_engine_op(&app, |e, _| e.reset_sitting())
}

#[tauri::command]
fn suspend_minutes(app: AppHandle, minutes: f64) -> UiSnapshot {
    let today = storage::today_date_local();
    run_engine_op(&app, |e, now| e.suspend(minutes, now, today))
}

#[tauri::command]
fn suspend_until_tomorrow(app: AppHandle) -> UiSnapshot {
    let local_now = Local::now();
    run_engine_op(&app, |e, _| e.suspend_until_tomorrow(local_now))
}

#[tauri::command]
fn extend_suspend(app: AppHandle, minutes: f64) -> UiSnapshot {
    run_engine_op(&app, |e, _| e.extend_suspend(minutes))
}

#[tauri::command]
fn resume_suspension(app: AppHandle) -> UiSnapshot {
    run_engine_op(&app, |e, now| e.resume_from_suspension(false, now))
}

#[tauri::command]
fn update_settings(app: AppHandle, settings: SettingsData) -> UiSnapshot {
    run_engine_op(&app, |e, now| e.update_settings(settings, now))
}

#[tauri::command]
fn reset_recommended_settings(app: AppHandle) -> UiSnapshot {
    run_engine_op(&app, |e, now| e.reset_recommended_settings(now))
}

#[tauri::command]
fn toggle_mini_bar(app: AppHandle) -> UiSnapshot {
    run_engine_op(&app, |e, _| e.toggle_mini_bar())
}

fn complete_onboarding_internal(app: &AppHandle) -> UiSnapshot {
    let first_time = {
        let rt = app.state::<SharedRuntime>();
        let guard = rt.engine.lock().unwrap();
        !guard.store.onboarding_completed
    };
    if first_time {
        windows::hide_main_window(app);
    }
    run_engine_op(app, |e, _| e.complete_onboarding())
}

#[tauri::command]
fn complete_onboarding(app: AppHandle) -> UiSnapshot {
    complete_onboarding_internal(&app)
}

#[tauri::command]
fn toggle_autostart(app: AppHandle) -> UiSnapshot {
    let enabled = toggle_autostart_internal(&app);
    let rt = app.state::<SharedRuntime>();
    let tracker = app.state::<WindowTracker>();
    let now = now_unix_secs();
    let today = storage::today_date_local();
    let snap = {
        let mut guard = rt.engine.lock().unwrap();
        guard.launch_at_login = enabled;
        guard.snapshot(now, today)
    };
    tray::update_tray(&app, &snap);
    emit_state(&app, &snap, &tracker, true);
    snap
}

#[tauri::command]
fn open_stats(app: AppHandle) {
    open_main(&app, "stats");
    publish_snapshot(&app);
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    open_main(&app, "settings");
    publish_snapshot(&app);
}

#[tauri::command]
fn hide_main_window(app: AppHandle) {
    windows::hide_main_window(&app);
    finalize_main_hide(&app);
}

#[tauri::command]
fn trigger_test_prompt(app: AppHandle) -> UiSnapshot {
    run_engine_op(&app, |e, _| e.trigger_test_prompt())
}

#[tauri::command]
fn dismiss_prompt_card(app: AppHandle) -> UiSnapshot {
    run_engine_op(&app, |e, now| e.dismiss_prompt_card(now))
}

#[tauri::command]
fn set_prompt_hovered(app: AppHandle, hovered: bool) {
    let rt = app.state::<SharedRuntime>();
    let now = now_unix_secs();
    let today = storage::today_date_local();
    let snap = {
        let mut guard = rt.engine.lock().unwrap();
        guard.set_prompt_hovered(hovered, now);
        guard.snapshot(now, today)
    };
    let _ = app.emit_to("prompt", "state-updated", &snap);
}

#[tauri::command]
fn popup_minibar_menu(app: AppHandle) {
    let Some(win) = app.get_webview_window("minibar") else {
        return;
    };
    let tracker = app.state::<WindowTracker>();
    windows::set_pet_menu_open(&app, true, &tracker);
    let snap = get_state(app.clone());
    if let Ok(menu) = tray::build_context_menu(&app, &snap, true) {
        let _ = win.popup_menu(&menu);
    }
    windows::set_pet_menu_open(&app, false, &tracker);
}

#[tauri::command]
fn get_pet_dock_state(app: AppHandle) -> PetDockStatePayload {
    let tracker = app.state::<WindowTracker>();
    windows::current_pet_dock_state(&tracker)
}

#[tauri::command]
fn pet_drag_start(app: AppHandle) {
    let tracker = app.state::<WindowTracker>();
    windows::begin_pet_drag(&app, &tracker);
}

#[tauri::command]
fn pet_pointer_enter(app: AppHandle) {
    let tracker = app.state::<WindowTracker>();
    windows::set_pet_pointer_inside(&app, true, &tracker);
    emit_state_to_minibar(&app);
}

#[tauri::command]
fn pet_pointer_leave(app: AppHandle) {
    let tracker = app.state::<WindowTracker>();
    windows::set_pet_pointer_inside(&app, false, &tracker);
}

#[tauri::command]
fn toggle_stand_sit(app: AppHandle) -> UiSnapshot {
    let today = storage::today_date_local();
    run_engine_op(&app, |e, now| e.toggle_stand_sit(now, today))
}

#[tauri::command]
fn get_custom_pet_sprite(app: AppHandle) -> tauri::ipc::Response {
    let rt = app.state::<SharedRuntime>();
    let bytes = storage::load_custom_pet_bytes(&rt.config_dir).unwrap_or_default();
    tauri::ipc::Response::new(bytes)
}

#[tauri::command]
fn import_custom_pet_sprite(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<UiSnapshot, String> {
    let png_bytes = match request.body() {
        tauri::ipc::InvokeBody::Raw(bytes) => bytes.as_slice(),
        tauri::ipc::InvokeBody::Json(_) => return Err("Expected binary PNG payload".into()),
    };
    let rt = app.state::<SharedRuntime>();
    storage::save_custom_pet_bytes(&rt.config_dir, png_bytes)?;
    let snap = run_engine_op(&app, |e, _| e.set_use_custom_pet(true));
    let _ = app.emit("pet-sprite-updated", ());
    Ok(snap)
}

#[tauri::command]
fn reset_custom_pet_sprite(app: AppHandle) -> UiSnapshot {
    let rt = app.state::<SharedRuntime>();
    storage::delete_custom_pet(&rt.config_dir);
    let snap = run_engine_op(&app, |e, _| e.set_use_custom_pet(false));
    let _ = app.emit("pet-sprite-updated", ());
    snap
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    handle_menu_id(&app, "quit_app");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let rt = app.state::<SharedRuntime>();
            let tracker = app.state::<WindowTracker>();
            let (onboarding_done, show, pos, edge, auto_hide, fullscreen_busy) = {
                let guard = rt.engine.lock().unwrap();
                (
                    guard.store.onboarding_completed,
                    guard.store.settings.show_mini_bar,
                    guard.store.mini_bar_pos,
                    guard.store.pet_dock_edge,
                    guard.store.settings.pet_edge_auto_hide,
                    guard.fullscreen_busy,
                )
            };
            if !onboarding_done {
                open_main(app, "onboarding");
                publish_snapshot(app);
                return;
            }
            if show && !fullscreen_busy {
                windows::sync_minibar_visibility(app, true, pos, edge, auto_hide, &tracker);
            }
            open_main(app, "stats");
            publish_snapshot(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        let today = storage::today_date_local();
                        run_engine_op(app, |e, now| e.handle_shortcut(now, today));
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            get_state,
            get_latest_toast,
            start_work,
            toggle_pause,
            start_standing,
            confirm_sit_down,
            extend_sitting,
            stand_more,
            reset_sitting,
            suspend_minutes,
            suspend_until_tomorrow,
            extend_suspend,
            resume_suspension,
            update_settings,
            reset_recommended_settings,
            toggle_mini_bar,
            complete_onboarding,
            toggle_autostart,
            open_stats,
            open_settings,
            hide_main_window,
            trigger_test_prompt,
            dismiss_prompt_card,
            set_prompt_hovered,
            popup_minibar_menu,
            get_pet_dock_state,
            pet_drag_start,
            pet_pointer_enter,
            pet_pointer_leave,
            toggle_stand_sit,
            get_custom_pet_sprite,
            import_custom_pet_sprite,
            reset_custom_pet_sprite,
            quit_app
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let config_dir = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("sitreminder"));
            let mut store = storage::load_store(&config_dir);
            store.settings.pet_preset = state::sanitize_pet_preset(&store.settings.pet_preset);
            if store.settings.use_custom_pet && storage::load_custom_pet_bytes(&config_dir).is_none() {
                store.settings.use_custom_pet = false;
            }
            let now = now_unix_secs();
            let mut engine = AppEngine::new(store, now);
            engine.launch_at_login = app.autolaunch().is_enabled().unwrap_or(false);

            let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyS);
            let shortcut_ok = match app.global_shortcut().register(shortcut) {
                Ok(()) => true,
                Err(err) => {
                    eprintln!("Global shortcut registration warning: {err}");
                    false
                }
            };
            engine.shortcut_registered = shortcut_ok;

            let initial_snap = engine.snapshot(now, storage::today_date_local());

            app.manage(SharedRuntime {
                engine: Mutex::new(engine),
                persist_lock: Mutex::new(()),
                config_dir,
                should_quit: AtomicBool::new(false),
                last_tick_ts: Mutex::new(now),
                last_persist_ts: Mutex::new(now),
                _app_activity: power::AppActivityGuard::begin(),
            });
            app.manage(WindowTracker::default());
            app.manage(Mutex::new(TrayCache::default()));

            let handle = app.handle().clone();

            let _tray = tray::setup_tray(&handle, &initial_snap, |app_h, id| {
                handle_menu_id(app_h, id);
            })?;
            tray::update_tray(&handle, &initial_snap);

            let dock_handle = handle.clone();
            std::thread::spawn(move || loop {
                let rt = dock_handle.state::<SharedRuntime>();
                if rt.should_quit.load(Ordering::SeqCst) {
                    break;
                }
                let tracker = dock_handle.state::<WindowTracker>();
                let (auto_hide, force_expanded, pet_visible, away) = {
                    let guard = rt.engine.lock().unwrap();
                    let force = guard.phase == Phase::Prompted
                        || guard.prompt_preview
                        || (guard.phase == Phase::Standing && guard.sit_prompted);
                    let visible = guard.store.settings.show_mini_bar
                        && guard.store.onboarding_completed
                        && !guard.fullscreen_busy
                        && !tracker.prompt_visible.load(Ordering::SeqCst);
                    (guard.store.settings.pet_edge_auto_hide, force, visible, guard.away)
                };
                let (edge_active, dragging) = {
                    let dock = tracker.pet_dock.lock().unwrap();
                    (dock.edge != PetDockEdge::None, dock.dragging)
                };

                if !pet_visible || (!edge_active && !dragging) || (away && !dragging) {
                    tracker.wait_dock_watcher(std::time::Duration::from_millis(500));
                    continue;
                }

                tracker.wait_dock_watcher(std::time::Duration::from_millis(85));

                if rt.should_quit.load(Ordering::SeqCst) {
                    break;
                }
                let is_mouse_down = idle::is_left_mouse_down();
                let step_res = windows::step_pet_dock_watcher(
                    &dock_handle,
                    auto_hide,
                    force_expanded,
                    pet_visible,
                    is_mouse_down,
                    &tracker,
                );
                if step_res.expanded {
                    emit_state_to_minibar(&dock_handle);
                }
                if let Some((new_edge, new_pos)) = step_res.persisted {
                    {
                        let mut guard = rt.engine.lock().unwrap();
                        guard.store.pet_dock_edge = new_edge;
                        guard.store.mini_bar_pos = Some(new_pos);
                        guard.store_dirty = true;
                    }
                    persist_now(&rt, true);
                }
            });

            let tick_handle = handle.clone();
            std::thread::spawn(move || {
                let mut last_emit_key = String::new();
                let mut tick_count: u64 = 0;
                let mut cached_fullscreen = false;
                let mut last_cursor_pos: Option<(f64, f64)> = None;
                let mut last_cursor_move_ts =
                    now_unix_secs() - idle::seconds_since_last_input();
                let mut locked_since: Option<(f64, f64)> = None;
                let mut last_unlocked_idle: f64 = 0.0;
                loop {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                    let rt = tick_handle.state::<SharedRuntime>();
                    if rt.should_quit.load(Ordering::SeqCst) {
                        break;
                    }

                    let now = now_unix_secs();
                    let dt = {
                        let mut last = rt.last_tick_ts.lock().unwrap();
                        let delta = now - *last;
                        *last = now;
                        delta
                    };
                    let workstation_locked = idle::is_workstation_locked();
                    let idle_secs = if workstation_locked {
                        let (lock_start, pre_lock_idle) =
                            *locked_since.get_or_insert((now, last_unlocked_idle));
                        last_cursor_pos = None;
                        pre_lock_idle + (now - lock_start).max(0.0)
                    } else {
                        if locked_since.take().is_some() {
                            last_cursor_move_ts = now;
                            last_cursor_pos = None;
                        }
                        let hardware_idle = idle::seconds_since_last_input();
                        if let Ok(cpos) = tick_handle.cursor_position() {
                            let moved = last_cursor_pos.is_some_and(|(px, py)| {
                                (cpos.x - px).abs() > 2.0 || (cpos.y - py).abs() > 2.0
                            });
                            if moved {
                                last_cursor_move_ts = now;
                            }
                            last_cursor_pos = Some((cpos.x, cpos.y));
                        } else {
                            last_cursor_pos = None;
                        }
                        let computed = hardware_idle.min((now - last_cursor_move_ts).max(0.0));
                        last_unlocked_idle = computed;
                        computed
                    };

                    if tick_count % 4 == 0 {
                        let check_fs = {
                            let guard = rt.engine.lock().unwrap();
                            guard.store.settings.pause_in_fullscreen
                        };
                        cached_fullscreen = if check_fs {
                            fullscreen::is_fullscreen_busy()
                        } else {
                            false
                        };
                    }
                    tick_count = tick_count.wrapping_add(1);

                    let today = storage::today_date_local();

                    let (effects, snap) = {
                        let mut guard = rt.engine.lock().unwrap();
                        let fx = guard.tick_with_lock(
                            now,
                            dt,
                            idle_secs,
                            cached_fullscreen,
                            workstation_locked,
                            today,
                        );
                        let snap = guard.snapshot(now, today);
                        (fx, snap)
                    };

                    let tracker = tick_handle.state::<WindowTracker>();
                    let has_effects = !effects.is_empty();
                    execute_effects(&tick_handle, effects);
                    tray::update_tray(&tick_handle, &snap);

                    let dismiss_sec = snap
                        .prompt_auto_dismiss_ratio
                        .map(|r| (r * 90.0).round() as i32);
                    let emit_key = format!(
                        "{:?}|{}|{}|{}|{}|{:?}|{}|{}|{}|{}|{}|{}|{}|{}",
                        snap.phase,
                        snap.away,
                        snap.sit_prompted,
                        snap.prompt_preview,
                        snap.prompt_hovered,
                        dismiss_sec,
                        snap.fullscreen_busy,
                        snap.work_clock,
                        snap.overtime_clock,
                        snap.stand_clock,
                        snap.suspend_text,
                        snap.today.rounds,
                        snap.today.stand_minutes,
                        snap.today.sit_minutes,
                    );
                    if has_effects || emit_key != last_emit_key || tick_count % 20 == 0 {
                        last_emit_key = emit_key;
                        emit_state(&tick_handle, &snap, &tracker, has_effects);
                    }

                    let should_periodic_persist = {
                        let mut last_p = rt.last_persist_ts.lock().unwrap();
                        if now - *last_p >= 15.0 {
                            *last_p = now;
                            true
                        } else {
                            false
                        }
                    };
                    if should_periodic_persist {
                        persist_now(&rt, false);
                    }
                }
            });

            Ok(())
        });

    let app = builder
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app_handle, event| match event {
        RunEvent::Ready => {
            let tracker = app_handle.state::<WindowTracker>();
            if tracker.overlays_initialized.swap(true, Ordering::SeqCst) {
                return;
            }
            let rt = app_handle.state::<SharedRuntime>();
            let (
                onboarding_completed,
                show_minibar,
                saved_pos,
                saved_edge,
                auto_hide,
                initial_theme,
                initial_lang,
                fullscreen_busy,
            ) = {
                let guard = rt.engine.lock().unwrap();
                (
                    guard.store.onboarding_completed,
                    guard.store.settings.show_mini_bar,
                    guard.store.mini_bar_pos,
                    guard.store.pet_dock_edge,
                    guard.store.settings.pet_edge_auto_hide,
                    guard.store.settings.theme,
                    guard.store.settings.language,
                    guard.fullscreen_busy,
                )
            };

            let app_for_move = app_handle.clone();
            windows::init_overlay_windows(
                app_handle,
                initial_theme,
                initial_lang,
                move |pos, scale| {
                    let tracker = app_for_move.state::<WindowTracker>();
                    if let Some(new_pos) = windows::handle_pet_moved(pos, scale, &tracker) {
                        let rt = app_for_move.state::<SharedRuntime>();
                        let mut guard = rt.engine.lock().unwrap();
                        guard.store.mini_bar_pos = Some(new_pos);
                        guard.store_dirty = true;
                    }
                },
            );

            if onboarding_completed {
                windows::sync_minibar_visibility(
                    app_handle,
                    show_minibar && !fullscreen_busy,
                    saved_pos,
                    saved_edge,
                    auto_hide,
                    &tracker,
                );
                if std::env::args().any(|a| a == "--stats") {
                    open_main(app_handle, "stats");
                }
            } else {
                open_main(app_handle, "onboarding");
            }
        }
        RunEvent::ExitRequested { api, .. } => {
            let rt = app_handle.state::<SharedRuntime>();
            if !rt.should_quit.load(Ordering::SeqCst) {
                api.prevent_exit();
            } else {
                let tracker = app_handle.state::<WindowTracker>();
                tracker.wake_dock_watcher();
                persist_now(&rt, true);
            }
        }
        _ => {}
    });
}
