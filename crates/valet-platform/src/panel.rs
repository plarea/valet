//! The launcher panel's window behavior on macOS.

use std::fmt;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSStatusWindowLevel, NSView, NSWindowCollectionBehavior};
use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle};

/// Why a window could not be made a panel.
#[derive(Debug)]
pub enum PanelError {
    /// Not called on the main thread.
    NotMainThread,
    /// The window handle is unavailable.
    Handle(HandleError),
    /// The window is not an `AppKit` window.
    NotAppKit,
    /// The view is not in a window.
    NoWindow,
}

impl fmt::Display for PanelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotMainThread => f.write_str("the panel must be configured on the main thread"),
            Self::Handle(err) => write!(f, "no window handle: {err}"),
            Self::NotAppKit => f.write_str("not an AppKit window"),
            Self::NoWindow => f.write_str("the view is not in a window"),
        }
    }
}

impl std::error::Error for PanelError {}

/// Makes `window` a launcher panel: it joins every Space, shows over
/// full-screen apps, stays out of the window cycle, and floats above normal
/// windows.
///
/// # Errors
///
/// When not on the main thread or `window` is not an `AppKit` window.
pub fn configure(window: &impl HasWindowHandle) -> Result<(), PanelError> {
    let _main = MainThreadMarker::new().ok_or(PanelError::NotMainThread)?;
    let handle = window.window_handle().map_err(PanelError::Handle)?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return Err(PanelError::NotAppKit);
    };
    // SAFETY: an AppKit window handle's `ns_view` is a live NSView while the
    // handle is borrowed, and we are on the main thread (checked above).
    let view: &NSView = unsafe { appkit.ns_view.cast::<NSView>().as_ref() };
    let ns_window = view.window().ok_or(PanelError::NoWindow)?;
    ns_window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    ns_window.setLevel(NSStatusWindowLevel);
    Ok(())
}
