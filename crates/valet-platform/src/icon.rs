//! App and file icons as PNG, for the launcher's rows (`Icon::App`).

use objc2::AnyThread as _;
use objc2::rc::autoreleasepool;
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace,
    NSGraphicsContext, NSWorkspace,
};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

/// The icon of `app` (a path, or a bundle identifier such as
/// `com.apple.Safari`), `size` pixels square, as PNG bytes. `None` when the
/// app cannot be found or drawn.
#[must_use]
pub fn png(app: &str, size: u16) -> Option<Vec<u8>> {
    autoreleasepool(|_| render(app, size))
}

fn render(app: &str, size: u16) -> Option<Vec<u8>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let path = if app.starts_with('/') {
        app.to_owned()
    } else {
        let url = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(app))?;
        url.path()?.to_string()
    };
    if !std::path::Path::new(&path).exists() {
        return None;
    }
    let image = workspace.iconForFile(&NSString::from_str(&path));
    let pixels = isize::try_from(size).ok()?;
    // SAFETY: null planes make AppKit allocate the bitmap; the remaining
    // arguments describe 8-bit RGBA with computed row sizes.
    let bitmap = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            pixels,
            pixels,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    }?;
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(&bitmap)?;
    let points = f64::from(size);
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    image.drawInRect_fromRect_operation_fraction(
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(points, points)),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(0.0, 0.0)),
        NSCompositingOperation::Copy,
        1.0,
    );
    context.flushGraphics();
    NSGraphicsContext::restoreGraphicsState_class();
    // SAFETY: an empty properties dictionary is valid for PNG.
    let data = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Some(data.to_vec())
}

#[cfg(test)]
mod tests {
    use super::png;

    const MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";

    #[test]
    fn renders_app_icons() {
        let by_path = png("/System/Applications/Calculator.app", 64).expect("Calculator");
        assert!(by_path.starts_with(MAGIC));
        let by_id = png("com.apple.finder", 64).expect("Finder");
        assert!(by_id.starts_with(MAGIC));
        assert_eq!(png("/nope/Missing.app", 64), None);
        assert_eq!(png("com.example.missing", 64), None);
        // Development aid: VALET_ICON_OUT=<dir> writes the PNG files to look at.
        if let Some(dir) = std::env::var_os("VALET_ICON_OUT") {
            let dir = std::path::Path::new(&dir);
            std::fs::write(dir.join("calculator.png"), by_path).unwrap();
            std::fs::write(dir.join("finder.png"), by_id).unwrap();
        }
    }
}
