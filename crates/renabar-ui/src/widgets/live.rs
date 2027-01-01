//! Live RenaBar island painted with the reference widget kit.

use super::canvas::Canvas;
use super::components::{icon_tile, pill_button, progress_bar, solid_button};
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
    c.rrect(1.0, 0.0, w - 2.0, h - 1.0, 38.0, BLACK);
    c.rrect_stroke(1.0, -38.0, w - 2.0, h + 37.0, 38.0, BORDER, 1.0);
    expanded_header(c, f);
    expanded_mid(c, f);
    for button in &f.buttons {
        paint_button(c, button, f.playing);
    }
}

fn expanded_header(c: &mut Canvas, f: &ViewFrame) {
    let accent = if f.has_note() { GREEN } else { BLUE };
    icon_tile(c, 24.0, 22.0, 58.0, accent);
    if f.has_note() {
        c.circle(53.0, 51.0, 8.0, GREEN);
        note_panel(c, f);
        return;
    }
    icons::play(c, 55.0, 51.0, 24.0, INK);
    c.text_fit(&f.track_line, 96.0, 26.0, 15.0, INK, 240.0);
}

fn expanded_mid(c: &mut Canvas, f: &ViewFrame) {
    if f.has_note() {
        c.text_fit(&f.track_line, 24.0, 98.0, 12.0, SUB, 240.0);
        c.text_fit(&f.status, 274.0, 98.0, 11.0, SUB, 102.0);
        return;
    }
    let frac = if f.playing { 0.65 } else { 0.0 };
    progress_bar(c, 24.0, 104.0, 230.0, 6.0, frac, BLUE);
    c.text_fit(&f.status, 266.0, 99.0, 11.0, SUB, 110.0);
}

fn note_panel(c: &mut Canvas, f: &ViewFrame) {
    c.text_fit(&f.note_source, 96.0, 20.0, 11.0, BLUE_2, 210.0);
    c.text_fit(&f.note_title, 96.0, 36.0, 14.5, INK, 210.0);
    c.text_fit(&f.note_body, 96.0, 56.0, 12.0, SUB, 210.0);
}

fn paint_button(c: &mut Canvas, b: &ButtonSpec, playing: bool) {
    let r = &b.rect;
    match b.id {
        ActionId::Toggle => {}
        ActionId::Collapse => circle_chrome(c, b, PANEL_2, |c, x, y, s| icons::close(c, x, y, s, INK)),
        ActionId::DismissNote => circle_chrome(c, b, PANEL, |c, x, y, s| icons::close(c, x, y, s, SUB)),
        ActionId::DemoNote => pill_button(c, r.x, r.y, r.w, r.h, &b.label, BLUE, BLUE_2),
        ActionId::SystemNote => solid_button(c, r.x, r.y, r.w, r.h, &b.label, PANEL_2),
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
