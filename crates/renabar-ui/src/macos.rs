use objc2_app_kit::{NSStatusWindowLevel, NSWindow, NSWindowCollectionBehavior};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use renabar_core::PanelSize;
use tao::platform::macos::WindowExtMacOS;
use tao::window::Window;

pub fn configure_window(window: &Window) {
    let Some(ns_win) = ns_window(window) else { return };
    ns_win.setLevel(NSStatusWindowLevel + 1);
    ns_win.setCollectionBehavior(collection_flags());
    ns_win.setHasShadow(false);
}

pub fn position_top_flush(window: &Window, size: PanelSize) {
    let Some(ns_win) = ns_window(window) else { return };
    let Some(screen) = ns_win.screen() else { return };
    let sf = screen.frame();
    let x = sf.origin.x + (sf.size.width - size.width as f64) / 2.0;
    let y = sf.origin.y + sf.size.height - size.height as f64;
    let rect = NSRect::new(NSPoint::new(x, y), NSSize::new(size.width as f64, size.height as f64));
    ns_win.setFrame_display(rect, true);
}

fn ns_window(window: &Window) -> Option<&NSWindow> {
    let ptr = window.ns_window() as *const NSWindow;
    unsafe { ptr.as_ref() }
}

fn collection_flags() -> NSWindowCollectionBehavior {
    NSWindowCollectionBehavior::CanJoinAllSpaces
        | NSWindowCollectionBehavior::FullScreenAuxiliary
        | NSWindowCollectionBehavior::Stationary
}
