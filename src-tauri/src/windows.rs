use crate::i18n;
use crate::model::{
    Language, MiniBarPosition, PetDockEdge, PetDockStatePayload, PromptAnchorMode,
    PromptPlacementPayload, ThemeMode, ToastPayload,
};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::window::Color;
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Monitor, PhysicalPosition,
    PhysicalSize, Position, Size, Theme, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};

pub const PET_W: f64 = 148.0;
pub const PET_H: f64 = 136.0;
pub const PET_PEEK_W: f64 = 44.0;
pub const PET_PEEK_H: f64 = 104.0;
pub const SNAP_THRESHOLD: f64 = 22.0;
pub const UNDOCK_THRESHOLD: f64 = 32.0;

pub const PROMPT_BUBBLE_W: f64 = 336.0;
pub const PROMPT_BUBBLE_H: f64 = 148.0;
pub const PROMPT_STANDALONE_W: f64 = 384.0;
pub const PROMPT_STANDALONE_H: f64 = 148.0;
pub const TOAST_W: f64 = 352.0;
pub const TOAST_H: f64 = 76.0;
pub const MAIN_W: f64 = 500.0;
pub const MAIN_H: f64 = 784.0;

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
    pub minibar_ready: AtomicBool,
    pub prompt_visible: AtomicBool,
    pub latest_prompt_placement: Mutex<PromptPlacementPayload>,
    pub pet_dock: Mutex<PetDockRuntime>,
}

impl Default for WindowTracker {
    fn default() -> Self {
        Self {
            latest_toast: Mutex::new(None),
            toast_seq: AtomicU64::new(0),
            minibar_ready: AtomicBool::new(false),
            prompt_visible: AtomicBool::new(false),
            latest_prompt_placement: Mutex::new(PromptPlacementPayload {
                mode: PromptAnchorMode::Standalone,
                tail_y: 74,
            }),
            pet_dock: Mutex::new(PetDockRuntime::default()),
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
            let wa = m.work_area();
            let ms = m.scale_factor().max(1.0);
            #[cfg(target_os = "macos")]
            let area = rect_overlap_area(
                x as f64 / win_scale,
                y as f64 / win_scale,
                w as f64 / win_scale,
                h as f64 / win_scale,
                wa.position.x as f64 / ms,
                wa.position.y as f64 / ms,
                wa.size.width as f64 / ms,
                wa.size.height as f64 / ms,
            );
            #[cfg(not(target_os = "macos"))]
            let area = {
                let _ = (win_scale, ms);
                rect_overlap_area(
                    x as f64,
                    y as f64,
                    w as f64,
                    h as f64,
                    wa.position.x as f64,
                    wa.position.y as f64,
                    wa.size.width as f64,
                    wa.size.height as f64,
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

pub fn compute_prompt_bubble_placement(
    pet_x: i32,
    pet_y: i32,
    pet_w: i32,
    pet_h: i32,
    pet_edge: PetDockEdge,
    wa_x: i32,
    wa_y: i32,
    wa_w: i32,
    wa_h: i32,
    scale: f64,
) -> (PromptAnchorMode, i32, i32, i32) {
    let bw = (PROMPT_BUBBLE_W * scale).round() as i32;
    let bh = (PROMPT_BUBBLE_H * scale).round() as i32;
    let pad = (10.0 * scale).round() as i32;
    let overlap = (16.0 * scale).round() as i32;

    let mode = match pet_edge {
        PetDockEdge::Right => PromptAnchorMode::BubbleLeft,
        PetDockEdge::Left => PromptAnchorMode::BubbleRight,
        PetDockEdge::None => {
            if pet_x + pet_w / 2 >= wa_x + wa_w / 2 {
                PromptAnchorMode::BubbleLeft
            } else {
                PromptAnchorMode::BubbleRight
            }
        }
    };

    let raw_x = match mode {
        PromptAnchorMode::BubbleLeft => pet_x - bw + overlap,
        PromptAnchorMode::BubbleRight => pet_x + pet_w - overlap,
        PromptAnchorMode::Standalone => wa_x + wa_w - bw - pad,
    };

    let min_x = wa_x + pad;
    let max_x = (wa_x + wa_w - bw - pad).max(min_x);
    let bx = raw_x.clamp(min_x, max_x);

    let raw_y = pet_y + (pet_h - bh) / 2;
    let min_y = wa_y + pad;
    let max_y = (wa_y + wa_h - bh - pad).max(min_y);
    let by = raw_y.clamp(min_y, max_y);

    // Pet's visor center is ~52 logical px below the top of the 136px pet window
    let visor_y = pet_y + (52.0 * scale).round() as i32;
    let tail_y = (((visor_y - by) as f64) / scale)
        .round()
        .clamp(28.0, PROMPT_BUBBLE_H - 28.0) as i32;

    (mode, bx, by, tail_y)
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

fn apply_window_bounds(
    win: &WebviewWindow,
    pos: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
    scale: f64,
) {
    let cur_w = win.outer_size().map(|s| s.width).unwrap_or(size.width);
    let shrinking = size.width < cur_w;
    #[cfg(target_os = "macos")]
    {
        let s = scale.max(1.0);
        let l_size = Size::Logical(LogicalSize::new(
            size.width as f64 / s,
            size.height as f64 / s,
        ));
        let l_pos = Position::Logical(LogicalPosition::new(
            pos.x as f64 / s,
            pos.y as f64 / s,
        ));
        if shrinking {
            let _ = win.set_size(l_size);
            let _ = win.set_position(l_pos);
        } else {
            let _ = win.set_position(l_pos);
            let _ = win.set_size(l_size);
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = scale;
        if shrinking {
            let _ = win.set_size(Size::Physical(size));
            let _ = win.set_position(Position::Physical(pos));
        } else {
            let _ = win.set_position(Position::Physical(pos));
            let _ = win.set_size(Size::Physical(size));
        }
    }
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
        apply_window_bounds(
            win,
            PhysicalPosition::new(x, y),
            PhysicalSize::new(phys_w as u32, phys_h as u32),
            scale,
        );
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
        apply_window_bounds(
            win,
            PhysicalPosition::new(x, y),
            PhysicalSize::new(phys_w as u32, phys_h as u32),
            scale,
        );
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
    saved_edge: PetDockEdge,
    auto_hide: bool,
    tracker: &WindowTracker,
) {
    let Some(w) = app.get_webview_window("minibar") else {
        return;
    };
    if show {
        let _ = w.set_visible_on_all_workspaces(true);
        let default_scale = app
            .primary_monitor()
            .ok()
            .flatten()
            .map(|m| m.scale_factor())
            .unwrap_or(1.0);
        let win_scale = w.scale_factor().unwrap_or(default_scale).max(1.0);

        let (edge, pos, wa) = if let Some(saved) = saved_pos {
            let (clamped, wa) = clamp_to_monitor(app, saved.x, saved.y, PET_W, PET_H, win_scale);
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
        let _ = w.show();
    } else {
        tracker.minibar_ready.store(false, Ordering::SeqCst);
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
        let _ = w.hide();
    }
}

pub fn current_prompt_placement(tracker: &WindowTracker) -> PromptPlacementPayload {
    tracker
        .latest_prompt_placement
        .lock()
        .map(|g| *g)
        .unwrap_or(PromptPlacementPayload {
            mode: PromptAnchorMode::Standalone,
            tail_y: 74,
        })
}

fn ensure_pet_expanded_for_prompt(app: &AppHandle, tracker: &WindowTracker) {
    let expand_info = {
        let mut dock = tracker.pet_dock.lock().unwrap();
        if dock.tucked && dock.edge != PetDockEdge::None {
            dock.tucked = false;
            dock.leave_since = None;
            dock.collapse_pending_since = None;
            dock.work_area.map(|wa| (dock.edge, wa, dock.anchor_y))
        } else {
            if dock.edge != PetDockEdge::None {
                dock.leave_since = None;
                dock.collapse_pending_since = None;
            }
            None
        }
    };
    if let Some((edge, wa, anchor_y)) = expand_info {
        if let Some(mw) = app.get_webview_window("minibar") {
            let (pos, size) = expanded_bounds_for_edge(edge, wa, anchor_y);
            set_minibar_bounds_programmatic(&mw, tracker, pos, size, wa.scale);
        }
        emit_pet_dock_state(app, tracker);
    }
}

fn resolve_pet_bubble_placement(
    app: &AppHandle,
    tracker: &WindowTracker,
) -> Option<(PromptPlacementPayload, PhysicalPosition<i32>, PhysicalSize<u32>, f64)> {
    if !tracker.minibar_ready.load(Ordering::SeqCst) {
        return None;
    }
    let mw = app.get_webview_window("minibar")?;
    let (dock_edge, dock_wa, dock_anchor_y) = {
        let dock = tracker.pet_dock.lock().unwrap();
        (dock.edge, dock.work_area, dock.anchor_y)
    };

    let (pet_x, pet_y, pet_w, pet_h, wa) = if dock_edge != PetDockEdge::None {
        let wa = dock_wa?;
        let (ep, es) = expanded_bounds_for_edge(dock_edge, wa, dock_anchor_y);
        (ep.x, ep.y, es.width as i32, es.height as i32, wa)
    } else {
        let pos = mw.outer_position().ok()?;
        let size = mw.outer_size().ok()?;
        let win_scale = mw.scale_factor().unwrap_or(1.0).max(1.0);
        let m = find_monitor_for_rect(
            app,
            pos.x,
            pos.y,
            size.width as i32,
            size.height as i32,
            win_scale,
        )?;
        let wa = work_area_from_monitor(&m);
        #[cfg(target_os = "macos")]
        let (px, py) = (
            ((pos.x as f64 / win_scale) * wa.scale).round() as i32,
            ((pos.y as f64 / win_scale) * wa.scale).round() as i32,
        );
        #[cfg(not(target_os = "macos"))]
        let (px, py) = (pos.x, pos.y);
        let pw = (PET_W * wa.scale).round() as i32;
        let ph = (PET_H * wa.scale).round() as i32;
        (px, py, pw, ph, wa)
    };

    let (mode, bx, by, tail_y) = compute_prompt_bubble_placement(
        pet_x, pet_y, pet_w, pet_h, dock_edge, wa.x, wa.y, wa.w, wa.h, wa.scale,
    );
    let placement = PromptPlacementPayload { mode, tail_y };
    let bsize = PhysicalSize::new(
        (PROMPT_BUBBLE_W * wa.scale).round() as u32,
        (PROMPT_BUBBLE_H * wa.scale).round() as u32,
    );
    Some((placement, PhysicalPosition::new(bx, by), bsize, wa.scale))
}

pub fn begin_pet_drag(app: &AppHandle, tracker: &WindowTracker) {
    let Some(w) = app.get_webview_window("minibar") else {
        return;
    };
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
}

pub fn handle_pet_moved(
    pos: PhysicalPosition<i32>,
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
    Some(MiniBarPosition { x: pos.x, y: pos.y })
}

fn cursor_in_monitor_coords(app: &AppHandle, wa: WorkAreaBounds) -> Option<(f64, f64)> {
    let cursor = app.cursor_position().ok()?;
    #[cfg(target_os = "macos")]
    {
        let primary_scale = app
            .primary_monitor()
            .ok()
            .flatten()
            .map(|m| m.scale_factor())
            .unwrap_or(1.0)
            .max(1.0);
        let ratio = wa.scale / primary_scale;
        Some((cursor.x * ratio, cursor.y * ratio))
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = wa;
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
    if !pet_visible || !tracker.minibar_ready.load(Ordering::SeqCst) {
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
        emit_pet_dock_state(app, tracker);
        result.persisted = Some((
            new_edge,
            MiniBarPosition {
                x: snapped_x,
                y: snapped_y,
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
        let cursor_hits_peek = cursor_in_monitor_coords(app, wa).is_some_and(|(cx, cy)| {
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
        let is_inside = match cursor_in_monitor_coords(app, wa) {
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

fn apply_prompt_placement(app: &AppHandle, pet_visible: bool, tracker: &WindowTracker) {
    let Some(w) = app.get_webview_window("prompt") else {
        return;
    };
    let _ = w.set_visible_on_all_workspaces(true);
    if pet_visible {
        ensure_pet_expanded_for_prompt(app, tracker);
    }
    let placement = if pet_visible {
        if let Some((pl, bpos, bsize, bscale)) = resolve_pet_bubble_placement(app, tracker) {
            apply_window_bounds(&w, bpos, bsize, bscale);
            pl
        } else {
            position_bottom_right(app, &w, PROMPT_STANDALONE_W, PROMPT_STANDALONE_H, 20.0, 20.0);
            PromptPlacementPayload {
                mode: PromptAnchorMode::Standalone,
                tail_y: 74,
            }
        }
    } else {
        position_bottom_right(app, &w, PROMPT_STANDALONE_W, PROMPT_STANDALONE_H, 20.0, 20.0);
        PromptPlacementPayload {
            mode: PromptAnchorMode::Standalone,
            tail_y: 74,
        }
    };

    if let Ok(mut guard) = tracker.latest_prompt_placement.lock() {
        *guard = placement;
    }
    let _ = app.emit_to("prompt", "prompt-show", placement);
}

pub fn show_prompt(app: &AppHandle, pet_visible: bool, tracker: &WindowTracker) {
    let Some(w) = app.get_webview_window("prompt") else {
        return;
    };
    tracker.prompt_visible.store(true, Ordering::SeqCst);
    apply_prompt_placement(app, pet_visible, tracker);
    let _ = w.show();
}

pub fn reposition_prompt_if_visible(app: &AppHandle, pet_visible: bool, tracker: &WindowTracker) {
    if tracker.prompt_visible.load(Ordering::SeqCst) {
        apply_prompt_placement(app, pet_visible, tracker);
    }
}

pub fn hide_prompt(app: &AppHandle, tracker: &WindowTracker) {
    tracker.prompt_visible.store(false, Ordering::SeqCst);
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
    fn prompt_bubble_placement_anchors_next_to_pet_on_left_and_right_edges() {
        let wa_x = 0;
        let wa_y = 25;
        let wa_w = 1440;
        let wa_h = 875;
        let scale = 2.0;
        let pet_w = (PET_W * scale) as i32; // 296
        let pet_h = (PET_H * scale) as i32; // 272
        let bw = (PROMPT_BUBBLE_W * scale) as i32; // 672

        // Right-docked pet near bottom -> BubbleLeft, vertically clamped, tail aims at pet visor
        let right_pet_x = wa_w - pet_w;
        let bottom_pet_y = wa_y + wa_h - pet_h - 40;
        let (m1, bx1, by1, tail1) = compute_prompt_bubble_placement(
            right_pet_x,
            bottom_pet_y,
            pet_w,
            pet_h,
            PetDockEdge::Right,
            wa_x,
            wa_y,
            wa_w,
            wa_h,
            scale,
        );
        assert_eq!(m1, PromptAnchorMode::BubbleLeft);
        assert!(bx1 + bw <= right_pet_x + (16.0 * scale) as i32);
        assert!(by1 + (PROMPT_BUBBLE_H * scale) as i32 <= wa_y + wa_h);
        assert!((28..=120).contains(&tail1));

        // Left-docked pet in middle -> BubbleRight, tail centered near visor
        let (m2, bx2, _, tail2) = compute_prompt_bubble_placement(
            0,
            400,
            pet_w,
            pet_h,
            PetDockEdge::Left,
            wa_x,
            wa_y,
            wa_w,
            wa_h,
            scale,
        );
        assert_eq!(m2, PromptAnchorMode::BubbleRight);
        assert_eq!(bx2, pet_w - (16.0 * scale) as i32);
        assert!((28..=120).contains(&tail2));
    }
}
