use renabar_core::{Msg, State};
use renabar_ui::render_preview;

fn alpha_at(pixmap: &tiny_skia::Pixmap, x: u32, y: u32) -> u8 {
    let idx = ((y * pixmap.width() + x) * 4 + 3) as usize;
    pixmap.data()[idx]
}

#[test]
fn compact_preview_has_transparent_corners_and_solid_body() {
    let pixmap = render_preview(&State::default());
    assert_eq!((pixmap.width(), pixmap.height()), (512, 72));
    assert_eq!(alpha_at(&pixmap, 0, pixmap.height() - 1), 0);
    assert!(alpha_at(&pixmap, 256, 36) > 200);
}

#[test]
fn expanded_preview_grows_and_renders_content() {
    let mut state = State::default();
    let _ = state.update(Msg::Toggle);
    let pixmap = render_preview(&state);
    assert_eq!((pixmap.width(), pixmap.height()), (840, 296));
    assert_eq!(alpha_at(&pixmap, 0, pixmap.height() - 1), 0);
    assert!(alpha_at(&pixmap, 420, 148) > 0);
}
