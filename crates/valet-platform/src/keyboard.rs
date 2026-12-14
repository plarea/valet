//! Synthetic keystrokes (requires the Accessibility permission, see
//! [`crate::accessibility`]).

use std::ffi::c_void;
use std::ptr;

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    fn CGEventCreateKeyboardEvent(source: *const c_void, key: u16, down: bool) -> *mut c_void;
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, event: *mut c_void);
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: *const c_void);
}

/// `kVK_ANSI_V`.
const KEY_V: u16 = 9;
/// `kCGEventFlagMaskCommand`.
const COMMAND: u64 = 0x0010_0000;
/// `kCGHIDEventTap`.
const HID_TAP: u32 = 0;

/// Sends ⌘V to the frontmost app. Does nothing without the Accessibility
/// permission (macOS drops the events).
pub fn paste() {
    for down in [true, false] {
        // SAFETY: a null source is allowed; the event is checked for null,
        // posted, then released once.
        unsafe {
            let event = CGEventCreateKeyboardEvent(ptr::null(), KEY_V, down);
            if event.is_null() {
                return;
            }
            CGEventSetFlags(event, COMMAND);
            CGEventPost(HID_TAP, event);
            CFRelease(event);
        }
    }
}
