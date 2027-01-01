use renabar_ui::widgets::render_all;

#[test]
fn gallery_renders_twelve_nonempty_cards() {
    let cards = render_all(1.0);
    assert_eq!(cards.len(), 12);
    for (name, pixmap) in &cards {
        assert!(pixmap.width() > 0 && pixmap.height() > 0, "{name}");
        assert!(has_opaque_pixel(pixmap), "{name} is blank");
    }
}

fn has_opaque_pixel(pm: &tiny_skia::Pixmap) -> bool {
    pm.pixels().iter().any(|p| p.alpha() > 200)
}
