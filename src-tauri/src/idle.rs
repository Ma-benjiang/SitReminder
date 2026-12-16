#[cfg(target_os = "macos")]
pub fn seconds_since_last_input() -> f64 {
    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        // CGEventSourceStateID: 0 = kCGEventSourceStateCombinedSessionState
        // CGEventType: u32::MAX = kCGAnyInputEventType
        fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> f64;
    }

    let secs = unsafe { CGEventSourceSecondsSinceLastEventType(0, u32::MAX) };
    if secs.is_finite() && secs >= 0.0 {
        secs
    } else {
        0.0
    }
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
pub fn is_left_mouse_down() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};

    unsafe { (GetAsyncKeyState(VK_LBUTTON as i32) as u16 & 0x8000) != 0 }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn seconds_since_last_input() -> f64 {
    0.0
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn is_left_mouse_down() -> bool {
    false
}
