use crate::i18n;
use crate::model::{Language, MiniBarPosition, ThemeMode, ToastPayload};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use tauri::{
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, Theme, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri::window::Color;

pub const MINIBAR_W: f64 = 296.0;
pub const MINIBAR_H: f64 = 40.0;
pub const PROMPT_W: f64 = 352.0;
pub const PROMPT_H: f64 = 148.0;
pub const TOAST_W: f64 = 352.0;
pub const TOAST_H: f64 = 76.0;
pub const MAIN_W: f64 = 500.0;
pub const MAIN_H: f64 = 708.0;

pub struct WindowTracker {
    pub latest_toast: Mutex<Option<ToastPayload>>,
    pub toast_seq: AtomicU64,
    pub minibar_ready: AtomicBool,
}

impl Default for WindowTracker {
    fn default() -> Self {
        Self {
            latest_toast: Mutex::new(None),
            toast_seq: AtomicU64::new(0),
            minibar_ready: AtomicBool::new(false),
        }
    }
}

fn find_monitor_for_point(app: &AppHandle, x: i32, y: i32, w: i32, h: i32) -> Option<Monitor> {
    if let Ok(monitors) = app.available_monitors() {
        for m in monitors {
            let wa = m.work_area();
            let mx1 = wa.position.x;
            let my1 = wa.position.y;
            let mx2 = mx1 + wa.size.width as i32;
            let my2 = my1 + wa.size.height as i32;
            let rx2 = x + w;
            let ry2 = y + h;
            if x < mx2 && rx2 > mx1 && y < my2 && ry2 > my1 {
                return Some(m);
            }
        }
    }
    app.primary_monitor().ok().flatten()
}

pub fn clamp_to_monitor(
    app: &AppHandle,
    x: i32,
    y: i32,
    logical_w: f64,
    logical_h: f64,
) -> PhysicalPosition<i32> {
    let primary = app.primary_monitor().ok().flatten();
    let default_scale = primary.as_ref().map(|m| m.scale_factor()).unwrap_or(1.0);
    let est_w = (logical_w * default_scale).round() as i32;
    let est_h = (logical_h * default_scale).round() as i32;

    if let Some(m) = find_monitor_for_point(app, x, y, est_w, est_h) {
        let scale = m.scale_factor();
        let wa = m.work_area();
        let phys_w = (logical_w * scale).round() as i32;
        let phys_h = (logical_h * scale).round() as i32;
        let pad = (4.0 * scale).round() as i32;
        let min_x = wa.position.x + pad;
        let max_x = (wa.position.x + wa.size.width as i32 - phys_w - pad).max(min_x);
        let min_y = wa.position.y + pad;
        let max_y = (wa.position.y + wa.size.height as i32 - phys_h - pad).max(min_y);
        PhysicalPosition::new(x.clamp(min_x, max_x), y.clamp(min_y, max_y))
    } else {
        PhysicalPosition::new(x, y)
    }
}

fn position_bottom_right(
    app: &AppHandle,
    win: &WebviewWindow,
    logical_w: f64,
    logical_h: f64,
    right_margin: f64,
    bottom_margin: f64,
) {
    if let Ok(Some(m)) = app.primary_monitor() {
        let scale = m.scale_factor();
        let wa = m.work_area();
        let phys_w = (logical_w * scale).round() as i32;
        let phys_h = (logical_h * scale).round() as i32;
        let mx = (right_margin * scale).round() as i32;
        let my = (bottom_margin * scale).round() as i32;
        let x = wa.position.x + wa.size.width as i32 - phys_w - mx;
        let y = wa.position.y + wa.size.height as i32 - phys_h - my;
        let _ = win.set_size(PhysicalSize::new(phys_w as u32, phys_h as u32));
        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
}

fn position_top_right(
    app: &AppHandle,
    win: &WebviewWindow,
    logical_w: f64,
    logical_h: f64,
    right_margin: f64,
    top_margin: f64,
) {
    if let Ok(Some(m)) = app.primary_monitor() {
        let scale = m.scale_factor();
        let wa = m.work_area();
        let phys_w = (logical_w * scale).round() as i32;
        let phys_h = (logical_h * scale).round() as i32;
        let mx = (right_margin * scale).round() as i32;
        let my = (top_margin * scale).round() as i32;
        let x = wa.position.x + wa.size.width as i32 - phys_w - mx;
        let y = wa.position.y + my;
        let _ = win.set_size(PhysicalSize::new(phys_w as u32, phys_h as u32));
        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
}

pub fn init_overlay_windows(app: &AppHandle) {
    for label in ["minibar", "prompt", "toast"] {
        if let Some(w) = app.get_webview_window(label) {
            let _ = w.set_visible_on_all_workspaces(true);
            let _ = w.set_always_on_top(true);
        }
    }
    if let Some(toast) = app.get_webview_window("toast") {
        let _ = toast.set_ignore_cursor_events(true);
    }
}

pub fn sync_minibar_visibility(
    app: &AppHandle,
    show: bool,
    saved_pos: Option<MiniBarPosition>,
    tracker: &WindowTracker,
) {
    let Some(w) = app.get_webview_window("minibar") else {
        return;
    };
    if show {
        let _ = w.set_visible_on_all_workspaces(true);
        if let Some(pos) = saved_pos {
            let clamped = clamp_to_monitor(app, pos.x, pos.y, MINIBAR_W, MINIBAR_H);
            let _ = w.set_position(clamped);
        } else {
            position_bottom_right(app, &w, MINIBAR_W, MINIBAR_H, 20.0, 20.0);
        }
        tracker.minibar_ready.store(true, Ordering::SeqCst);
        let _ = w.show();
    } else {
        tracker.minibar_ready.store(false, Ordering::SeqCst);
        let _ = w.hide();
    }
}

pub fn show_prompt(app: &AppHandle, minibar_visible: bool) {
    let Some(w) = app.get_webview_window("prompt") else {
        return;
    };
    let _ = w.set_visible_on_all_workspaces(true);
    let bottom_margin = if minibar_visible { 72.0 } else { 20.0 };
    position_bottom_right(app, &w, PROMPT_W, PROMPT_H, 20.0, bottom_margin);
    let _ = app.emit_to("prompt", "prompt-show", ());
    let _ = w.show();
}

pub fn hide_prompt(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("prompt") {
        let _ = w.hide();
    }
}

pub fn show_toast(app: &AppHandle, payload: ToastPayload, tracker: &WindowTracker) {
    let Some(w) = app.get_webview_window("toast") else {
        return;
    };
    let seq = tracker.toast_seq.fetch_add(1, Ordering::SeqCst) + 1;
    if let Ok(mut guard) = tracker.latest_toast.lock() {
        *guard = Some(payload.clone());
    }
    let _ = w.set_visible_on_all_workspaces(true);
    let _ = w.set_ignore_cursor_events(true);
    position_top_right(app, &w, TOAST_W, TOAST_H, 20.0, 20.0);
    let _ = app.emit_to("toast", "toast-show", &payload);
    let _ = w.show();

    let secs = payload.seconds.max(2);
    let app_handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(secs));
        let tracker = app_handle.state::<WindowTracker>();
        if tracker.toast_seq.load(Ordering::SeqCst) == seq {
            if let Some(toast_win) = app_handle.get_webview_window("toast") {
                let _ = toast_win.hide();
            }
        }
    });
}

fn bg_for_theme(theme: Theme) -> Color {
    match theme {
        Theme::Light => Color(245, 246, 246, 255),
        _ => Color(1, 1, 2, 255),
    }
}

pub fn apply_window_theme(win: &WebviewWindow, mode: ThemeMode) {
    let requested = match mode {
        ThemeMode::System => None,
        ThemeMode::Dark => Some(Theme::Dark),
        ThemeMode::Light => Some(Theme::Light),
    };
    let _ = win.set_theme(requested);
    let effective = requested.unwrap_or_else(|| win.theme().unwrap_or(Theme::Dark));
    let _ = win.set_background_color(Some(bg_for_theme(effective)));
}

pub fn sync_theme(app: &AppHandle, mode: ThemeMode) {
    if let Some(w) = app.get_webview_window("main") {
        apply_window_theme(&w, mode);
    }
}

pub fn sync_language(app: &AppHandle, lang: Language) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_title(i18n::window_title("main", lang));
    }
}

pub fn hide_main_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
    }
}

pub fn open_main_window(
    app: &AppHandle,
    tab: &str,
    mode: ThemeMode,
    lang: Language,
    on_close: impl Fn(&AppHandle) + Send + Sync + 'static,
) {
    if let Some(w) = app.get_webview_window("main") {
        apply_window_theme(&w, mode);
        let _ = w.set_title(i18n::window_title("main", lang));
        let _ = app.emit_to("main", "navigate-tab", tab);
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }

    let theme_str = match mode {
        ThemeMode::System => "system",
        ThemeMode::Dark => "dark",
        ThemeMode::Light => "light",
    };
    let url = format!("index.html?view=main&tab={tab}&theme={theme_str}");
    let title = i18n::window_title("main", lang);

    let requested = match mode {
        ThemeMode::System => None,
        ThemeMode::Dark => Some(Theme::Dark),
        ThemeMode::Light => Some(Theme::Light),
    };
    let mut builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App(url.into()))
        .title(title)
        .inner_size(MAIN_W, MAIN_H)
        .resizable(false)
        .maximizable(false)
        .center()
        .visible(true);
    if let Some(t) = requested {
        builder = builder.theme(Some(t));
        builder = builder.background_color(bg_for_theme(t));
    }

    if let Ok(win) = builder.build() {
        apply_window_theme(&win, mode);
        let win_clone = win.clone();
        let app_clone = app.clone();
        win.on_window_event(move |event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = win_clone.hide();
                on_close(&app_clone);
            }
            WindowEvent::ThemeChanged(native_theme) => {
                let _ = win_clone.set_background_color(Some(bg_for_theme(*native_theme)));
            }
            _ => {}
        });
        let _ = win.set_focus();
    }
}
