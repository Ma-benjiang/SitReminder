#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::{c_char, c_void, CStr};
    use std::ptr;

    const CG_WINDOW_LIST_ON_SCREEN_EXCLUDE_DESKTOP: u32 = 1 | 16;
    const CF_STRING_ENCODING_UTF8: u32 = 134_217_984;
    const CF_NUMBER_SINT64_TYPE: isize = 4;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct CGPoint {
        x: f64,
        y: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct CGSize {
        width: f64,
        height: f64,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct CGRect {
        origin: CGPoint,
        size: CGSize,
    }

    struct CfRef(*const c_void);

    impl Drop for CfRef {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) };
            }
        }
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGGetActiveDisplayList(
            max_displays: u32,
            active_displays: *mut u32,
            display_count: *mut u32,
        ) -> i32;
        fn CGDisplayBounds(display: u32) -> CGRect;
        fn CGWindowListCopyWindowInfo(option: u32, relative_to_window: u32) -> *const c_void;
        fn CGRectMakeWithDictionaryRepresentation(
            dict: *const c_void,
            rect: *mut CGRect,
        ) -> bool;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFArrayGetCount(the_array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(the_array: *const c_void, idx: isize) -> *const c_void;
        fn CFDictionaryGetValue(the_dict: *const c_void, key: *const c_void) -> *const c_void;
        fn CFNumberGetValue(
            number: *const c_void,
            the_type: isize,
            value_ptr: *mut c_void,
        ) -> bool;
        fn CFStringCreateWithCString(
            alloc: *const c_void,
            c_str: *const c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFStringGetCString(
            the_string: *const c_void,
            buffer: *mut c_char,
            buffer_size: isize,
            encoding: u32,
        ) -> bool;
        fn CFRelease(cf: *const c_void);
    }

    fn cf_string(bytes_nul: &[u8]) -> CfRef {
        let ptr = unsafe {
            CFStringCreateWithCString(
                ptr::null(),
                bytes_nul.as_ptr() as *const c_char,
                CF_STRING_ENCODING_UTF8,
            )
        };
        CfRef(ptr)
    }

    unsafe fn dict_i64(dict: *const c_void, key: &CfRef) -> Option<i64> {
        if key.0.is_null() {
            return None;
        }
        let val = CFDictionaryGetValue(dict, key.0);
        if val.is_null() {
            return None;
        }
        let mut out: i64 = 0;
        if CFNumberGetValue(
            val,
            CF_NUMBER_SINT64_TYPE,
            (&mut out as *mut i64).cast::<c_void>(),
        ) {
            Some(out)
        } else {
            None
        }
    }

    unsafe fn dict_rect(dict: *const c_void, key: &CfRef) -> Option<CGRect> {
        if key.0.is_null() {
            return None;
        }
        let val = CFDictionaryGetValue(dict, key.0);
        if val.is_null() {
            return None;
        }
        let mut rect = CGRect::default();
        if CGRectMakeWithDictionaryRepresentation(val, &mut rect) {
            Some(rect)
        } else {
            None
        }
    }

    unsafe fn dict_string(dict: *const c_void, key: &CfRef) -> Option<String> {
        if key.0.is_null() {
            return None;
        }
        let val = CFDictionaryGetValue(dict, key.0);
        if val.is_null() {
            return None;
        }
        let mut buf = [0u8; 256];
        if CFStringGetCString(
            val,
            buf.as_mut_ptr() as *mut c_char,
            buf.len() as isize,
            CF_STRING_ENCODING_UTF8,
        ) {
            let cstr = CStr::from_ptr(buf.as_ptr() as *const c_char);
            Some(cstr.to_string_lossy().into_owned())
        } else {
            None
        }
    }

    fn is_ignored_owner(owner: &str) -> bool {
        matches!(
            owner,
            "Window Server"
                | "Dock"
                | "Control Center"
                | "控制中心"
                | "Notification Center"
                | "通知中心"
                | "Finder"
                | "访达"
                | "Wallpaper"
                | "壁纸"
                | "Spotlight"
                | "聚焦"
                | "loginwindow"
                | "ScreenSaverEngine"
                | "久坐提醒"
                | "sit-reminder"
        )
    }

    fn center_inside(rect: CGRect, display: CGRect) -> bool {
        let cx = rect.origin.x + rect.size.width * 0.5;
        let cy = rect.origin.y + rect.size.height * 0.5;
        cx >= display.origin.x
            && cx <= display.origin.x + display.size.width
            && cy >= display.origin.y
            && cy <= display.origin.y + display.size.height
    }

    fn is_display_fullscreen(d: CGRect, windows: &[(i64, CGRect, String)]) -> bool {
        let has_menubar = windows.iter().any(|(layer, wb, _)| {
            if *layer != 24 {
                return false;
            }
            let overlaps_x =
                wb.origin.x < d.origin.x + d.size.width && (wb.origin.x + wb.size.width) > d.origin.x;
            let near_top_y = (wb.origin.y - d.origin.y).abs() <= 4.0;
            let is_strip = wb.size.height > 0.0 && wb.size.height <= 64.0;
            overlaps_x && near_top_y && is_strip
        });

        let has_dock = windows.iter().any(|(layer, wb, owner)| {
            *layer == 20
                && matches!(owner.as_str(), "Dock" | "程序坞")
                && wb.size.width >= 20.0
                && wb.size.height >= 20.0
                && center_inside(*wb, d)
        });

        for (layer, rect, owner) in windows {
            if *layer < 0 || matches!(*layer, 20 | 21 | 24 | 25) || is_ignored_owner(owner) {
                continue;
            }
            if !center_inside(*rect, d) {
                continue;
            }
            if *layer >= 26
                && rect.size.width >= d.size.width - 4.0
                && rect.size.height >= d.size.height - 4.0
            {
                return true;
            }
            if *layer == 0 && !has_menubar && !has_dock {
                let covers_width =
                    rect.size.width >= d.size.width - 2.0 && (rect.origin.x - d.origin.x).abs() <= 2.0;
                let top_offset = rect.origin.y - d.origin.y;
                let bottom_gap =
                    ((rect.origin.y + rect.size.height) - (d.origin.y + d.size.height)).abs();
                if covers_width && (-2.0..=40.0).contains(&top_offset) && bottom_gap <= 2.0 {
                    return true;
                }
            }
        }
        false
    }

    pub fn is_fullscreen_busy() -> bool {
        let mut display_ids = [0u32; 16];
        let mut count = 0u32;
        let err = unsafe { CGGetActiveDisplayList(16, display_ids.as_mut_ptr(), &mut count) };
        if err != 0 || count == 0 {
            return false;
        }

        let displays: Vec<CGRect> = display_ids[..count as usize]
            .iter()
            .map(|&id| unsafe { CGDisplayBounds(id) })
            .filter(|r| r.size.width > 0.0 && r.size.height > 0.0)
            .collect();
        if displays.is_empty() {
            return false;
        }

        let list = CfRef(unsafe {
            CGWindowListCopyWindowInfo(CG_WINDOW_LIST_ON_SCREEN_EXCLUDE_DESKTOP, 0)
        });
        if list.0.is_null() {
            return false;
        }

        let key_layer = cf_string(b"kCGWindowLayer\0");
        let key_bounds = cf_string(b"kCGWindowBounds\0");
        let key_owner = cf_string(b"kCGWindowOwnerName\0");

        let n = unsafe { CFArrayGetCount(list.0) };
        let mut windows = Vec::with_capacity(n.max(0) as usize);
        for i in 0..n {
            let dict = unsafe { CFArrayGetValueAtIndex(list.0, i) };
            if dict.is_null() {
                continue;
            }
            let Some(layer) = (unsafe { dict_i64(dict, &key_layer) }) else {
                continue;
            };
            let Some(rect) = (unsafe { dict_rect(dict, &key_bounds) }) else {
                continue;
            };
            let owner = (unsafe { dict_string(dict, &key_owner) }).unwrap_or_default();
            windows.push((layer, rect, owner));
        }

        for &d in &displays {
            if is_display_fullscreen(d, &windows) {
                return true;
            }
        }

        false
    }

    #[cfg(test)]
    pub(super) mod mac_tests {
        use super::*;

        fn rect(x: f64, y: f64, w: f64, h: f64) -> CGRect {
            CGRect {
                origin: CGPoint { x, y },
                size: CGSize {
                    width: w,
                    height: h,
                },
            }
        }

        #[test]
        fn fullscreen_ignores_autohide_menubar_maximized_windows() {
            let d = rect(0.0, 0.0, 1440.0, 900.0);

            // Auto-hide menu bar + visible Dock + zoomed VS Code window -> NOT fullscreen
            let with_dock = vec![
                (20, rect(220.0, 830.0, 1000.0, 70.0), "Dock".into()),
                (0, rect(0.0, 0.0, 1440.0, 830.0), "Code".into()),
            ];
            assert!(!is_display_fullscreen(d, &with_dock));

            // Auto-hide menu bar + hidden Dock + non-fullscreen zoomed window leaving bottom gap -> NOT fullscreen
            let zoomed_gap = vec![(0, rect(0.0, 0.0, 1440.0, 876.0), "Safari".into())];
            assert!(!is_display_fullscreen(d, &zoomed_gap));

            // True fullscreen Space (even with 34px notch top offset, flush to bottom) -> fullscreen
            let true_fs = vec![(0, rect(0.0, 34.0, 1440.0, 866.0), "Safari".into())];
            assert!(is_display_fullscreen(d, &true_fs));

            // loginwindow lock shield -> NOT fullscreen
            let lock_shield = vec![(1000, d, "loginwindow".into())];
            assert!(!is_display_fullscreen(d, &lock_shield));

            // Keynote presentation overlay -> fullscreen
            let keynote = vec![(27, d, "Keynote".into())];
            assert!(is_display_fullscreen(d, &keynote));
        }
    }
}

#[cfg(target_os = "macos")]
pub fn is_fullscreen_busy() -> bool {
    mac::is_fullscreen_busy()
}

#[cfg(target_os = "windows")]
pub fn is_fullscreen_busy() -> bool {
    use windows_sys::Win32::UI::Shell::{
        SHQueryUserNotificationState, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_QUIET_TIME,
        QUNS_RUNNING_D3D_FULL_SCREEN,
    };

    let mut state = 0i32;
    let hr = unsafe { SHQueryUserNotificationState(&mut state) };
    if hr < 0 {
        return false;
    }
    matches!(
        state,
        QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE | QUNS_QUIET_TIME
    )
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn is_fullscreen_busy() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fullscreen_detector_runs_safely_on_host() {
        let _ = is_fullscreen_busy();
    }
}
