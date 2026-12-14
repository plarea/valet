//! Reading the general pasteboard (the system clipboard) for clipboard
//! history. macOS sends no change notifications, so callers poll
//! [`change_count`].

use objc2::rc::autoreleasepool;
use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};

/// What is on the pasteboard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contents {
    /// The plain text, if any.
    pub text: Option<String>,
    /// Every type the current contents offer (UTIs), e.g.
    /// `org.nspasteboard.ConcealedType` from password managers.
    pub types: Vec<String>,
}

/// A counter that changes whenever the pasteboard's contents change.
#[must_use]
pub fn change_count() -> isize {
    // Callers poll from a background thread, which has no pool of its own.
    autoreleasepool(|_| NSPasteboard::generalPasteboard().changeCount())
}

/// The pasteboard's current contents.
#[must_use]
pub fn read() -> Contents {
    autoreleasepool(|_| read_in_pool())
}

fn read_in_pool() -> Contents {
    let pasteboard = NSPasteboard::generalPasteboard();
    let types = pasteboard.types().map_or_else(Vec::new, |types| {
        types.iter().map(|kind| kind.to_string()).collect()
    });
    // SAFETY: an immutable AppKit constant, initialised before main.
    let string_type = unsafe { NSPasteboardTypeString };
    let text = pasteboard
        .stringForType(string_type)
        .map(|text| text.to_string());
    Contents { text, types }
}
