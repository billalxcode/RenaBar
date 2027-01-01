//! Renders every reference card to PNG and composites the contact sheet.

use super::canvas::Canvas;
use super::cards::CARDS;
use super::theme::{CARD_H, CARD_W, SHADOW_M, SHEET_BG};
use crate::text::TextRenderer;
use std::path::Path;
use tiny_skia::{Pixmap, PixmapPaint, Transform};

const COLS: u32 = 3;
const GAP: i32 = 40;
const MARGIN: i32 = 72;
const LOGICAL_W: f32 = CARD_W + SHADOW_M * 2.0;
const LOGICAL_H: f32 = CARD_H + SHADOW_M * 2.0;

pub fn render_all(scale: f32) -> Vec<(String, Pixmap)> {
    let cw = (LOGICAL_W * scale) as u32;
    let ch = (LOGICAL_H * scale) as u32;
    let mut text = TextRenderer::new();
    let mut out = Vec::with_capacity(CARDS.len());
    for (name, draw) in CARDS {
        let mut canvas = Canvas::new(&mut text, cw, ch, scale);
        draw(&mut canvas);
        out.push((name.to_string(), canvas.take()));
    }
    out
}

pub fn render_gallery(dir: &str) -> Result<(), String> {
    let out = Path::new(dir);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let cards = render_all(2.0);
    save_each(out, &cards)?;
    let sheet = composite_sheet(&cards);
    sheet.save_png(out.join("renabar-gallery.png")).map_err(|e| e.to_string())?;
    Ok(())
}

fn save_each(out: &Path, cards: &[(String, Pixmap)]) -> Result<(), String> {
    for (name, pm) in cards {
        pm.save_png(out.join(format!("{name}.png"))).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn composite_sheet(cards: &[(String, Pixmap)]) -> Pixmap {
    let (cw, ch) = (cards[0].1.width() as i32, cards[0].1.height() as i32);
    let rows = (cards.len() as u32).div_ceil(COLS);
    let (w, h) = sheet_size(rows, cw, ch);
    let mut sheet = Pixmap::new(w, h).expect("sheet");
    sheet.fill(tiny_skia::Color::from_rgba8(SHEET_BG.0, SHEET_BG.1, SHEET_BG.2, 255));
    for (i, (_, pm)) in cards.iter().enumerate() {
        blit_card(&mut sheet, pm, i as u32, cw, ch);
    }
    sheet
}

fn sheet_size(rows: u32, cw: i32, ch: i32) -> (u32, u32) {
    let w = (MARGIN * 2 + COLS as i32 * cw + (COLS as i32 - 1) * GAP) as u32;
    let h = (MARGIN * 2 + rows as i32 * ch + (rows as i32 - 1) * GAP) as u32;
    (w, h)
}

fn blit_card(sheet: &mut Pixmap, pm: &Pixmap, i: u32, cw: i32, ch: i32) {
    let col = (i % COLS) as i32;
    let row = (i / COLS) as i32;
    let x = MARGIN + col * (cw + GAP);
    let y = MARGIN + row * (ch + GAP);
    sheet.draw_pixmap(x, y, pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
}
