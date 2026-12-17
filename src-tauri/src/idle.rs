#[cfg(target_os = "macos")]
fn iokit_hid_idle_secs() -> Option<f64> {
    use std::ffi::c_void;

    const UTF8_ENCODING: u32 = 0x0800_0100;
    const CF_NUMBER_SINT64_TYPE: isize = 4;

    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOServiceMatching(name: *const std::ffi::c_char) -> *mut c_void;
        fn IOServiceGetMatchingService(main_port: u32, matching: *mut c_void) -> u32;
        fn IORegistryEntryCreateCFProperty(
            entry: u32,
            key: *const c_void,
            allocator: *const c_void,
            options: u32,
        ) -> *const c_void;
        fn IOObjectRelease(object: u32) -> i32;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(
            alloc: *const c_void,
            c_str: *const std::ffi::c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFGetTypeID(cf: *const c_void) -> usize;
        fn CFNumberGetTypeID() -> usize;
        fn CFNumberGetValue(
            number: *const c_void,
            the_type: isize,
            value_ptr: *mut c_void,
        ) -> bool;
        fn CFRelease(cf: *const c_void);
    }

    unsafe {
        let matching = IOServiceMatching(c"IOHIDSystem".as_ptr());
        if matching.is_null() {
            return None;
        }
        let service = IOServiceGetMatchingService(0, matching);
        if service == 0 {
            return None;
        }
        let key = CFStringCreateWithCString(
            std::ptr::null(),
            c"HIDIdleTime".as_ptr(),
            UTF8_ENCODING,
        );
        if key.is_null() {
            IOObjectRelease(service);
            return None;
        }
        let prop = IORegistryEntryCreateCFProperty(service, key, std::ptr::null(), 0);
        let mut out: Option<f64> = None;
        if !prop.is_null() {
            if CFGetTypeID(prop) == CFNumberGetTypeID() {
                let mut nanos: i64 = 0;
                if CFNumberGetValue(
                    prop,
                    CF_NUMBER_SINT64_TYPE,
                    (&mut nanos as *mut i64).cast::<c_void>(),
                ) && nanos >= 0
                {
                    out = Some((nanos as f64) / 1_000_000_000.0);
                }
            }
            CFRelease(prop);
        }
        CFRelease(key);
        IOObjectRelease(service);
        out.filter(|v| v.is_finite() && *v >= 0.0)
    }
}

#[cfg(target_os = "macos")]
pub fn seconds_since_last_input() -> f64 {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        // CGEventSourceStateID:
        //   0 = kCGEventSourceStateCombinedSessionState
        //   1 = kCGEventSourceStateHIDSystemState
        // CGEventType: u32::MAX = kCGAnyInputEventType
        fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> f64;
    }

    let mut best: Option<f64> = iokit_hid_idle_secs();

    for state_id in [1, 0] {
        let secs = unsafe { CGEventSourceSecondsSinceLastEventType(state_id, u32::MAX) };
        if secs.is_finite() && secs >= 0.0 {
            best = Some(match best {
                Some(prev) => prev.min(secs),
                None => secs,
            });
        }
    }

    best.unwrap_or(0.0)
}

#[cfg(target_os = "macos")]
pub fn is_left_mouse_down() -> bool {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        // CGEventSourceStateID: 0 = kCGEventSourceStateCombinedSessionState
        // CGMouseButton: 0 = kCGMouseButtonLeft
        fn CGEventSourceButtonState(state_id: i32, button: u32) -> u8;
    }

    unsafe { CGEventSourceButtonState(0, 0) != 0 }
}

#[cfg(target_os = "macos")]
pub fn is_workstation_locked() -> bool {
    use std::ffi::{c_char, c_void};

    const UTF8_ENCODING: u32 = 0x0800_0100;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGSessionCopyCurrentDictionary() -> *const c_void;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFDictionaryGetValue(the_dict: *const c_void, key: *const c_void) -> *const c_void;
        fn CFStringCreateWithCString(
            alloc: *const c_void,
            c_str: *const c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFGetTypeID(cf: *const c_void) -> usize;
        fn CFBooleanGetTypeID() -> usize;
        fn CFBooleanGetValue(boolean: *const c_void) -> bool;
        fn CFRelease(cf: *const c_void);
    }

    unsafe {
        let dict = CGSessionCopyCurrentDictionary();
        if dict.is_null() {
            return false;
        }
        let key = CFStringCreateWithCString(
            std::ptr::null(),
            c"CGSSessionScreenIsLocked".as_ptr(),
            UTF8_ENCODING,
        );
        let mut locked = false;
        if !key.is_null() {
            let val = CFDictionaryGetValue(dict, key);
            if !val.is_null() && CFGetTypeID(val) == CFBooleanGetTypeID() {
                locked = CFBooleanGetValue(val);
            }
            CFRelease(key);
        }
        CFRelease(dict);
        locked
    }
}

#[cfg(target_os = "windows")]
pub fn seconds_since_last_input() -> f64 {
    use std::mem::size_of;
    use windows_sys::Win32::System::SystemInformation::GetTickCount64;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

    unsafe {
        let mut info = LASTINPUTINFO {
            cbSize: size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        if GetLastInputInfo(&mut info) == 0 {
            return 0.0;
        }
        let now_ms = GetTickCount64() as u32;
        let elapsed_ms = now_ms.wrapping_sub(info.dwTime);
        (elapsed_ms as f64) / 1000.0
    }
}

#[cfg(target_os = "windows")]
pub fn is_workstation_locked() -> bool {
    use std::ffi::c_void;
    use windows_sys::Win32::System::StationsAndDesktops::{
        CloseDesktop, GetUserObjectInformationW, OpenInputDesktop, DESKTOP_READOBJECTS, UOI_NAME,
    };
    use windows_sys::Win32::UI::Shell::{SHQueryUserNotificationState, QUNS_NOT_PRESENT};

    unsafe {
        let hdesk = OpenInputDesktop(0, 0, DESKTOP_READOBJECTS);
        if hdesk.is_null() {
            // Secure desktop (Win+L lock screen, UAC prompt, or Ctrl+Alt+Del)
            return true;
        }
        let mut buf = [0u16; 64];
        let mut needed: u32 = 0;
        let ok = GetUserObjectInformationW(
            hdesk,
            UOI_NAME,
            buf.as_mut_ptr().cast::<c_void>(),
            (buf.len() * std::mem::size_of::<u16>()) as u32,
            &mut needed,
        );
        CloseDesktop(hdesk);
        if ok != 0 {
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let name = String::from_utf16_lossy(&buf[..len]);
            if !name.eq_ignore_ascii_case("Default") {
                return true;
            }
        }

        let mut state = 0i32;
        if SHQueryUserNotificationState(&mut state) >= 0 && state == QUNS_NOT_PRESENT {
            return true;
        }
    }
    false
}

#[cfg(target_os = "windows")]
pub fn is_left_mouse_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};

    unsafe { (GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000) != 0 }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn is_workstation_locked() -> bool {
    false
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn seconds_since_last_input() -> f64 {
    0.0
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn is_left_mouse_down() -> bool {
    false
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn iokit_hid_idle_reads_valid_duration() {
        let reading = iokit_hid_idle_secs();
        assert!(reading.is_some());
        let val = reading.unwrap();
        assert!(val.is_finite() && val >= 0.0);
    }

    #[test]
    fn macos_lock_screen_check_runs_safely() {
        let _ = is_workstation_locked();
    }
}
