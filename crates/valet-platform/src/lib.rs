//! Platform integration for Valet: traits for hotkeys, the launcher panel,
//! clipboard, applications and focus, with one implementation per OS.

#![allow(
    unsafe_code,
    reason = "native OS bindings require unsafe; this is the only crate that may use it"
)]

#[cfg(target_os = "macos")]
pub mod panel;

#[cfg(target_os = "macos")]
pub mod pasteboard;

#[cfg(target_os = "macos")]
pub mod accessibility;

#[cfg(target_os = "macos")]
pub mod icon;

#[cfg(target_os = "macos")]
pub mod keyboard;

#[cfg(target_os = "macos")]
pub mod login_item;
