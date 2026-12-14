//! Launch at login: registers the running app bundle as a login item with
//! `SMAppService` (macOS 13+). Only meaningful when running from an `.app`.

use objc2_service_management::{SMAppService, SMAppServiceStatus};

/// Whether the app is registered to start at login.
#[must_use]
pub fn enabled() -> bool {
    // SAFETY: `mainAppService` and `status` have no preconditions; they read
    // the login item state of the running app's bundle.
    let status = unsafe { SMAppService::mainAppService().status() };
    status == SMAppServiceStatus::Enabled
}

/// Registers (`true`) or unregisters (`false`) the app as a login item. Does
/// nothing when it is already in that state.
///
/// # Errors
///
/// macOS's description when registration fails, e.g. when the user turned
/// Valet off in System Settings › General › Login Items.
pub fn set(enable: bool) -> Result<(), String> {
    if enabled() == enable {
        return Ok(());
    }
    // SAFETY: as in `enabled`; register and unregister only change the
    // login item state of this app's bundle and report errors.
    let result = unsafe {
        let service = SMAppService::mainAppService();
        if enable {
            service.registerAndReturnError()
        } else {
            service.unregisterAndReturnError()
        }
    };
    result.map_err(|err| err.localizedDescription().to_string())
}
