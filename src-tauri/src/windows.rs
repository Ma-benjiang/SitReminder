use crate::i18n;
use crate::model::{Language, MiniBarPosition, PetDockEdge, PetDockStatePayload, ThemeMode, ToastPayload};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};
use tauri::window::Color;
use tauri::{
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, Theme, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, WindowEvent,
};

pub const PET_W: f64 = 148.0;
pub const PET_H: f64 = 136.0;
pub const PET_PEEK_W: f64 = 44.0;
pub const PET_PEEK_H: f64 = 104.0;
pub const SNAP_THRESHOLD: f64 = 22.0;
pub const UNDOCK_THRESHOLD: f64 = 32.0;

pub const PROMPT_W: f64 = 356.0;
pub const PROMPT_H: f64 = 100.0;
pub const TOAST_W: f64 = 356.0;
pub const TOAST_H: f64 = 74.0;
pub const MAIN_W: f64 = 520.0;
pub const MAIN_H: f64 = 640.0;
pub const MAIN_MIN_W: f64 = 480.0;
pub const MAIN_MIN_H: f64 = 520.0;
pub const MAIN_MAX_W: f64 = 600.0;
pub const MAIN_MAX_H: f64 = 920.0;

const OVERLAY_LEVEL_PET: isize = 25;
const OVERLAY_LEVEL_PROMPT: isize = 26;
const OVERLAY_LEVEL_TOAST: isize = 27;

#[derive(Debug, Clone, Copy, Default)]
pub struct WorkAreaBounds {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub scale: f64,
}

#[derive(Debug, Default)]
pub struct PetDockRuntime {
    pub edge: PetDockEdge,
    pub tucked: bool,
    pub dragging: bool,
    pub menu_open: bool,
    pub pointer_inside: bool,
    pub leave_since: Option<Instant>,
    pub collapse_pending_since: Option<Instant>,
    pub drag_started_at: Option<Instant>,
    pub last_move_at: Option<Instant>,
    pub programmatic_move_until: Option<Instant>,
    pub anchor_y: i32,
    pub work_area: Option<WorkAreaBounds>,
}

pub struct WindowTracker {
    pub latest_toast: Mutex<Option<ToastPayload>>,
    pub toast_seq: AtomicU64,
    pub overlays_initialized: AtomicBool,
    pub minibar_ready: AtomicBool,
    pub prompt_visible: AtomicBool,
    pub pet_suppressed_by_prompt: AtomicBool,
    pub primary_scale_bits: AtomicU64,
    pub dock_wake: (Mutex<bool>, Condvar),
    pub pet_dock: Mutex<PetDockRuntime>,
}

impl Default for WindowTracker {
    fn default() -> Self {
        Self {
            latest_toast: Mutex::new(None),
            toast_seq: AtomicU64::new(0),
            overlays_initialized: AtomicBool::new(false),
            minibar_ready: AtomicBool::new(false),
            prompt_visible: AtomicBool::new(false),
            pet_suppressed_by_prompt: AtomicBool::new(false),
            primary_scale_bits: AtomicU64::new(1.0_f64.to_bits()),
            dock_wake: (Mutex::new(false), Condvar::new()),
            pet_dock: Mutex::new(PetDockRuntime::default()),
        }
    }
}

impl WindowTracker {
    pub fn refresh_primary_scale(&self, app: &AppHandle) {
        let s = app
            .primary_monitor()
            .ok()
            .flatten()
            .map(|m| m.scale_factor())
            .unwrap_or(1.0)
            .max(1.0);
        self.primary_scale_bits.store(s.to_bits(), Ordering::Relaxed);
    }

    pub fn cached_primary_scale(&self) -> f64 {
        let v = f64::from_bits(self.primary_scale_bits.load(Ordering::Relaxed));
        if v.is_finite() && v >= 1.0 {
            v
        } else {
            1.0
        }
    }

    pub fn wake_dock_watcher(&self) {
        let (lock, cv) = &self.dock_wake;
        if let Ok(mut woken) = lock.lock() {
            *woken = true;
            cv.notify_one();
        }
    }

    pub fn wait_dock_watcher(&self, timeout: Duration) {
        let (lock, cv) = &self.dock_wake;
        if let Ok(guard) = lock.lock() {
            let mut flag = guard;
            if *flag {
                *flag = false;
                return;
            }
            let (mut after, _) = cv
                .wait_timeout(flag, timeout)
                .unwrap_or_else(|e| e.into_inner());
            *after = false;
        } else {
            std::thread::sleep(timeout);
        }
    }
}

fn work_area_from_monitor(m: &Monitor) -> WorkAreaBounds {
    let wa = m.work_area();
    WorkAreaBounds {
        x: wa.position.x,
        y: wa.position.y,
        w: wa.size.width as i32,
        h: wa.size.height as i32,
        scale: m.scale_factor().max(1.0),
    }
}

fn rect_overlap_area(ax: f64, ay: f64, aw: f64, ah: f64, bx: f64, by: f64, bw: f64, bh: f64) -> f64 {
    let ix1 = ax.max(bx);
    let iy1 = ay.max(by);
    let ix2 = (ax + aw).min(bx + bw);
    let iy2 = (ay + ah).min(by + bh);
    if ix2 > ix1 && iy2 > iy1 {
        (ix2 - ix1) * (iy2 - iy1)
    } else {
        0.0
    }
}

fn find_monitor_for_rect(app: &AppHandle, x: i32, y: i32, w: i32, h: i32, win_scale: f64) -> Option<Monitor> {
    if let Ok(monitors) = app.available_monitors() {
        let mut best: Option<(f64, Monitor)> = None;
        for m in monitors {
            // Use full monitor bounds (not only work_area) so dragging over a secondary
            // monitor's taskbar or menu bar still resolves to that monitor cleanly.
            let pos = m.position();
            let size = m.size();
            let ms = m.scale_factor().max(1.0);
            #[cfg(target_os = "macos")]
            let area = rect_overlap_area(
                x as f64 / win_scale,
                y as f64 / win_scale,
                w as f64 / win_scale,
                h as f64 / win_scale,
                pos.x as f64 / ms,
                pos.y as f64 / ms,
                size.width as f64 / ms,
                size.height as f64 / ms,
            );
            #[cfg(not(target_os = "macos"))]
            let area = {
                let _ = (win_scale, ms);
                rect_overlap_area(
                    x as f64,
                    y as f64,
                    w as f64,
                    h as f64,
                    pos.x as f64,
                    pos.y as f64,
                    size.width as f64,
                    size.height as f64,
                )
            };
            if area > 0.0 && best.as_ref().is_none_or(|(best_a, _)| area > *best_a) {
                best = Some((area, m));
            }
        }
        if let Some((_, m)) = best {
            return Some(m);
        }
    }
    app.primary_monitor().ok().flatten()
}

pub fn evaluate_edge_dock(
    pos_x: i32,
    pos_y: i32,
    win_w: i32,
    win_h: i32,
    wa_x: i32,
    wa_y: i32,
    wa_w: i32,
    wa_h: i32,
    scale: f64,
    auto_hide: bool,
    current_edge: PetDockEdge,
) -> (PetDockEdge, i32, i32) {
    let pad = (4.0 * scale).round() as i32;
    let min_y = wa_y + pad;
    let max_y = (wa_y + wa_h - win_h - pad).max(min_y);
    let clamped_y = pos_y.clamp(min_y, max_y);

    let left_edge = wa_x;
    let right_edge_x = (wa_x + wa_w - win_w).max(left_edge);

    if !auto_hide {
        let min_x = wa_x + pad;
        let max_x = (wa_x + wa_w - win_w - pad).max(min_x);
        return (PetDockEdge::None, pos_x.clamp(min_x, max_x), clamped_y);
    }

    let snap_px = (SNAP_THRESHOLD * scale).round() as i32;
    let undock_px = (UNDOCK_THRESHOLD * scale).round() as i32;
    let dist_left = pos_x - left_edge;
    let dist_right = right_edge_x - pos_x;

    let stay_left = current_edge == PetDockEdge::Left && dist_left <= undock_px;
    let stay_right = current_edge == PetDockEdge::Right && dist_right <= undock_px;

    if dist_left <= snap_px || stay_left {
        (PetDockEdge::Left, left_edge, clamped_y)
    } else if dist_right <= snap_px || stay_right {
        (PetDockEdge::Right, right_edge_x, clamped_y)
    } else {
        let min_x = left_edge + pad;
        let max_x = (right_edge_x - pad).max(min_x);
        (PetDockEdge::None, pos_x.clamp(min_x, max_x), clamped_y)
    }
}

#[allow(dead_code)]
pub fn compute_top_right_bounds(
    wa_x: i32,
    wa_y: i32,
    wa_w: i32,
    scale: f64,
    logical_w: f64,
    logical_h: f64,
    right_margin: f64,
    top_margin: f64,
) -> (i32, i32, u32, u32) {
    let phys_w = (logical_w * scale).round() as i32;
    let phys_h = (logical_h * scale).round() as i32;
    let mx = (right_margin * scale).round() as i32;
    let my = (top_margin * scale).round() as i32;
    let x = (wa_x + wa_w - phys_w - mx).max(wa_x);
    let y = wa_y + my;
    (x, y, phys_w as u32, phys_h as u32)
}

#[allow(dead_code)]
pub fn compute_bottom_right_bounds(
    wa_x: i32,
    wa_y: i32,
    wa_w: i32,
    wa_h: i32,
    scale: f64,
    logical_w: f64,
    logical_h: f64,
    right_margin: f64,
    bottom_margin: f64,
) -> (i32, i32, u32, u32) {
    let phys_w = (logical_w * scale).round() as i32;
    let phys_h = (logical_h * scale).round() as i32;
    let mx = (right_margin * scale).round() as i32;
    let my = (bottom_margin * scale).round() as i32;
    let x = (wa_x + wa_w - phys_w - mx).max(wa_x);
    let y = (wa_y + wa_h - phys_h - my).max(wa_y);
    (x, y, phys_w as u32, phys_h as u32)
}

#[allow(dead_code)]
pub fn toast_top_margin(prompt_visible: bool) -> f64 {
    if prompt_visible {
        12.0 + PROMPT_H + 10.0
    } else {
        12.0
    }
}

#[allow(dead_code)]
pub fn toast_bottom_margin(prompt_visible: bool) -> f64 {
    if prompt_visible {
        12.0 + PROMPT_H + 10.0
    } else {
        12.0
    }
}

pub fn compute_main_window_size(wa_w_phys: i32, wa_h_phys: i32, scale: f64) -> (f64, f64) {
    let s = scale.max(1.0);
    let logical_w = (wa_w_phys as f64 / s).max(MAIN_MIN_W);
    let logical_h = (wa_h_phys as f64 / s).max(MAIN_MIN_H);
    let max_w = (logical_w - 32.0).max(MAIN_MIN_W);
    let max_h = (logical_h - 76.0).max(460.0);
    let w = MAIN_W.min(max_w).round();
    let h = MAIN_H.min(max_h).round();
    (w, h)
}

fn find_active_monitor(app: &AppHandle) -> Option<Monitor> {
    if let (Ok(cursor), Ok(monitors)) = (app.cursor_position(), app.available_monitors()) {
        #[cfg(target_os = "macos")]
        let primary_scale = app
            .primary_monitor()
            .ok()
            .flatten()
            .map(|m| m.scale_factor())
            .unwrap_or(1.0)
            .max(1.0);
        #[cfg(target_os = "macos")]
        let (cx, cy) = (cursor.x / primary_scale, cursor.y / primary_scale);
        #[cfg(not(target_os = "macos"))]
        let (cx, cy) = (cursor.x, cursor.y);

        for m in monitors {
            let pos = m.position();
            let size = m.size();
            #[cfg(target_os = "macos")]
            let (mx, my, mw, mh) = {
                let s = m.scale_factor().max(1.0);
                (
                    pos.x as f64 / s,
                    pos.y as f64 / s,
                    size.width as f64 / s,
                    size.height as f64 / s,
                )
            };
            #[cfg(not(target_os = "macos"))]
            let (mx, my, mw, mh) = (
                pos.x as f64,
                pos.y as f64,
                size.width as f64,
                size.height as f64,
            );
            if cx >= mx && cx < mx + mw && cy >= my && cy < my + mh {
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
    win_scale: f64,
) -> (PhysicalPosition<i32>, WorkAreaBounds) {
    let est_w = (logical_w * win_scale).round() as i32;
    let est_h = (logical_h * win_scale).round() as i32;

    if let Some(m) = find_monitor_for_rect(app, x, y, est_w, est_h, win_scale) {
        let wa = work_area_from_monitor(&m);
        let scale = wa.scale;
        #[cfg(target_os = "macos")]
        let (conv_x, conv_y) = (
            ((x as f64 / win_scale) * scale).round() as i32,
            ((y as f64 / win_scale) * scale).round() as i32,
        );
        #[cfg(not(target_os = "macos"))]
        let (conv_x, conv_y) = (x, y);

        let phys_w = (logical_w * scale).round() as i32;
        let phys_h = (logical_h * scale).round() as i32;
        let pad = (4.0 * scale).round() as i32;
        let min_x = wa.x + pad;
        let max_x = (wa.x + wa.w - phys_w - pad).max(min_x);
        let min_y = wa.y + pad;
        let max_y = (wa.y + wa.h - phys_h - pad).max(min_y);
        (
            PhysicalPosition::new(conv_x.clamp(min_x, max_x), conv_y.clamp(min_y, max_y)),
            wa,
        )
    } else {
        (
            PhysicalPosition::new(x, y),
            WorkAreaBounds {
                x: 0,
                y: 0,
                w: 1440,
                h: 900,
                scale: win_scale.max(1.0),
            },
        )
    }
}

#[cfg(target_os = "macos")]
fn apply_window_bounds(
    win: &WebviewWindow,
    pos: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale: f64,
) {
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CgPoint {
        x: f64,
        y: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CgSize {
        width: f64,
        height: f64,
    }
    #[repr(C)]
    #[derive(Clone, Copy)]
    struct CgRect {
        origin: CgPoint,
        size: CgSize,
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGMainDisplayID() -> u32;
        fn CGDisplayBounds(display: u32) -> CgRect;
    }

    let s = scale.max(1.0);
    let lx = pos.x as f64 / s;
    let ly = pos.y as f64 / s;
    let lw = size.width as f64 / s;
    let lh = size.height as f64 / s;

    let win_clone = win.clone();
    let _ = win.run_on_main_thread(move || {
        use std::ffi::c_void;

        #[link(name = "objc", kind = "dylib")]
        extern "C" {
            fn sel_registerName(name: *const std::ffi::c_char) -> *const c_void;
            fn objc_msgSend();
        }

        let Ok(ns_win) = win_clone.ns_window() else {
            return;
        };
        if ns_win.is_null() {
            return;
        }
        unsafe {
            let main_bounds = CGDisplayBounds(CGMainDisplayID());
            let primary_h = main_bounds.size.height;
            let cocoa_y = primary_h - (ly + lh);
            let frame = CgRect {
                origin: CgPoint { x: lx, y: cocoa_y },
                size: CgSize {
                    width: lw,
                    height: lh,
                },
            };
            let sel = sel_registerName(c"setFrame:display:".as_ptr());
            let msg: unsafe extern "C" fn(*mut c_void, *const c_void, CgRect, u8) =
                std::mem::transmute(objc_msgSend as *const c_void);
            msg(ns_win, sel, frame, 1);
        }
    });
}

#[cfg(target_os = "windows")]
fn apply_window_bounds(
    win: &WebviewWindow,
    pos: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale: f64,
) {
    let win_clone = win.clone();
    let _ = win.run_on_main_thread(move || {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER,
        };
        let Ok(hwnd) = win_clone.hwnd() else {
            return;
        };
        let prev_scale = win_clone.scale_factor().unwrap_or(scale);
        unsafe {
            SetWindowPos(
                hwnd.0 as _,
                std::ptr::null_mut(),
                pos.x,
                pos.y,
                size.width as i32,
                size.height as i32,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            let new_scale = win_clone.scale_factor().unwrap_or(prev_scale);
            let cur_size = win_clone.outer_size().ok();
            if (new_scale - prev_scale).abs() > 0.01
                || cur_size.is_some_and(|s| s.width != size.width || s.height != size.height)
            {
                SetWindowPos(
                    hwnd.0 as _,
                    std::ptr::null_mut(),
                    pos.x,
                    pos.y,
                    size.width as i32,
                    size.height as i32,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
    });
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn apply_window_bounds(
    win: &WebviewWindow,
    pos: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    _scale: f64,
) {
    use tauri::{Position, Size};
    let _ = win.set_position(Position::Physical(pos));
    let _ = win.set_size(Size::Physical(size));
}

fn set_minibar_bounds_programmatic(
    win: &WebviewWindow,
    tracker: &WindowTracker,
    pos: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale: f64,
) {
    if let Ok(mut dock) = tracker.pet_dock.lock() {
        dock.programmatic_move_until = Some(Instant::now() + Duration::from_millis(260));
    }
    apply_window_bounds(win, pos, size, scale);
}

fn expanded_bounds_for_edge(
    edge: PetDockEdge,
    wa: WorkAreaBounds,
    anchor_y: i32,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let exp_w = (PET_W * wa.scale).round() as i32;
    let exp_h = (PET_H * wa.scale).round() as i32;
    let pad = (4.0 * wa.scale).round() as i32;
    let min_y = wa.y + pad;
    let max_y = (wa.y + wa.h - exp_h - pad).max(min_y);
    let y = anchor_y.clamp(min_y, max_y);
    let x = match edge {
        PetDockEdge::Left => wa.x,
        PetDockEdge::Right => (wa.x + wa.w - exp_w).max(wa.x),
        PetDockEdge::None => wa.x + pad,
    };
    (
        PhysicalPosition::new(x, y),
        PhysicalSize::new(exp_w as u32, exp_h as u32),
    )
}

fn peek_bounds_for_edge(
    edge: PetDockEdge,
    wa: WorkAreaBounds,
    anchor_y: i32,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    let peek_w = (PET_PEEK_W * wa.scale).round() as i32;
    let peek_h = (PET_PEEK_H * wa.scale).round() as i32;
    let pad = (4.0 * wa.scale).round() as i32;
    let min_y = wa.y + pad;
    let max_y = (wa.y + wa.h - (PET_H * wa.scale).round() as i32 - pad).max(min_y);
    let y = anchor_y.clamp(min_y, max_y);
    let x = match edge {
        PetDockEdge::Left => wa.x,
        PetDockEdge::Right => (wa.x + wa.w - peek_w).max(wa.x),
        PetDockEdge::None => wa.x + pad,
    };
    (
        PhysicalPosition::new(x, y),
        PhysicalSize::new(peek_w as u32, peek_h as u32),
    )
}

pub fn current_pet_dock_state(tracker: &WindowTracker) -> PetDockStatePayload {
    if let Ok(dock) = tracker.pet_dock.lock() {
        PetDockStatePayload {
            edge: dock.edge,
            tucked: dock.tucked,
            dragging: dock.dragging,
        }
    } else {
        PetDockStatePayload {
            edge: PetDockEdge::None,
            tucked: false,
            dragging: false,
        }
    }
}

pub fn emit_pet_dock_state(app: &AppHandle, tracker: &WindowTracker) {
    let payload = current_pet_dock_state(tracker);
    let _ = app.emit_to("minibar", "pet-dock-state", payload);
}

fn position_active_notification(
    app: &AppHandle,
    win: &WebviewWindow,
    logical_w: f64,
    logical_h: f64,
    right_margin: f64,
    vertical_margin: f64,
) {
    if let Some(m) = find_active_monitor(app) {
        let wa = work_area_from_monitor(&m);
        #[cfg(target_os = "windows")]
        let (x, y, pw, ph) = compute_bottom_right_bounds(
            wa.x,
            wa.y,
            wa.w,
            wa.h,
            wa.scale,
            logical_w,
            logical_h,
            right_margin,
            vertical_margin,
        );
        #[cfg(not(target_os = "windows"))]
        let (x, y, pw, ph) = compute_top_right_bounds(
            wa.x,
            wa.y,
            wa.w,
            wa.scale,
            logical_w,
            logical_h,
            right_margin,
            vertical_margin,
        );
        apply_window_bounds(
            win,
            PhysicalPosition::new(x, y),
            PhysicalSize::new(pw, ph),
            wa.scale,
        );
    }
}

#[cfg(target_os = "windows")]
fn configure_win_overlay_exstyle_raw(win: &WebviewWindow, click_through: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongW, SetWindowLongW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT,
    };
    let Ok(hwnd) = win.hwnd() else {
        return;
    };
    unsafe {
        let hwnd_raw = hwnd.0 as _;
        let cur = GetWindowLongW(hwnd_raw, GWL_EXSTYLE) as u32;
        let mut next = (cur & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        if click_through {
            next |= WS_EX_LAYERED | WS_EX_TRANSPARENT;
        }
        if next != cur {
            SetWindowLongW(hwnd_raw, GWL_EXSTYLE, next as i32);
            SetWindowPos(
                hwnd_raw,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

#[cfg(target_os = "windows")]
fn configure_win_overlay_exstyle(win: &WebviewWindow, click_through: bool) {
    let win_clone = win.clone();
    let _ = win.run_on_main_thread(move || {
        configure_win_overlay_exstyle_raw(&win_clone, click_through);
    });
}

#[cfg(target_os = "windows")]
fn apply_win_dwm_dark_mode(win: &WebviewWindow, is_dark: bool) {
    use std::ffi::c_void;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE,
    };
    if let Ok(hwnd) = win.hwnd() {
        let dark_val: i32 = if is_dark { 1 } else { 0 };
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd.0 as _,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                (&dark_val as *const i32).cast::<c_void>(),
                std::mem::size_of::<i32>() as u32,
            );
        }
    }
}

#[cfg(target_os = "windows")]
fn apply_win_dwm_rounded_overlay(win: &WebviewWindow) {
    use std::ffi::c_void;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    if let Ok(hwnd) = win.hwnd() {
        let pref: i32 = DWMWCP_ROUND;
        let border_none: u32 = DWMWA_COLOR_NONE;
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd.0 as _,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                (&pref as *const i32).cast::<c_void>(),
                std::mem::size_of::<i32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd.0 as _,
                DWMWA_BORDER_COLOR as u32,
                (&border_none as *const u32).cast::<c_void>(),
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
}

fn promote_overlay_window(win: &WebviewWindow, level: isize, order_front: bool) {
    #[cfg(target_os = "macos")]
    {
        let win_clone = win.clone();
        let _ = win.run_on_main_thread(move || {
            use std::ffi::c_void;

            #[link(name = "objc", kind = "dylib")]
            extern "C" {
                fn sel_registerName(name: *const std::ffi::c_char) -> *const c_void;
                fn objc_msgSend();
            }

            let Ok(ns_win) = win_clone.ns_window() else {
                return;
            };
            if ns_win.is_null() {
                return;
            }
            unsafe {
                let sel_level = sel_registerName(c"setLevel:".as_ptr());
                let msg_level: unsafe extern "C" fn(*mut c_void, *const c_void, isize) =
                    std::mem::transmute(objc_msgSend as *const c_void);
                msg_level(ns_win, sel_level, level);

                // NSWindowCollectionBehavior:
                // canJoinAllSpaces (1) | stationary (16) | ignoresCycle (64) | fullScreenAuxiliary (256)
                let behavior: usize = 1 | 16 | 64 | 256;
                let sel_beh = sel_registerName(c"setCollectionBehavior:".as_ptr());
                let msg_beh: unsafe extern "C" fn(*mut c_void, *const c_void, usize) =
                    std::mem::transmute(objc_msgSend as *const c_void);
                msg_beh(ns_win, sel_beh, behavior);

                let sel_hide = sel_registerName(c"setHidesOnDeactivate:".as_ptr());
                let msg_hide: unsafe extern "C" fn(*mut c_void, *const c_void, u8) =
                    std::mem::transmute(objc_msgSend as *const c_void);
                msg_hide(ns_win, sel_hide, 0);

                if order_front {
                    let sel_order = sel_registerName(c"orderFrontRegardless".as_ptr());
                    let msg_order: unsafe extern "C" fn(*mut c_void, *const c_void) =
                        std::mem::transmute(objc_msgSend as *const c_void);
                    msg_order(ns_win, sel_order);

                    let sel_inv = sel_registerName(c"invalidateShadow".as_ptr());
                    let msg_inv: unsafe extern "C" fn(*mut c_void, *const c_void) =
                        std::mem::transmute(objc_msgSend as *const c_void);
                    msg_inv(ns_win, sel_inv);
                }
            }
        });
    }
    #[cfg(target_os = "windows")]
    {
        let _ = level;
        let win_clone = win.clone();
        let _ = win.run_on_main_thread(move || {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW,
            };
            if let Ok(hwnd) = win_clone.hwnd() {
                let mut flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
                if order_front {
                    flags |= SWP_SHOWWINDOW;
                }
                let _ = unsafe { SetWindowPos(hwnd.0 as _, HWND_TOPMOST, 0, 0, 0, 0, flags) };
            }
        });
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = (win, level, order_front);
    }
}

fn apply_overlay_theme(win: &WebviewWindow, mode: ThemeMode) {
    let requested = match mode {
        ThemeMode::System => None,
        ThemeMode::Dark => Some(Theme::Dark),
        ThemeMode::Light => Some(Theme::Light),
    };
    let _ = win.set_theme(requested);
}

fn apply_native_glass(win: &WebviewWindow, radius: f64) {
    #[cfg(target_os = "macos")]
    {
        use tauri::window::{Effect, EffectState, EffectsBuilder};
        let _ = win.set_effects(
            EffectsBuilder::new()
                .effects([Effect::LiquidGlassRegular, Effect::Popover])
                .state(EffectState::Active)
                .radius(radius)
                .build(),
        );
        let win_clone = win.clone();
        let _ = win.run_on_main_thread(move || {
            use std::ffi::c_void;

            #[link(name = "objc", kind = "dylib")]
            extern "C" {
                fn sel_registerName(name: *const std::ffi::c_char) -> *const c_void;
                fn objc_msgSend();
            }

            let Ok(ns_win) = win_clone.ns_window() else {
                return;
            };
            if ns_win.is_null() {
                return;
            }
            unsafe {
                let sel_shadow = sel_registerName(c"setHasShadow:".as_ptr());
                let msg_shadow: unsafe extern "C" fn(*mut c_void, *const c_void, u8) =
                    std::mem::transmute(objc_msgSend as *const c_void);
                msg_shadow(ns_win, sel_shadow, 1);

                let sel_inv = sel_registerName(c"invalidateShadow".as_ptr());
                let msg_inv: unsafe extern "C" fn(*mut c_void, *const c_void) =
                    std::mem::transmute(objc_msgSend as *const c_void);
                msg_inv(ns_win, sel_inv);
            }
        });
    }
    #[cfg(target_os = "windows")]
    {
        let _ = radius;
        apply_win_dwm_rounded_overlay(win);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = (win, radius);
    }
}

fn show_overlay_non_activating(win: &WebviewWindow, level: isize) {
    #[cfg(target_os = "macos")]
    {
        promote_overlay_window(win, level, true);
    }
    #[cfg(target_os = "windows")]
    {
        let _ = level;
        let win_clone = win.clone();
        let _ = win.run_on_main_thread(move || {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
                SWP_SHOWWINDOW, SW_SHOWNOACTIVATE,
            };
            // Re-assert WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE (and click-through for toast)
            // on the HWND-owning UI thread strictly after any queued tao WindowFlags diffs.
            configure_win_overlay_exstyle_raw(&win_clone, win_clone.label() == "toast");
            if let Ok(hwnd) = win_clone.hwnd() {
                unsafe {
                    let hwnd_raw = hwnd.0 as _;
                    ShowWindow(hwnd_raw, SW_SHOWNOACTIVATE);
                    SetWindowPos(
                        hwnd_raw,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
            }
        });
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _ = win.show();
        promote_overlay_window(win, level, true);
    }
}

fn hide_overlay_window(win: &WebviewWindow) {
    #[cfg(target_os = "windows")]
    {
        // Symmetric to show_overlay_non_activating: tao caches WindowFlags::VISIBLE as false
        // when shown via raw ShowWindow(SW_SHOWNOACTIVATE), so win.hide() would be a no-op.
        let win_clone = win.clone();
        let _ = win.run_on_main_thread(move || {
            use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
            if let Ok(hwnd) = win_clone.hwnd() {
                unsafe {
                    ShowWindow(hwnd.0 as _, SW_HIDE);
                }
            }
        });
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = win.hide();
    }
}

pub fn init_overlay_windows(
    app: &AppHandle,
    initial_theme: ThemeMode,
    initial_lang: Language,
    on_minibar_move: impl Fn(PhysicalPosition<i32>, Option<f64>) + Send + Sync + 'static,
) {
    let theme_str = match initial_theme {
        ThemeMode::System => "system",
        ThemeMode::Dark => "dark",
        ThemeMode::Light => "light",
    };

    let minibar = if let Some(w) = app.get_webview_window("minibar") {
        Some(w)
    } else {
        let builder = WebviewWindowBuilder::new(
            app,
            "minibar",
            WebviewUrl::App(format!("index.html?view=minibar&theme={theme_str}").into()),
        )
        .title(i18n::window_title("minibar", initial_lang))
        .inner_size(PET_W, PET_H)
        .visible(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .minimizable(false)
        .closable(false)
        .focused(false)
        .accept_first_mouse(true)
        .visible_on_all_workspaces(true);
        #[cfg(target_os = "windows")]
        let builder = builder.background_color(Color(0, 0, 0, 0));
        builder.build().ok()
    };
    if let Some(w) = minibar {
        let _ = w.set_visible_on_all_workspaces(true);
        let _ = w.set_always_on_top(true);
        #[cfg(target_os = "windows")]
        configure_win_overlay_exstyle(&w, false);
        let w_evt = w.clone();
        w.on_window_event(move |event| {
            if let WindowEvent::Moved(pos) = event {
                let scale = w_evt.scale_factor().ok();
                on_minibar_move(*pos, scale);
            }
        });
        promote_overlay_window(&w, OVERLAY_LEVEL_PET, false);
        apply_overlay_theme(&w, initial_theme);
    }

    let prompt = if let Some(w) = app.get_webview_window("prompt") {
        Some(w)
    } else {
        let builder = WebviewWindowBuilder::new(
            app,
            "prompt",
            WebviewUrl::App(format!("index.html?view=prompt&theme={theme_str}").into()),
        )
        .title(i18n::window_title("prompt", initial_lang))
        .inner_size(PROMPT_W, PROMPT_H)
        .visible(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .minimizable(false)
        .closable(false)
        .focused(false)
        .accept_first_mouse(true)
        .visible_on_all_workspaces(true);
        #[cfg(target_os = "windows")]
        let builder = builder.background_color(Color(0, 0, 0, 0));
        builder.build().ok()
    };
    if let Some(w) = prompt {
        let _ = w.set_visible_on_all_workspaces(true);
        let _ = w.set_always_on_top(true);
        #[cfg(target_os = "windows")]
        configure_win_overlay_exstyle(&w, false);
        promote_overlay_window(&w, OVERLAY_LEVEL_PROMPT, false);
        apply_overlay_theme(&w, initial_theme);
        apply_native_glass(&w, 18.0);
    }

    let toast = if let Some(w) = app.get_webview_window("toast") {
        Some(w)
    } else {
        let builder = WebviewWindowBuilder::new(
            app,
            "toast",
            WebviewUrl::App(format!("index.html?view=toast&theme={theme_str}").into()),
        )
        .title(i18n::window_title("toast", initial_lang))
        .inner_size(TOAST_W, TOAST_H)
        .visible(false)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .minimizable(false)
        .closable(false)
        .focused(false)
        .focusable(false)
        .visible_on_all_workspaces(true);
        #[cfg(target_os = "windows")]
        let builder = builder.background_color(Color(0, 0, 0, 0));
        builder.build().ok()
    };
    if let Some(w) = toast {
        let _ = w.set_visible_on_all_workspaces(true);
        let _ = w.set_always_on_top(true);
        let _ = w.set_ignore_cursor_events(true);
        #[cfg(target_os = "windows")]
        configure_win_overlay_exstyle(&w, true);
        promote_overlay_window(&w, OVERLAY_LEVEL_TOAST, false);
        apply_overlay_theme(&w, initial_theme);
        apply_native_glass(&w, 16.0);
    }
}

pub fn sync_minibar_visibility(
    app: &AppHandle,
    show: bool,
    saved_pos: Option<MiniBarPosition>,
    saved_edge: PetDockEdge,
    auto_hide: bool,
    tracker: &WindowTracker,
) {
    let Some(w) = app.get_webview_window("minibar") else {
        return;
    };
    if show {
        tracker.refresh_primary_scale(app);
        let _ = w.set_visible_on_all_workspaces(true);
        let default_scale = tracker.cached_primary_scale();
        let win_scale = w.scale_factor().unwrap_or(default_scale).max(1.0);

        let (edge, pos, wa) = if let Some(saved) = saved_pos {
            let saved_scale = saved
                .scale
                .filter(|s| s.is_finite() && *s >= 1.0)
                .unwrap_or(win_scale);
            let (clamped, wa) =
                clamp_to_monitor(app, saved.x, saved.y, PET_W, PET_H, saved_scale);
            let exp_w = (PET_W * wa.scale).round() as i32;
            let exp_h = (PET_H * wa.scale).round() as i32;
            if auto_hide && saved_edge != PetDockEdge::None {
                let (ep, _) = expanded_bounds_for_edge(saved_edge, wa, clamped.y);
                (saved_edge, ep, wa)
            } else {
                let (e, sx, sy) = evaluate_edge_dock(
                    clamped.x,
                    clamped.y,
                    exp_w,
                    exp_h,
                    wa.x,
                    wa.y,
                    wa.w,
                    wa.h,
                    wa.scale,
                    auto_hide,
                    PetDockEdge::None,
                );
                (e, PhysicalPosition::new(sx, sy), wa)
            }
        } else {
            let wa = app
                .primary_monitor()
                .ok()
                .flatten()
                .map(|m| work_area_from_monitor(&m))
                .unwrap_or(WorkAreaBounds {
                    x: 0,
                    y: 0,
                    w: 1440,
                    h: 900,
                    scale: default_scale,
                });
            let exp_w = (PET_W * wa.scale).round() as i32;
            let exp_h = (PET_H * wa.scale).round() as i32;
            let mx = (20.0 * wa.scale).round() as i32;
            #[cfg(target_os = "windows")]
            let my = (112.0 * wa.scale).round() as i32;
            #[cfg(not(target_os = "windows"))]
            let my = (20.0 * wa.scale).round() as i32;
            let x = wa.x + wa.w - exp_w - mx;
            let y = wa.y + wa.h - exp_h - my;
            (PetDockEdge::None, PhysicalPosition::new(x, y), wa)
        };

        let exp_size = PhysicalSize::new(
            (PET_W * wa.scale).round() as u32,
            (PET_H * wa.scale).round() as u32,
        );
        set_minibar_bounds_programmatic(&w, tracker, pos, exp_size, wa.scale);

        if let Ok(mut dock) = tracker.pet_dock.lock() {
            dock.edge = if auto_hide { edge } else { PetDockEdge::None };
            dock.tucked = false;
            dock.dragging = false;
            dock.menu_open = false;
            dock.pointer_inside = false;
            dock.leave_since = if auto_hide && edge != PetDockEdge::None {
                Some(Instant::now())
            } else {
                None
            };
            dock.collapse_pending_since = None;
            dock.drag_started_at = None;
            dock.last_move_at = None;
            dock.anchor_y = pos.y;
            dock.work_area = Some(wa);
        }

        tracker.minibar_ready.store(true, Ordering::SeqCst);
        emit_pet_dock_state(app, tracker);
        if tracker.prompt_visible.load(Ordering::SeqCst) {
            tracker.pet_suppressed_by_prompt.store(true, Ordering::SeqCst);
            let _ = app.emit_to("minibar", "pet-visibility", false);
            hide_overlay_window(&w);
        } else {
            tracker.pet_suppressed_by_prompt.store(false, Ordering::SeqCst);
            let _ = app.emit_to("minibar", "pet-visibility", true);
            show_overlay_non_activating(&w, OVERLAY_LEVEL_PET);
        }
        tracker.wake_dock_watcher();
    } else {
        tracker.minibar_ready.store(false, Ordering::SeqCst);
        tracker.pet_suppressed_by_prompt.store(false, Ordering::SeqCst);
        let _ = app.emit_to("minibar", "pet-visibility", false);
        if let Ok(mut dock) = tracker.pet_dock.lock() {
            dock.tucked = false;
            dock.dragging = false;
            dock.menu_open = false;
            dock.pointer_inside = false;
            dock.leave_since = None;
            dock.collapse_pending_since = None;
            dock.drag_started_at = None;
            dock.last_move_at = None;
        }
        hide_overlay_window(&w);
        tracker.wake_dock_watcher();
    }
}

pub fn begin_pet_drag(app: &AppHandle, tracker: &WindowTracker) {
    let Some(w) = app.get_webview_window("minibar") else {
        return;
    };
    tracker.refresh_primary_scale(app);
    let expand_info = {
        let mut dock = tracker.pet_dock.lock().unwrap();
        let expand = if dock.tucked && dock.edge != PetDockEdge::None {
            dock.work_area.map(|wa| (dock.edge, wa, dock.anchor_y))
        } else {
            None
        };
        dock.dragging = true;
        dock.tucked = false;
        dock.leave_since = None;
        dock.collapse_pending_since = None;
        dock.drag_started_at = Some(Instant::now());
        dock.last_move_at = None;
        expand
    };
    if let Some((edge, wa, anchor_y)) = expand_info {
        let (pos, size) = expanded_bounds_for_edge(edge, wa, anchor_y);
        set_minibar_bounds_programmatic(&w, tracker, pos, size, wa.scale);
    }
    emit_pet_dock_state(app, tracker);
    tracker.wake_dock_watcher();
}

pub fn set_pet_pointer_inside(app: &AppHandle, inside: bool, tracker: &WindowTracker) {
    let mut should_expand: Option<(PetDockEdge, WorkAreaBounds, i32)> = None;
    let mut should_emit = false;
    {
        let mut dock = tracker.pet_dock.lock().unwrap();
        dock.pointer_inside = inside;
        if inside {
            dock.leave_since = None;
            dock.collapse_pending_since = None;
            if dock.tucked && dock.edge != PetDockEdge::None {
                dock.tucked = false;
                should_expand = dock.work_area.map(|wa| (dock.edge, wa, dock.anchor_y));
                should_emit = true;
            }
        } else if dock.edge != PetDockEdge::None && !dock.tucked && !dock.dragging && !dock.menu_open {
            if dock.leave_since.is_none() {
                dock.leave_since = Some(Instant::now());
            }
        }
    }
    if let Some((edge, wa, anchor_y)) = should_expand {
        if let Some(w) = app.get_webview_window("minibar") {
            let (pos, size) = expanded_bounds_for_edge(edge, wa, anchor_y);
            set_minibar_bounds_programmatic(&w, tracker, pos, size, wa.scale);
        }
    }
    if should_emit {
        emit_pet_dock_state(app, tracker);
    }
    tracker.wake_dock_watcher();
}

pub fn set_pet_menu_open(app: &AppHandle, open: bool, tracker: &WindowTracker) {
    let mut should_expand: Option<(PetDockEdge, WorkAreaBounds, i32)> = None;
    let mut should_emit = false;
    {
        let mut dock = tracker.pet_dock.lock().unwrap();
        dock.menu_open = open;
        if open {
            dock.leave_since = None;
            dock.collapse_pending_since = None;
            if dock.tucked && dock.edge != PetDockEdge::None {
                dock.tucked = false;
                should_expand = dock.work_area.map(|wa| (dock.edge, wa, dock.anchor_y));
                should_emit = true;
            }
        } else if dock.edge != PetDockEdge::None && !dock.tucked && !dock.pointer_inside {
            dock.leave_since = Some(Instant::now());
        }
    }
    if let Some((edge, wa, anchor_y)) = should_expand {
        if let Some(w) = app.get_webview_window("minibar") {
            let (pos, size) = expanded_bounds_for_edge(edge, wa, anchor_y);
            set_minibar_bounds_programmatic(&w, tracker, pos, size, wa.scale);
        }
    }
    if should_emit {
        emit_pet_dock_state(app, tracker);
    }
    tracker.wake_dock_watcher();
}

pub fn handle_pet_moved(
    pos: PhysicalPosition<i32>,
    win_scale: Option<f64>,
    tracker: &WindowTracker,
) -> Option<MiniBarPosition> {
    if !tracker.minibar_ready.load(Ordering::SeqCst) {
        return None;
    }
    if let Ok(mut dock) = tracker.pet_dock.lock() {
        if dock
            .programmatic_move_until
            .is_some_and(|until| Instant::now() < until)
        {
            return None;
        }
        dock.last_move_at = Some(Instant::now());
        dock.anchor_y = pos.y;
    }
    Some(MiniBarPosition {
        x: pos.x,
        y: pos.y,
        scale: win_scale.filter(|s| s.is_finite() && *s >= 1.0),
    })
}

fn cursor_in_monitor_coords(
    app: &AppHandle,
    wa: WorkAreaBounds,
    tracker: &WindowTracker,
) -> Option<(f64, f64)> {
    let cursor = app.cursor_position().ok()?;
    #[cfg(target_os = "macos")]
    {
        let primary_scale = tracker.cached_primary_scale();
        let ratio = wa.scale / primary_scale;
        Some((cursor.x * ratio, cursor.y * ratio))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (wa, tracker);
        Some((cursor.x, cursor.y))
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PetDockStepResult {
    pub persisted: Option<(PetDockEdge, MiniBarPosition)>,
    pub expanded: bool,
}

pub fn step_pet_dock_watcher(
    app: &AppHandle,
    auto_hide: bool,
    force_expanded: bool,
    pet_visible: bool,
    is_mouse_down: bool,
    tracker: &WindowTracker,
) -> PetDockStepResult {
    let mut result = PetDockStepResult::default();
    if !pet_visible
        || !tracker.minibar_ready.load(Ordering::SeqCst)
        || tracker.prompt_visible.load(Ordering::SeqCst)
    {
        return result;
    }
    let Some(w) = app.get_webview_window("minibar") else {
        return result;
    };
    let now = Instant::now();

    // 1. Finalize active drag when left mouse button is released and move settled
    let drag_ready_to_finish = {
        let dock = tracker.pet_dock.lock().unwrap();
        if dock.dragging && !is_mouse_down {
            let move_settled = dock
                .last_move_at
                .is_some_and(|t| now.duration_since(t) >= Duration::from_millis(90));
            let no_move_timeout = dock.last_move_at.is_none()
                && dock
                    .drag_started_at
                    .is_some_and(|t| now.duration_since(t) >= Duration::from_millis(200));
            move_settled || no_move_timeout
        } else {
            false
        }
    };

    if drag_ready_to_finish {
        let cur_pos = w.outer_position().unwrap_or(PhysicalPosition::new(0, 0));
        let cur_size = w.outer_size().unwrap_or(PhysicalSize::new(148, 136));
        let win_scale = w.scale_factor().unwrap_or(1.0).max(1.0);
        let m = find_monitor_for_rect(
            app,
            cur_pos.x,
            cur_pos.y,
            cur_size.width as i32,
            cur_size.height as i32,
            win_scale,
        );
        let wa = m.as_ref().map(work_area_from_monitor).unwrap_or(WorkAreaBounds {
            x: 0,
            y: 0,
            w: 1440,
            h: 900,
            scale: win_scale,
        });
        #[cfg(target_os = "macos")]
        let (norm_x, norm_y) = (
            ((cur_pos.x as f64 / win_scale) * wa.scale).round() as i32,
            ((cur_pos.y as f64 / win_scale) * wa.scale).round() as i32,
        );
        #[cfg(not(target_os = "macos"))]
        let (norm_x, norm_y) = (cur_pos.x, cur_pos.y);

        let exp_w = (PET_W * wa.scale).round() as i32;
        let exp_h = (PET_H * wa.scale).round() as i32;
        let prev_edge = tracker.pet_dock.lock().unwrap().edge;
        let (new_edge, snapped_x, snapped_y) = evaluate_edge_dock(
            norm_x,
            norm_y,
            exp_w,
            exp_h,
            wa.x,
            wa.y,
            wa.w,
            wa.h,
            wa.scale,
            auto_hide,
            prev_edge,
        );
        let snapped_pos = PhysicalPosition::new(snapped_x, snapped_y);
        set_minibar_bounds_programmatic(
            &w,
            tracker,
            snapped_pos,
            PhysicalSize::new(exp_w as u32, exp_h as u32),
            wa.scale,
        );

        {
            let mut dock = tracker.pet_dock.lock().unwrap();
            dock.edge = new_edge;
            dock.tucked = false;
            dock.dragging = false;
            dock.pointer_inside = false;
            dock.drag_started_at = None;
            dock.last_move_at = None;
            dock.collapse_pending_since = None;
            dock.leave_since = None;
            dock.anchor_y = snapped_y;
            dock.work_area = Some(wa);
        }
        tracker.refresh_primary_scale(app);
        emit_pet_dock_state(app, tracker);
        result.persisted = Some((
            new_edge,
            MiniBarPosition {
                x: snapped_x,
                y: snapped_y,
                scale: Some(wa.scale),
            },
        ));
        return result;
    }

    // 2. Check edge auto-hide / peek / expand state
    let snapshot = {
        let dock = tracker.pet_dock.lock().unwrap();
        (
            dock.edge,
            dock.tucked,
            dock.dragging,
            dock.menu_open,
            dock.pointer_inside,
            dock.leave_since,
            dock.collapse_pending_since,
            dock.anchor_y,
            dock.work_area,
        )
    };
    let (edge, tucked, dragging, menu_open, pointer_inside, leave_since, collapse_pending_since, anchor_y, wa_opt) =
        snapshot;

    if dragging {
        return result;
    }

    if !auto_hide {
        if edge != PetDockEdge::None || tucked {
            if let Some(wa) = wa_opt {
                let (pos, size) = expanded_bounds_for_edge(edge, wa, anchor_y);
                set_minibar_bounds_programmatic(&w, tracker, pos, size, wa.scale);
            }
            {
                let mut dock = tracker.pet_dock.lock().unwrap();
                dock.edge = PetDockEdge::None;
                dock.tucked = false;
                dock.leave_since = None;
                dock.collapse_pending_since = None;
            }
            emit_pet_dock_state(app, tracker);
            if tucked {
                promote_overlay_window(&w, OVERLAY_LEVEL_PET, true);
                result.expanded = true;
            }
        }
        return result;
    }

    if edge == PetDockEdge::None {
        return result;
    }
    let Some(wa) = wa_opt else {
        return result;
    };

    if force_expanded || menu_open {
        if tucked {
            let (pos, size) = expanded_bounds_for_edge(edge, wa, anchor_y);
            set_minibar_bounds_programmatic(&w, tracker, pos, size, wa.scale);
            {
                let mut dock = tracker.pet_dock.lock().unwrap();
                dock.tucked = false;
                dock.leave_since = None;
                dock.collapse_pending_since = None;
            }
            emit_pet_dock_state(app, tracker);
            promote_overlay_window(&w, OVERLAY_LEVEL_PET, true);
            result.expanded = true;
        } else {
            let mut dock = tracker.pet_dock.lock().unwrap();
            dock.leave_since = None;
            dock.collapse_pending_since = None;
        }
        return result;
    }

    if tucked {
        let (p_pos, p_size) = peek_bounds_for_edge(edge, wa, anchor_y);
        let pad_x = 6.0 * wa.scale;
        let pad_y = 8.0 * wa.scale;
        let cursor_hits_peek = cursor_in_monitor_coords(app, wa, tracker).is_some_and(|(cx, cy)| {
            let min_x = match edge {
                PetDockEdge::Left => wa.x as f64 - 2.0 * wa.scale,
                PetDockEdge::Right => p_pos.x as f64 - pad_x,
                PetDockEdge::None => p_pos.x as f64,
            };
            let max_x = match edge {
                PetDockEdge::Left => p_pos.x as f64 + p_size.width as f64 + pad_x,
                PetDockEdge::Right => (wa.x + wa.w) as f64 + 2.0 * wa.scale,
                PetDockEdge::None => p_pos.x as f64 + p_size.width as f64,
            };
            cx >= min_x
                && cx <= max_x
                && cy >= p_pos.y as f64 - pad_y
                && cy <= p_pos.y as f64 + p_size.height as f64 + pad_y
        });

        if pointer_inside || cursor_hits_peek {
            let (e_pos, e_size) = expanded_bounds_for_edge(edge, wa, anchor_y);
            set_minibar_bounds_programmatic(&w, tracker, e_pos, e_size, wa.scale);
            {
                let mut dock = tracker.pet_dock.lock().unwrap();
                dock.tucked = false;
                dock.collapse_pending_since = None;
                dock.leave_since = None;
            }
            emit_pet_dock_state(app, tracker);
            promote_overlay_window(&w, OVERLAY_LEVEL_PET, true);
            result.expanded = true;
        } else if let Some(since) = collapse_pending_since {
            if now.duration_since(since) >= Duration::from_millis(190) {
                set_minibar_bounds_programmatic(&w, tracker, p_pos, p_size, wa.scale);
                let mut dock = tracker.pet_dock.lock().unwrap();
                dock.collapse_pending_since = None;
            }
        }
    } else {
        let (e_pos, e_size) = expanded_bounds_for_edge(edge, wa, anchor_y);
        let pad = 14.0 * wa.scale;
        let is_inside = match cursor_in_monitor_coords(app, wa, tracker) {
            Some((cx, cy)) => {
                cx >= e_pos.x as f64 - pad
                    && cx <= e_pos.x as f64 + e_size.width as f64 + pad
                    && cy >= e_pos.y as f64 - pad
                    && cy <= e_pos.y as f64 + e_size.height as f64 + pad
            }
            None => pointer_inside,
        };

        if is_inside {
            if leave_since.is_some() {
                tracker.pet_dock.lock().unwrap().leave_since = None;
            }
        } else if let Some(left_at) = leave_since {
            if now.duration_since(left_at) >= Duration::from_millis(480) {
                {
                    let mut dock = tracker.pet_dock.lock().unwrap();
                    dock.tucked = true;
                    dock.pointer_inside = false;
                    dock.leave_since = None;
                    dock.collapse_pending_since = Some(now);
                }
                emit_pet_dock_state(app, tracker);
            }
        } else {
            tracker.pet_dock.lock().unwrap().leave_since = Some(now);
        }
    }

    result
}

pub fn show_prompt(app: &AppHandle, tracker: &WindowTracker) {
    let Some(w) = app.get_webview_window("prompt") else {
        return;
    };
    tracker.prompt_visible.store(true, Ordering::SeqCst);

    if tracker.minibar_ready.load(Ordering::SeqCst) {
        if let Some(mw) = app.get_webview_window("minibar") {
            let pending_peek = {
                let mut dock = tracker.pet_dock.lock().unwrap();
                dock.pointer_inside = false;
                dock.leave_since = None;
                if dock.tucked
                    && dock.collapse_pending_since.take().is_some()
                    && dock.edge != PetDockEdge::None
                {
                    dock.work_area.map(|wa| (dock.edge, wa, dock.anchor_y))
                } else {
                    None
                }
            };
            if let Some((edge, wa, anchor_y)) = pending_peek {
                let (p_pos, p_size) = peek_bounds_for_edge(edge, wa, anchor_y);
                set_minibar_bounds_programmatic(&mw, tracker, p_pos, p_size, wa.scale);
            }
            tracker.pet_suppressed_by_prompt.store(true, Ordering::SeqCst);
            let _ = app.emit_to("minibar", "pet-visibility", false);
            hide_overlay_window(&mw);
        }
    }

    let _ = w.set_visible_on_all_workspaces(true);
    position_active_notification(app, &w, PROMPT_W, PROMPT_H, 16.0, 12.0);
    let _ = app.emit_to("prompt", "prompt-show", ());
    show_overlay_non_activating(&w, OVERLAY_LEVEL_PROMPT);
}

pub fn hide_prompt(app: &AppHandle, restore_pet: bool, tracker: &WindowTracker) {
    tracker.prompt_visible.store(false, Ordering::SeqCst);
    let _ = app.emit_to("prompt", "prompt-hide", ());
    if let Some(w) = app.get_webview_window("prompt") {
        hide_overlay_window(&w);
    }

    let was_suppressed = tracker
        .pet_suppressed_by_prompt
        .swap(false, Ordering::SeqCst);
    if was_suppressed && restore_pet && tracker.minibar_ready.load(Ordering::SeqCst) {
        {
            let mut dock = tracker.pet_dock.lock().unwrap();
            if dock.edge != PetDockEdge::None && !dock.tucked {
                dock.leave_since = Some(Instant::now());
            }
        }
        if let Some(mw) = app.get_webview_window("minibar") {
            let _ = app.emit_to("minibar", "pet-visibility", true);
            show_overlay_non_activating(&mw, OVERLAY_LEVEL_PET);
            emit_pet_dock_state(app, tracker);
        }
        tracker.wake_dock_watcher();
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
    let prompt_visible = tracker.prompt_visible.load(Ordering::SeqCst);
    #[cfg(target_os = "windows")]
    let vertical_margin = toast_bottom_margin(prompt_visible);
    #[cfg(not(target_os = "windows"))]
    let vertical_margin = toast_top_margin(prompt_visible);
    position_active_notification(app, &w, TOAST_W, TOAST_H, 16.0, vertical_margin);
    let _ = app.emit_to("toast", "toast-show", &payload);
    show_overlay_non_activating(&w, OVERLAY_LEVEL_TOAST);

    let secs = payload.seconds.max(2);
    let app_handle = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(secs));
        let tracker = app_handle.state::<WindowTracker>();
        if tracker.toast_seq.load(Ordering::SeqCst) == seq {
            if let Some(toast_win) = app_handle.get_webview_window("toast") {
                hide_overlay_window(&toast_win);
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
    #[cfg(target_os = "windows")]
    apply_win_dwm_dark_mode(win, matches!(effective, Theme::Dark));
}

pub fn sync_theme(app: &AppHandle, mode: ThemeMode) {
    if let Some(w) = app.get_webview_window("main") {
        apply_window_theme(&w, mode);
    }
    if let Some(mb) = app.get_webview_window("minibar") {
        apply_overlay_theme(&mb, mode);
    }
    if let Some(prompt) = app.get_webview_window("prompt") {
        apply_overlay_theme(&prompt, mode);
    }
    if let Some(toast) = app.get_webview_window("toast") {
        apply_overlay_theme(&toast, mode);
    }
}

pub fn sync_language(app: &AppHandle, lang: Language) {
    for label in ["main", "minibar", "prompt", "toast"] {
        if let Some(w) = app.get_webview_window(label) {
            let _ = w.set_title(i18n::window_title(label, lang));
        }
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

    let (win_w, win_h) = find_active_monitor(app)
        .or_else(|| app.primary_monitor().ok().flatten())
        .map(|m| {
            let wa = work_area_from_monitor(&m);
            compute_main_window_size(wa.w, wa.h, wa.scale)
        })
        .unwrap_or((MAIN_W, MAIN_H));
    let min_w = MAIN_MIN_W.min(win_w);
    let min_h = MAIN_MIN_H.min(win_h);

    let requested = match mode {
        ThemeMode::System => None,
        ThemeMode::Dark => Some(Theme::Dark),
        ThemeMode::Light => Some(Theme::Light),
    };
    let mut builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App(url.into()))
        .title(title)
        .inner_size(win_w, win_h)
        .min_inner_size(min_w, min_h)
        .max_inner_size(MAIN_MAX_W, MAIN_MAX_H)
        .resizable(true)
        .maximizable(false)
        .center()
        .visible(true)
        .disable_drag_drop_handler();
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
                #[cfg(target_os = "windows")]
                apply_win_dwm_dark_mode(&win_clone, matches!(*native_theme, Theme::Dark));
            }
            _ => {}
        });
        let _ = win.set_focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_snap_and_undock_geometry_calculations() {
        let wa_x = 0;
        let wa_y = 25;
        let wa_w = 1440;
        let wa_h = 875;
        let win_w = 296; // 148 * 2
        let win_h = 272; // 136 * 2
        let scale = 2.0;

        // Within 22px logical (44px phys) of left edge -> snaps left
        let (e1, x1, y1) = evaluate_edge_dock(
            30, 300, win_w, win_h, wa_x, wa_y, wa_w, wa_h, scale, true, PetDockEdge::None,
        );
        assert_eq!(e1, PetDockEdge::Left);
        assert_eq!(x1, 0);
        assert_eq!(y1, 300);

        // Within 22px logical (44px phys) of right edge -> snaps right
        let right_x = wa_x + wa_w - win_w;
        let (e2, x2, _) = evaluate_edge_dock(
            right_x - 35, 300, win_w, win_h, wa_x, wa_y, wa_w, wa_h, scale, true, PetDockEdge::None,
        );
        assert_eq!(e2, PetDockEdge::Right);
        assert_eq!(x2, right_x);

        // While docked left, small move within 32px logical (64px phys) stays docked
        let (e3, x3, _) = evaluate_edge_dock(
            52, 300, win_w, win_h, wa_x, wa_y, wa_w, wa_h, scale, true, PetDockEdge::Left,
        );
        assert_eq!(e3, PetDockEdge::Left);
        assert_eq!(x3, 0);

        // Moving past 32px logical (64px phys) undocks cleanly
        let (e4, x4, _) = evaluate_edge_dock(
            80, 300, win_w, win_h, wa_x, wa_y, wa_w, wa_h, scale, true, PetDockEdge::Left,
        );
        assert_eq!(e4, PetDockEdge::None);
        assert_eq!(x4, 80);

        // With auto_hide disabled, never snaps to edge
        let (e5, x5, _) = evaluate_edge_dock(
            0, 300, win_w, win_h, wa_x, wa_y, wa_w, wa_h, scale, false, PetDockEdge::Right,
        );
        assert_eq!(e5, PetDockEdge::None);
        assert_eq!(x5, 8); // clamped by 4 * scale padding
    }

    #[test]
    fn top_right_banner_and_toast_stacking_geometry() {
        let (x, y, w, h) =
            compute_top_right_bounds(0, 25, 1728, 2.0, PROMPT_W, PROMPT_H, 16.0, 12.0);
        assert_eq!(w, 712);
        assert_eq!(h, 200);
        assert_eq!(x, 1728 - 712 - 32);
        assert_eq!(y, 25 + 24);

        assert_eq!(toast_top_margin(false), 12.0);
        assert_eq!(toast_top_margin(true), 122.0);

        let (tx, ty, tw, th) = compute_top_right_bounds(
            0,
            25,
            1728,
            2.0,
            TOAST_W,
            TOAST_H,
            16.0,
            toast_top_margin(true),
        );
        assert_eq!(tx, x);
        assert_eq!(tw, 712);
        assert_eq!(th, 148);
        // Toast sits 10 logical px (20 phys px) below prompt bottom
        assert_eq!(ty, y + h as i32 + 20);
    }

    #[test]
    fn windows_bottom_right_banner_and_upward_toast_stacking_geometry() {
        // 1080p Windows display at 100% DPI with 48px taskbar (work area height = 1032)
        let (px, py, pw, ph) = compute_bottom_right_bounds(
            0, 0, 1920, 1032, 1.0, PROMPT_W, PROMPT_H, 16.0, 12.0,
        );
        assert_eq!((pw, ph), (356, 100));
        assert_eq!(px, 1920 - 356 - 16);
        assert_eq!(py, 1032 - 100 - 12);

        // Toast alone sits 12px above taskbar
        assert_eq!(toast_bottom_margin(false), 12.0);
        let (_, ty_alone, _, th_alone) = compute_bottom_right_bounds(
            0,
            0,
            1920,
            1032,
            1.0,
            TOAST_W,
            TOAST_H,
            16.0,
            toast_bottom_margin(false),
        );
        assert_eq!(ty_alone + th_alone as i32, 1032 - 12);

        // Toast with prompt visible stacks cleanly 10px ABOVE prompt
        assert_eq!(toast_bottom_margin(true), 122.0);
        let (tx, ty, tw, th) = compute_bottom_right_bounds(
            0,
            0,
            1920,
            1032,
            1.0,
            TOAST_W,
            TOAST_H,
            16.0,
            toast_bottom_margin(true),
        );
        assert_eq!(tx, px);
        assert_eq!((tw, th), (356, 74));
        assert_eq!(ty + th as i32 + 10, py);

        // Mixed-DPI Windows secondary monitor at 150% DPI (offset x=1920, 3840x2100 work area)
        let (px2, py2, pw2, ph2) = compute_bottom_right_bounds(
            1920, 0, 3840, 2100, 1.5, PROMPT_W, PROMPT_H, 16.0, 12.0,
        );
        let (tx2, ty2, tw2, th2) = compute_bottom_right_bounds(
            1920,
            0,
            3840,
            2100,
            1.5,
            TOAST_W,
            TOAST_H,
            16.0,
            toast_bottom_margin(true),
        );
        assert_eq!((pw2, ph2), (534, 150));
        assert_eq!((tw2, th2), (534, 111));
        assert_eq!(px2, tx2);
        // 10 logical px * 1.5 = 15 physical px gap between toast bottom and prompt top
        assert_eq!(ty2 + th2 as i32 + 15, py2);
    }

    #[test]
    fn main_window_size_clamps_for_small_displays() {
        // 13" MacBook Air Retina: 2880x1620 phys @ 2.0x -> 1440x810 logical
        assert_eq!(compute_main_window_size(2880, 1620, 2.0), (520.0, 640.0));
        // Windows 1080p @ 150% DPI (48px taskbar -> 1920x1008 phys -> 1280x672 logical)
        assert_eq!(compute_main_window_size(1920, 1008, 1.5), (520.0, 596.0));
        // Windows 1366x768 @ 100% DPI (48px taskbar -> 1366x720)
        assert_eq!(compute_main_window_size(1366, 720, 1.0), (520.0, 640.0));
        // Very short 1280x560 work area @ 100% DPI -> clamps height safely below work area
        assert_eq!(compute_main_window_size(1280, 560, 1.0), (520.0, 484.0));
    }

    #[test]
    fn windows_fractional_dpi_edge_dock_geometry() {
        // Windows 125% DPI secondary monitor at x=1920
        let scale = 1.25;
        let wa_x = 1920;
        let wa_y = 0;
        let wa_w = 2560;
        let wa_h = 1380;
        let win_w = (PET_W * scale).round() as i32; // 185
        let win_h = (PET_H * scale).round() as i32; // 170

        // Snap left within 22 * 1.25 = 28px
        let (e1, x1, _) = evaluate_edge_dock(
            wa_x + 24, 400, win_w, win_h, wa_x, wa_y, wa_w, wa_h, scale, true, PetDockEdge::None,
        );
        assert_eq!(e1, PetDockEdge::Left);
        assert_eq!(x1, wa_x);

        // Snap right within 28px
        let right_x = wa_x + wa_w - win_w;
        let (e2, x2, _) = evaluate_edge_dock(
            right_x - 20, 400, win_w, win_h, wa_x, wa_y, wa_w, wa_h, scale, true, PetDockEdge::None,
        );
        assert_eq!(e2, PetDockEdge::Right);
        assert_eq!(x2, right_x);
    }
}
