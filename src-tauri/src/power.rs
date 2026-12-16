#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::c_void;

    const UTF8_ENCODING: u32 = 0x0800_0100;
    // NSActivityUserInitiatedAllowingIdleSystemSleep: prevents App Nap and timer coalescing
    // while still allowing normal macOS system sleep when idle.
    const NS_ACTIVITY_USER_INITIATED_ALLOWING_IDLE_SYSTEM_SLEEP: u64 = 0x00EF_FFFF;

    #[link(name = "Foundation", kind = "framework")]
    extern "C" {
        fn NSClassFromString(a_class_name: *const c_void) -> *mut c_void;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(
            alloc: *const c_void,
            c_str: *const std::ffi::c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFRetain(cf: *const c_void) -> *const c_void;
        fn CFRelease(cf: *const c_void);
    }

    #[link(name = "objc", kind = "dylib")]
    extern "C" {
        fn sel_registerName(name: *const std::ffi::c_char) -> *const c_void;
        fn objc_msgSend();
    }

    pub struct AppActivityGuard {
        process_info: *mut c_void,
        token: *mut c_void,
    }

    unsafe impl Send for AppActivityGuard {}
    unsafe impl Sync for AppActivityGuard {}

    impl AppActivityGuard {
        pub fn begin() -> Self {
            unsafe {
                let cls_name = CFStringCreateWithCString(
                    std::ptr::null(),
                    c"NSProcessInfo".as_ptr(),
                    UTF8_ENCODING,
                );
                if cls_name.is_null() {
                    return Self {
                        process_info: std::ptr::null_mut(),
                        token: std::ptr::null_mut(),
                    };
                }
                let cls = NSClassFromString(cls_name);
                CFRelease(cls_name);
                if cls.is_null() {
                    return Self {
                        process_info: std::ptr::null_mut(),
                        token: std::ptr::null_mut(),
                    };
                }

                let sel_pi = sel_registerName(c"processInfo".as_ptr());
                let msg0: unsafe extern "C" fn(*mut c_void, *const c_void) -> *mut c_void =
                    std::mem::transmute(objc_msgSend as *const c_void);
                let process_info = msg0(cls, sel_pi);
                if process_info.is_null() {
                    return Self {
                        process_info: std::ptr::null_mut(),
                        token: std::ptr::null_mut(),
                    };
                }

                let reason = CFStringCreateWithCString(
                    std::ptr::null(),
                    c"SitReminder continuous posture timer".as_ptr(),
                    UTF8_ENCODING,
                );
                if reason.is_null() {
                    return Self {
                        process_info: std::ptr::null_mut(),
                        token: std::ptr::null_mut(),
                    };
                }

                let sel_begin = sel_registerName(c"beginActivityWithOptions:reason:".as_ptr());
                let msg_begin: unsafe extern "C" fn(
                    *mut c_void,
                    *const c_void,
                    u64,
                    *const c_void,
                ) -> *mut c_void = std::mem::transmute(objc_msgSend as *const c_void);
                let token = msg_begin(
                    process_info,
                    sel_begin,
                    NS_ACTIVITY_USER_INITIATED_ALLOWING_IDLE_SYSTEM_SLEEP,
                    reason,
                );
                CFRelease(reason);

                if !token.is_null() {
                    CFRetain(token);
                    CFRetain(process_info);
                    Self {
                        process_info,
                        token,
                    }
                } else {
                    Self {
                        process_info: std::ptr::null_mut(),
                        token: std::ptr::null_mut(),
                    }
                }
            }
        }

        #[cfg(test)]
        pub fn has_token(&self) -> bool {
            !self.token.is_null() && !self.process_info.is_null()
        }
    }

    impl Drop for AppActivityGuard {
        fn drop(&mut self) {
            unsafe {
                if !self.token.is_null() && !self.process_info.is_null() {
                    let sel_end = sel_registerName(c"endActivity:".as_ptr());
                    let msg_end: unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void) =
                        std::mem::transmute(objc_msgSend as *const c_void);
                    msg_end(self.process_info, sel_end, self.token);
                    CFRelease(self.token);
                    CFRelease(self.process_info);
                }
                self.token = std::ptr::null_mut();
                self.process_info = std::ptr::null_mut();
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod mac {
    pub struct AppActivityGuard;

    impl AppActivityGuard {
        pub fn begin() -> Self {
            Self
        }
    }
}

pub use mac::AppActivityGuard;

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn app_activity_guard_acquires_and_releases_cleanly() {
        let guard = AppActivityGuard::begin();
        assert!(guard.has_token());
        drop(guard);
    }
}
