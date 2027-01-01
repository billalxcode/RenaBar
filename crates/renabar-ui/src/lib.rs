mod layout;
#[cfg(target_os = "macos")]
mod macos;
mod native;
mod paint;
mod port;
mod text;
pub mod widgets;

pub use layout::{hit_test, view_frame};
pub use native::NativeWindow;
pub use paint::WgpuPainter;
pub use port::{ActionId, ButtonSpec, Painter, Rect, UiError, ViewFrame, WindowPort};

use renabar_core::State;

/// Renders the live island with the CPU rasterizer; used for previews and tests.
pub fn render_preview(state: &State) -> tiny_skia::Pixmap {
    let frame = view_frame(state);
    let mut text = text::TextRenderer::new();
    widgets::render_live(&frame, &mut text)
}
