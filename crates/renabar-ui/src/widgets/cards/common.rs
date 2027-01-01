//! Shared card layout constants and tiny composition helpers.

use super::super::canvas::Canvas;
use super::super::theme::*;

/// Content origin (card surface starts at SHADOW_M).
pub const X0: f32 = SHADOW_M + 22.0; // 48
pub const Y0: f32 = SHADOW_M + 18.0; // 44
pub const X1: f32 = SHADOW_M + CARD_W - 22.0; // 404

pub fn header(c: &mut Canvas, title: &str, right: &str, accent: Rgb) {
    c.text(title, X0, Y0, 13.0, accent);
    c.text_r(right, X1, Y0, 13.0, accent);
}

pub fn section_label(c: &mut Canvas, s: &str, x: f32, y: f32, col: Rgb) {
    c.text(s, x, y, 11.0, col);
}

pub fn stat(c: &mut Canvas, value: &str, cx: f32, y: f32, col: Rgb) {
    c.text_c(value, cx, y, 11.0, col);
}

pub fn chip(c: &mut Canvas, label: &str, x: f32, y: f32, w: f32, col: Rgb) {
    c.rrect(x, y, w, 24.0, 12.0, PANEL_2);
    c.text_c(label, x + w / 2.0, y + 5.0, 11.0, col);
}
