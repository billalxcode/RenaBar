//! Live RenaBar island painted with the reference widget kit.

use super::artwork::cached_artwork;
use super::canvas::Canvas;
use super::components::{dots, icon_tile, progress_bar};
use super::icons;
use super::math::{center_x, ease_out_cubic, eq_bar_height, lerp, ratio, right_edge};
use super::theme::*;
use crate::port::{ActionId, ButtonSpec, ViewFrame};
use crate::text::TextRenderer;
use renabar_core::{Appearance, MediaAction, Mode};
use std::cell::RefCell;
use tiny_skia::Pixmap;

const RENDER_SCALE: f32 = 2.0;

struct SwipeCache {
    key: (usize, usize, bool, u8, u32),
    prev: Pixmap,
    next: Pixmap,
}

thread_local! {
    static SWIPE_CACHE: RefCell<Option<SwipeCache>> = const { RefCell::new(None) };
}

pub fn render_live(frame: &ViewFrame, text: &mut TextRenderer) -> Pixmap {
    let w = (frame.size.width as f32 * RENDER_SCALE) as u32;
    let h = (frame.size.height as f32 * RENDER_SCALE) as u32;
    if is_morph_frame(frame) {
        return render_morph(frame, text, w, h);
    }
    if frame.mode == Mode::Expanded && frame.swipe_progress < 0.99 && frame.prev_page != frame.page {
        return render_swipe(frame, text, w, h);
    }
    let mut c = Canvas::new(text, w, h, RENDER_SCALE);
    paint_frame(&mut c, frame);
    c.take()
}

fn is_morph_frame(f: &ViewFrame) -> bool {
    (f.morph > 0.01 && f.morph < 0.99) || (f.morph <= 0.01 && f.size.width > COMPACT_W as u32)
}

fn render_morph(f: &ViewFrame, text: &mut TextRenderer, w: u32, h: u32) -> Pixmap {
    let e = ease_out_cubic(f.morph);
    let (cw, ch, cr) = (lerp(COMPACT_W, EXP_W, e), lerp(COMPACT_H, EXP_H, e), lerp(COMPACT_R, EXP_R, e));
    let (cx, ear) = (center_x(EXP_W, cw), lerp(COMPACT_EAR, EXP_EAR, e));
    let content = morph_content(f, text, w, h);
    let mut c = Canvas::new(text, w, h, RENDER_SCALE);
    paint_shell_backdrop(&mut c, f, (cx, cw, ch), (ear, cr));
    let dx = if f.morph < 0.35 { center_x(EXP_W, COMPACT_W) } else { 0.0 };
    c.draw_pixmap_morph(&content, dx, (cx, cw, ch, ear, cr), morph_alpha(f.morph));
    c.take()
}

fn morph_content(f: &ViewFrame, text: &mut TextRenderer, w: u32, h: u32) -> Pixmap {
    if f.morph < 0.35 {
        let (cw, ch) = ((COMPACT_W * RENDER_SCALE) as u32, (COMPACT_H * RENDER_SCALE) as u32);
        let mut c = Canvas::new(text, cw, ch, RENDER_SCALE);
        compact_body(&mut c, f, ThemePalette::for_appearance(f.appearance));
        return c.take();
    }
    let mut c = Canvas::new(text, w, h, RENDER_SCALE);
    paint_expanded_content(&mut c, f);
    c.take()
}

fn morph_alpha(t: f32) -> f32 {
    if t < 0.35 { (1.0 - t / 0.35).clamp(0.0, 1.0) } else { ((t - 0.35) / 0.65).clamp(0.0, 1.0) }
}

fn render_swipe(f: &ViewFrame, text: &mut TextRenderer, w: u32, h: u32) -> Pixmap {
    let key = (f.prev_page, f.page, f.playing, f.appearance as u8, f.elapsed_secs.unwrap_or(0));
    let (prev_pm, next_pm) = cached_swipe_pages(f, text, w, h, key);
    let mut c = Canvas::new(text, w, h, RENDER_SCALE);
    paint_shell_backdrop(&mut c, f, (0.0, f.size.width as f32, f.size.height as f32), (EXP_EAR, EXP_R));
    let (e, dir) = (ease_out_cubic(f.swipe_progress), swipe_dir(f));
    c.draw_pixmap_notched(&prev_pm, -dir * e * EXP_W, 0.0, EXP_W, EXP_H, EXP_EAR, EXP_R);
    c.draw_pixmap_notched(&next_pm, dir * (1.0 - e) * EXP_W, 0.0, EXP_W, EXP_H, EXP_EAR, EXP_R);
    paint_chrome(&mut c, f);
    c.take()
}

fn cached_swipe_pages(
    f: &ViewFrame,
    text: &mut TextRenderer,
    w: u32,
    h: u32,
    key: (usize, usize, bool, u8, u32),
) -> (Pixmap, Pixmap) {
    SWIPE_CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some(hit) = slot.as_ref().filter(|c| c.key == key) {
            return (hit.prev.clone(), hit.next.clone());
        }
        let prev = page_pixmap(f, f.prev_page, text, w, h);
        let next = page_pixmap(f, f.page, text, w, h);
        *slot = Some(SwipeCache { key, prev: prev.clone(), next: next.clone() });
        (prev, next)
    })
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
    paint_page_buttons(&mut c, f, page);
    c.take()
}

fn paint_frame(c: &mut Canvas, f: &ViewFrame) {
    let pal = ThemePalette::for_appearance(f.appearance);
    match f.mode {
        Mode::Compact => compact(c, f, pal),
        Mode::Expanded => expanded(c, f, pal),
    }
}

fn compact(c: &mut Canvas, f: &ViewFrame, pal: ThemePalette) {
    let (w, h) = (f.size.width as f32, f.size.height as f32);
    c.notch_shell(0.0, 0.0, w, h, COMPACT_EAR, COMPACT_R, pal.bg);
    compact_body(c, f, pal);
}

fn compact_body(c: &mut Canvas, f: &ViewFrame, pal: ThemePalette) {
    compact_indicator(c, f, pal);
    let right_limit = COMPACT_W - COMPACT_PAD_X - COMPACT_CHEVRON_W - COMPACT_TEXT_GAP;
    let tx = if f.playing || f.has_note() { COMPACT_TEXT_IND_X } else { COMPACT_PAD_X };
    c.text_marquee(&f.title, tx, 11.0, 12.0, pal.ink, right_limit - tx, f.marquee_phase);
    chevron(c, pal.sub);
}

fn compact_indicator(c: &mut Canvas, f: &ViewFrame, pal: ThemePalette) {
    let cy = COMPACT_H / 2.0;
    if f.playing {
        equalizer(c, COMPACT_IND_X, cy, f.eq_phase, pal.ok);
        return;
    }
    if f.has_note() {
        c.circle(COMPACT_IND_X, cy, 4.0, pal.ok);
    }
}

fn equalizer(c: &mut Canvas, cx: f32, cy: f32, phase: f32, col: Rgb) {
    for (i, off) in [0.0_f32, 2.1, 4.2].iter().enumerate() {
        let h = eq_bar_height(phase, *off, 4.0, 13.0);
        let x = cx - 8.0 + i as f32 * 7.0;
        c.rrect(x, cy - h / 2.0, 4.0, h, 2.0, col);
    }
}

fn chevron(c: &mut Canvas, col: Rgb) {
    let x0 = COMPACT_W - COMPACT_PAD_X - COMPACT_CHEVRON_W;
    let cy = COMPACT_H / 2.0;
    c.line(x0, cy - 3.0, x0 + 5.0, cy + 2.0, 2.0, col);
    c.line(x0 + 5.0, cy + 2.0, x0 + COMPACT_CHEVRON_W, cy - 3.0, 2.0, col);
}

fn expanded(c: &mut Canvas, f: &ViewFrame, _pal: ThemePalette) {
    paint_shell_backdrop(c, f, (0.0, f.size.width as f32, f.size.height as f32), (EXP_EAR, EXP_R));
    paint_expanded_content(c, f);
}

fn paint_shell_backdrop(c: &mut Canvas, f: &ViewFrame, (x, w, h): (f32, f32, f32), (ear, rad): (f32, f32)) {
    let pal = ThemePalette::for_appearance(f.appearance);
    c.notch_shell(x, 0.0, w, h, ear, rad, pal.bg);
    let accent = if f.playing { media_art(f, pal).1 } else { pal.accent };
    let spec =
        renabar_backdrop::BackdropSpec { x, w, h, ear, rad, bg: pal.bg, accent, phase: f.bg_phase, cursor: f.cursor };
    renabar_backdrop::paint_aurora(c.pixmap_mut(), RENDER_SCALE, &spec);
}

fn paint_expanded_content(c: &mut Canvas, f: &ViewFrame) {
    paint_page(c, f, f.page);
    paint_page_buttons(c, f, f.page);
    paint_chrome(c, f);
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

fn media_art(f: &ViewFrame, pal: ThemePalette) -> (Option<Pixmap>, Rgb) {
    let dark = f.appearance == Appearance::Dark;
    f.artwork.as_deref().map_or((None, pal.accent), |b| cached_artwork(b, dark))
}

fn paint_page_buttons(c: &mut Canvas, f: &ViewFrame, page: usize) {
    let pal = ThemePalette::for_appearance(f.appearance);
    if page == 0 {
        let accent = media_art(f, pal).1;
        for b in crate::layout::media_buttons(f.playing) {
            paint_button(c, &b, f.playing, pal, accent);
        }
    } else if page == 1 && f.has_note() {
        paint_button(c, &crate::layout::dismiss_button(), f.playing, pal, pal.accent);
    }
}

fn paint_chrome(c: &mut Canvas, f: &ViewFrame) {
    let pal = ThemePalette::for_appearance(f.appearance);
    for b in f.buttons.iter().filter(|b| b.id == ActionId::Collapse) {
        paint_button(c, b, f.playing, pal, pal.accent);
    }
    dots(c, EXP_W / 2.0, EXP_H - 12.0, f.page_count, f.page);
}

fn paint_media_page(c: &mut Canvas, f: &ViewFrame) {
    let pal = ThemePalette::for_appearance(f.appearance);
    let (art, accent) = media_art(f, pal);
    paint_media_tile(c, f, art.as_ref(), pal, accent);
    paint_media_meta(c, f, pal, accent);
    paint_media_progress(c, f, pal, accent);
}

fn paint_media_tile(c: &mut Canvas, f: &ViewFrame, art: Option<&Pixmap>, pal: ThemePalette, accent: Rgb) {
    let (cx, cy) = (EXP_PAD_X + ART_SIZE / 2.0, EXP_PAD_Y + ART_SIZE / 2.0);
    if let Some(pm) = art {
        c.circle_a(cx, cy, ART_SIZE * 0.54, accent, 42);
        c.draw_pixmap_rounded(pm, EXP_PAD_X, EXP_PAD_Y, ART_SIZE, ART_SIZE, 16.0);
        return;
    }
    icon_tile(c, EXP_PAD_X, EXP_PAD_Y, ART_SIZE, if f.playing { pal.ok } else { accent });
    if f.playing {
        return equalizer(c, cx, cy, f.eq_phase, pal.ok);
    }
    icons::play(c, cx + 2.0, cy, 32.0, pal.ink);
}

fn paint_media_meta(c: &mut Canvas, f: &ViewFrame, pal: ThemePalette, accent: Rgb) {
    let max_w = EXP_W - MEDIA_COL_X - EXP_PAD_X - CHROME_BTN - EXP_GAP;
    c.text_marquee(&f.track_title, MEDIA_COL_X, EXP_PAD_Y + 2.0, 15.0, pal.ink, max_w, f.marquee_phase);
    let sub_col = if f.playing { accent } else { pal.sub };
    c.text_fit(&f.track_artist, MEDIA_COL_X, EXP_PAD_Y + 22.0, 12.5, sub_col, max_w);
}

fn paint_media_progress(c: &mut Canvas, f: &ViewFrame, pal: ThemePalette, accent: Rgb) {
    let w = right_edge(EXP_W, EXP_PAD_X) - MEDIA_COL_X;
    let frac = ratio(f.elapsed_secs.unwrap_or(0), f.duration_secs.unwrap_or(0));
    progress_bar(c, MEDIA_COL_X, EXP_PAD_Y + 44.0, w, 5.0, frac, accent);
    c.text(&fmt_time(f.elapsed_secs), MEDIA_COL_X, EXP_PAD_Y + 53.0, 10.5, pal.sub);
    c.text_r(&fmt_time(f.duration_secs), right_edge(EXP_W, EXP_PAD_X), EXP_PAD_Y + 53.0, 10.5, pal.sub);
}

fn fmt_time(secs: Option<u32>) -> String {
    match secs {
        Some(s) => format!("{}:{:02}", s / 60, s % 60),
        None => "--:--".into(),
    }
}

fn paint_note_page(c: &mut Canvas, f: &ViewFrame) {
    let pal = ThemePalette::for_appearance(f.appearance);
    let (cx, cy) = (EXP_PAD_X + TILE_SIZE / 2.0, EXP_PAD_Y + TILE_SIZE / 2.0);
    icon_tile(c, EXP_PAD_X, EXP_PAD_Y, TILE_SIZE, if f.has_note() { pal.ok } else { pal.surface_2 });
    if f.has_note() {
        c.circle(cx, cy, 8.0, pal.ok);
        return note_panel(c, f, pal);
    }
    c.text_fit("No notifications", HEADER_TEXT_X, EXP_PAD_Y + 6.0, 15.0, pal.ink, 220.0);
    c.text_fit("Listening on macOS & /tmp/renabar.sock", HEADER_TEXT_X, EXP_PAD_Y + 28.0, 12.0, pal.sub, 240.0);
}

fn note_panel(c: &mut Canvas, f: &ViewFrame, pal: ThemePalette) {
    let top_w = EXP_W - HEADER_TEXT_X - EXP_PAD_X - CHROME_BTN * 2.0 - 20.0;
    let body_w = EXP_W - HEADER_TEXT_X - EXP_PAD_X;
    c.text_fit(&f.note_source, HEADER_TEXT_X, EXP_PAD_Y, 11.0, pal.accent, top_w);
    c.text_fit(&f.note_title, HEADER_TEXT_X, EXP_PAD_Y + 16.0, 14.5, pal.ink, top_w);
    let (l1, l2) = split_two_lines(&f.note_body, 38);
    c.text_fit(&l1, HEADER_TEXT_X, EXP_PAD_Y + 38.0, 12.0, pal.sub, body_w);
    if !l2.is_empty() {
        c.text_fit(&l2, HEADER_TEXT_X, EXP_PAD_Y + 54.0, 12.0, pal.sub, body_w);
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

fn paint_button(c: &mut Canvas, b: &ButtonSpec, playing: bool, pal: ThemePalette, accent: Rgb) {
    match b.id {
        ActionId::Toggle | ActionId::SelectPage(_) => {}
        ActionId::Collapse => circle_chrome(c, b, pal.surface_2, |c, x, y, s| icons::close(c, x, y, s, pal.ink)),
        ActionId::DismissNote => circle_chrome(c, b, pal.surface, |c, x, y, s| icons::close(c, x, y, s, pal.sub)),
        ActionId::Media(action) => media_button(c, b, action, playing, pal, accent),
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

fn media_button(c: &mut Canvas, b: &ButtonSpec, action: MediaAction, playing: bool, pal: ThemePalette, accent: Rgb) {
    let cx = b.rect.x + b.rect.w / 2.0;
    let cy = b.rect.y + b.rect.h / 2.0;
    let primary = matches!(action, MediaAction::Toggle);
    let d = if primary { MEDIA_LG } else { MEDIA_SM };
    c.circle(cx, cy, d / 2.0, if primary { accent } else { pal.surface });
    let fg = if primary { INK } else { pal.ink };
    media_icon(c, cx, cy, action, playing, d, fg);
}

fn media_icon(c: &mut Canvas, cx: f32, cy: f32, action: MediaAction, playing: bool, d: f32, fg: Rgb) {
    let s = d * 0.5;
    match action {
        MediaAction::Previous => icons::prev(c, cx, cy, s, fg),
        MediaAction::Next => icons::next(c, cx, cy, s, fg),
        MediaAction::Toggle if playing => icons::pause(c, cx, cy, s, fg),
        MediaAction::Toggle => icons::play(c, cx + 1.0, cy, s, fg),
    }
}
