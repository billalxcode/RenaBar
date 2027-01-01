//! Live RenaBar island painted with the reference widget kit.

use super::canvas::Canvas;
use super::components::{dots, icon_tile, progress_bar};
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
    if frame.mode == Mode::Expanded && frame.swipe_progress < 0.99 && frame.prev_page != frame.page {
        return render_swipe(frame, text, w, h);
    }
    let mut c = Canvas::new(text, w, h, RENDER_SCALE);
    paint_frame(&mut c, frame);
    c.take()
}

fn render_swipe(f: &ViewFrame, text: &mut TextRenderer, w: u32, h: u32) -> Pixmap {
    let prev_pm = page_pixmap(f, f.prev_page, text, w, h);
    let next_pm = page_pixmap(f, f.page, text, w, h);
    let mut c = Canvas::new(text, w, h, RENDER_SCALE);
    paint_expanded_shell(&mut c, f.size.width as f32, f.size.height as f32);
    let (e, dir) = (1.0 - (1.0 - f.swipe_progress).powi(3), swipe_dir(f));
    c.draw_pixmap(&prev_pm, -dir * e * EXP_W, 0.0, EXP_W, EXP_H);
    c.draw_pixmap(&next_pm, dir * (1.0 - e) * EXP_W, 0.0, EXP_W, EXP_H);
    paint_chrome(&mut c, f);
    c.take()
}

fn swipe_dir(f: &ViewFrame) -> f32 {
    if f.swipe_dir != 0.0 {
        f.swipe_dir
    } else if f.page > f.prev_page {
        1.0
    } else {
        -1.0
    }
}

fn page_pixmap(f: &ViewFrame, page: usize, text: &mut TextRenderer, w: u32, h: u32) -> Pixmap {
    let mut c = Canvas::new(text, w, h, RENDER_SCALE);
    paint_page(&mut c, f, page);
    c.take()
}

fn paint_frame(c: &mut Canvas, f: &ViewFrame) {
    if f.morph > 0.01 && f.morph < 0.99 {
        morph_shell(c, f.morph);
        return;
    }
    match f.mode {
        Mode::Compact => compact(c, f),
        Mode::Expanded => expanded(c, f),
    }
}

fn morph_shell(c: &mut Canvas, t: f32) {
    let e = 1.0 - (1.0 - t).powi(3);
    let w = COMPACT_W + (EXP_W - COMPACT_W) * e;
    let h = COMPACT_H + (EXP_H - COMPACT_H) * e;
    let r = COMPACT_R + (EXP_R - COMPACT_R) * e;
    let x = (EXP_W - w) / 2.0;
    c.fill_rect(x + 1.0, 0.0, w - 2.0, (h / 2.0).min(r), BLACK);
    c.rrect(x + 1.0, 0.0, w - 2.0, h - 1.0, r, BLACK);
    c.rrect_stroke(x + 1.0, -r, w - 2.0, h + r - 1.0, r, BORDER, 1.0);
}

fn compact(c: &mut Canvas, f: &ViewFrame) {
    let (w, h) = (f.size.width as f32, f.size.height as f32);
    c.fill_rect(1.0, 0.0, w - 2.0, h / 2.0, BLACK);
    c.rrect(1.0, 0.0, w - 2.0, h - 1.0, COMPACT_R, BLACK);
    c.rrect_stroke(1.0, -COMPACT_R, w - 2.0, h + COMPACT_R - 1.0, COMPACT_R, BORDER, 1.0);
    compact_indicator(c, f);
    let right_limit = COMPACT_W - COMPACT_PAD_X - COMPACT_CHEVRON_W - COMPACT_TEXT_GAP;
    let tx = if f.playing || f.has_note() { COMPACT_TEXT_IND_X } else { COMPACT_PAD_X };
    c.text_marquee(&f.title, tx, 11.0, 12.0, INK, right_limit - tx, f.marquee_phase);
    chevron(c);
}

fn compact_indicator(c: &mut Canvas, f: &ViewFrame) {
    let cy = COMPACT_H / 2.0;
    if f.playing {
        equalizer(c, COMPACT_IND_X, cy, f.eq_phase);
        return;
    }
    if f.has_note() {
        c.circle(COMPACT_IND_X, cy, 4.0, GREEN);
    }
}

fn equalizer(c: &mut Canvas, cx: f32, cy: f32, phase: f32) {
    for (i, off) in [0.0_f32, 2.1, 4.2].iter().enumerate() {
        let wave = (phase + off).sin() * 0.5 + 0.5;
        let h = 4.0 + 9.0 * wave;
        let x = cx - 8.0 + i as f32 * 7.0;
        c.rrect(x, cy - h / 2.0, 4.0, h, 2.0, GREEN);
    }
}

fn chevron(c: &mut Canvas) {
    let x0 = COMPACT_W - COMPACT_PAD_X - COMPACT_CHEVRON_W;
    let cy = COMPACT_H / 2.0;
    c.line(x0, cy - 3.0, x0 + 5.0, cy + 2.0, 2.0, SUB);
    c.line(x0 + 5.0, cy + 2.0, x0 + COMPACT_CHEVRON_W, cy - 3.0, 2.0, SUB);
}

fn expanded(c: &mut Canvas, f: &ViewFrame) {
    paint_expanded_shell(c, f.size.width as f32, f.size.height as f32);
    paint_page(c, f, f.page);
    paint_chrome(c, f);
}

fn paint_expanded_shell(c: &mut Canvas, w: f32, h: f32) {
    c.fill_rect(1.0, 0.0, w - 2.0, 26.0, BLACK);
    c.rrect(1.0, 0.0, w - 2.0, h - 1.0, EXP_R, BLACK);
    c.rrect_stroke(1.0, -EXP_R, w - 2.0, h + EXP_R - 1.0, EXP_R, BORDER, 1.0);
}

fn paint_page(c: &mut Canvas, f: &ViewFrame, page: usize) {
    match page {
        0 => paint_media_page(c, f),
        1 => paint_note_page(c, f),
        2 => super::pages::paint_rings_page(c, f),
        3 => super::pages::paint_bluetooth_page(c, f),
        4 => super::pages::paint_agenda_page(c, f),
        n => super::pages::paint_custom_page(c, f, n - 5),
    }
}

fn paint_chrome(c: &mut Canvas, f: &ViewFrame) {
    for button in &f.buttons {
        paint_button(c, button, f.playing);
    }
    dots(c, EXP_W / 2.0, EXP_H - 12.0, f.page_count, f.page);
}

fn paint_media_page(c: &mut Canvas, f: &ViewFrame) {
    paint_media_tile(c, f);
    paint_media_meta(c, f);
    paint_media_progress(c, f);
}

fn paint_media_tile(c: &mut Canvas, f: &ViewFrame) {
    if let Some(pm) = f.artwork.as_deref().and_then(super::artwork::decode_artwork) {
        c.draw_pixmap_rounded(&pm, EXP_PAD_X, EXP_PAD_Y, ART_SIZE, ART_SIZE, 16.0);
        return;
    }
    let (cx, cy) = (EXP_PAD_X + ART_SIZE / 2.0, EXP_PAD_Y + ART_SIZE / 2.0);
    icon_tile(c, EXP_PAD_X, EXP_PAD_Y, ART_SIZE, if f.playing { GREEN } else { BLUE });
    if f.playing {
        return equalizer(c, cx, cy, f.eq_phase);
    }
    icons::play(c, cx + 2.0, cy, 32.0, INK);
}

fn paint_media_meta(c: &mut Canvas, f: &ViewFrame) {
    let max_w = EXP_W - MEDIA_COL_X - EXP_PAD_X - CHROME_BTN - EXP_GAP;
    c.text_marquee(&f.track_title, MEDIA_COL_X, EXP_PAD_Y + 2.0, 15.0, INK, max_w, f.marquee_phase);
    let sub_col = if f.playing { BLUE_2 } else { SUB };
    c.text_fit(&f.track_artist, MEDIA_COL_X, EXP_PAD_Y + 22.0, 12.5, sub_col, max_w);
}

fn paint_media_progress(c: &mut Canvas, f: &ViewFrame) {
    let w = EXP_W - MEDIA_COL_X - EXP_PAD_X;
    let frac = match (f.elapsed_secs, f.duration_secs) {
        (Some(e), Some(d)) if d > 0 => (e as f32 / d as f32).clamp(0.0, 1.0),
        _ => 0.0,
    };
    progress_bar(c, MEDIA_COL_X, EXP_PAD_Y + 44.0, w, 5.0, frac, INK);
    c.text(&fmt_time(f.elapsed_secs), MEDIA_COL_X, EXP_PAD_Y + 53.0, 10.5, SUB);
    c.text_r(&fmt_time(f.duration_secs), EXP_W - EXP_PAD_X, EXP_PAD_Y + 53.0, 10.5, SUB);
}

fn fmt_time(secs: Option<u32>) -> String {
    match secs {
        Some(s) => format!("{}:{:02}", s / 60, s % 60),
        None => "--:--".into(),
    }
}

fn paint_note_page(c: &mut Canvas, f: &ViewFrame) {
    let (cx, cy) = (EXP_PAD_X + TILE_SIZE / 2.0, EXP_PAD_Y + TILE_SIZE / 2.0);
    let accent = if f.has_note() { GREEN } else { PANEL_2 };
    icon_tile(c, EXP_PAD_X, EXP_PAD_Y, TILE_SIZE, accent);
    if f.has_note() {
        c.circle(cx, cy, 8.0, GREEN);
        return note_panel(c, f);
    }
    c.text_fit("No notifications", HEADER_TEXT_X, EXP_PAD_Y + 6.0, 15.0, INK, 220.0);
    c.text_fit("Listening on macOS & /tmp/renabar.sock", HEADER_TEXT_X, EXP_PAD_Y + 28.0, 12.0, SUB, 240.0);
}

fn note_panel(c: &mut Canvas, f: &ViewFrame) {
    let top_w = EXP_W - HEADER_TEXT_X - EXP_PAD_X - CHROME_BTN * 2.0 - 20.0;
    let body_w = EXP_W - HEADER_TEXT_X - EXP_PAD_X;
    c.text_fit(&f.note_source, HEADER_TEXT_X, EXP_PAD_Y, 11.0, BLUE_2, top_w);
    c.text_fit(&f.note_title, HEADER_TEXT_X, EXP_PAD_Y + 16.0, 14.5, INK, top_w);
    let (l1, l2) = split_two_lines(&f.note_body, 38);
    c.text_fit(&l1, HEADER_TEXT_X, EXP_PAD_Y + 38.0, 12.0, SUB, body_w);
    if !l2.is_empty() {
        c.text_fit(&l2, HEADER_TEXT_X, EXP_PAD_Y + 54.0, 12.0, SUB, body_w);
    }
}

fn split_two_lines(text: &str, max_chars: usize) -> (String, String) {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return (text.into(), String::new());
    }
    let split = chars[..max_chars].iter().rposition(|&c| c == ' ').unwrap_or(max_chars);
    let first: String = chars[..split].iter().collect();
    let rest: String = chars[split..].iter().collect();
    (first.trim().into(), rest.trim().into())
}

fn paint_button(c: &mut Canvas, b: &ButtonSpec, playing: bool) {
    match b.id {
        ActionId::Toggle | ActionId::SelectPage(_) => {}
        ActionId::Collapse => circle_chrome(c, b, PANEL_2, |c, x, y, s| icons::close(c, x, y, s, INK)),
        ActionId::DismissNote => circle_chrome(c, b, PANEL, |c, x, y, s| icons::close(c, x, y, s, SUB)),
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
    let d = if primary { MEDIA_LG } else { MEDIA_SM };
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
