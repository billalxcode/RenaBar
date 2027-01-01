//! Live RenaBar island painted with the reference widget kit.

use super::canvas::Canvas;
use super::icons;
use super::theme::*;
use crate::port::{ActionId, ButtonSpec, ViewFrame};
use crate::text::TextRenderer;
use renabar_core::{MediaAction, Mode};
use tiny_skia::Pixmap;

const RENDER_SCALE: f32 = 2.0;
const BORDER: Rgb = TRACK;

pub fn render_live(frame: &ViewFrame, text: &mut TextRenderer) -> Pixmap {
    let w = (frame.size.width as f32 * RENDER_SCALE) as u32;
    let h = (frame.size.height as f32 * RENDER_SCALE) as u32;
    let mut c = Canvas::new(text, w, h, RENDER_SCALE);
    match frame.mode {
        Mode::Compact => compact(&mut c, frame),
        Mode::Expanded => expanded(&mut c, frame),
    }
    c.take()
}

fn compact(c: &mut Canvas, f: &ViewFrame) {
    let (w, h) = (f.size.width as f32, f.size.height as f32);
    c.fill_rect(1.0, 0.0, w - 2.0, h / 2.0, BLACK);
    c.rrect(1.0, 0.0, w - 2.0, h - 1.0, 14.0, BLACK);
    c.rrect_stroke(1.0, -14.0, w - 2.0, h + 13.0, 14.0, BORDER, 1.0);
    compact_indicator(c, f);
    c.text_fit(&f.title, 36.0, 11.0, 12.0, INK, 150.0);
    chevron(c);
}

fn compact_indicator(c: &mut Canvas, f: &ViewFrame) {
    if f.playing {
        equalizer(c, 22.0, 18.0);
        return;
    }
    if f.has_note() {
        c.circle(22.0, 18.0, 4.0, GREEN);
    }
}

fn equalizer(c: &mut Canvas, cx: f32, cy: f32) {
    let bars = [6.0, 11.0, 8.0];
    for (i, h) in bars.iter().enumerate() {
        let x = cx - 8.0 + i as f32 * 7.0;
        c.rrect(x, cy - h / 2.0, 4.0, *h, 2.0, GREEN);
    }
}

fn chevron(c: &mut Canvas) {
    c.line(190.0, 15.0, 195.0, 20.0, 2.0, SUB);
    c.line(195.0, 20.0, 200.0, 15.0, 2.0, SUB);
}

fn expanded(c: &mut Canvas, f: &ViewFrame) {
    let (w, h) = (f.size.width as f32, f.size.height as f32);
    c.fill_rect(1.0, 0.0, w - 2.0, 26.0, BLACK);
    c.rrect(1.0, 0.0, w - 2.0, h - 1.0, 26.0, BLACK);
    c.rrect_stroke(1.0, -26.0, w - 2.0, h + 25.0, 26.0, BORDER, 1.0);
    c.text_b("RenaBar", 20.0, 18.0, 16.0, INK);
    note_panel(c, f);
    c.text_fit(&f.track_line, 20.0, 102.0, 11.5, SUB, 320.0);
    for button in &f.buttons {
        paint_button(c, button, f.playing);
    }
    c.text_fit(&f.status, 20.0, 183.0, 10.5, SUB, 180.0);
}

fn note_panel(c: &mut Canvas, f: &ViewFrame) {
    if !f.has_note() {
        return;
    }
    c.rrect(16.0, 44.0, 328.0, 52.0, 14.0, PANEL);
    c.circle(32.0, 55.0, 3.0, GREEN);
    c.text_fit(&f.note_source, 40.0, 50.0, 9.5, BLUE_2, 280.0);
    c.text_fit(&f.note_title, 32.0, 62.0, 13.0, INK, 296.0);
    c.text_fit(&f.note_body, 32.0, 79.0, 11.0, SUB, 296.0);
}

fn paint_button(c: &mut Canvas, b: &ButtonSpec, playing: bool) {
    match b.id {
        ActionId::Toggle => {}
        ActionId::Collapse => circle_chrome(c, b, PANEL_2, |c, x, y, s| icons::close(c, x, y, s, INK)),
        ActionId::DismissNote => circle_chrome(c, b, PANEL, |c, x, y, s| icons::close(c, x, y, s, SUB)),
        ActionId::DemoNote => text_pill(c, b, BLUE),
        ActionId::SystemNote => text_pill(c, b, PANEL_2),
        ActionId::Media(action) => media_button(c, b, action, playing),
    }
}

fn circle_chrome<F>(c: &mut Canvas, b: &ButtonSpec, fill: Rgb, icon: F)
where
    F: Fn(&mut Canvas, f32, f32, f32),
{
    let d = b.rect.w.min(b.rect.h);
    let cx = b.rect.x + b.rect.w / 2.0;
    let cy = b.rect.y + b.rect.h / 2.0;
    c.circle(cx, cy, d / 2.0, fill);
    icon(c, cx, cy, d * 0.55);
}

fn text_pill(c: &mut Canvas, b: &ButtonSpec, fill: Rgb) {
    let r = &b.rect;
    c.rrect(r.x, r.y, r.w, r.h, r.h / 2.0, fill);
    c.text_c(&b.label, r.x + r.w / 2.0, r.y + r.h / 2.0 - 6.5, 13.0, INK);
}

fn media_button(c: &mut Canvas, b: &ButtonSpec, action: MediaAction, playing: bool) {
    let cx = b.rect.x + b.rect.w / 2.0;
    let cy = b.rect.y + b.rect.h / 2.0;
    let primary = matches!(action, MediaAction::Toggle);
    let d = if primary { 52.0 } else { 44.0 };
    let fill = if primary { BLUE } else { PANEL };
    c.circle(cx, cy, d / 2.0, fill);
    media_icon(c, cx, cy, action, playing, d);
}

fn media_icon(c: &mut Canvas, cx: f32, cy: f32, action: MediaAction, playing: bool, d: f32) {
    let s = d * 0.5;
    match action {
        MediaAction::Previous => icons::prev(c, cx, cy, s, INK),
        MediaAction::Next => icons::next(c, cx, cy, s, INK),
        MediaAction::Toggle if playing => icons::pause(c, cx, cy, s, INK),
        MediaAction::Toggle => icons::play(c, cx + 1.0, cy, s, INK),
    }
}
