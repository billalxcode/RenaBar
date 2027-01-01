//! Reusable card components in the reference visual language.

use super::canvas::Canvas;
use super::math::dot_center_x;
use super::theme::*;

/// Paints the soft shadow stack and the black rounded card surface.
pub fn card_surface(c: &mut Canvas) {
    shadow(c);
    c.rrect(SHADOW_M, SHADOW_M, CARD_W, CARD_H, CARD_R, BLACK);
}

fn shadow(c: &mut Canvas) {
    for i in (1..=7).rev() {
        shadow_layer(c, i);
    }
}

fn shadow_layer(c: &mut Canvas, i: i32) {
    let grow = i as f32 * 2.2;
    let alpha = (26 - i * 3).max(4) as u8;
    let x = SHADOW_M - grow;
    let y = SHADOW_M - grow * 0.5 + 6.0;
    c.rrect_a(x, y, CARD_W + grow * 2.0, CARD_H + grow, CARD_R + grow, (0, 0, 0), alpha);
}

pub fn pill(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, fill: Rgb) {
    c.rrect(x, y, w, h, h / 2.0, fill);
}

pub fn pill_tinted(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, tint: Rgb) {
    c.rrect_a(x, y, w, h, h / 2.0, tint, 34);
}

pub fn pill_button(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, label: &str, tint: Rgb, fg: Rgb) {
    pill_tinted(c, x, y, w, h, tint);
    c.text_c(label, x + w / 2.0, y + h / 2.0 - 6.5, 13.0, fg);
}

pub fn solid_button(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, label: &str, fill: Rgb) {
    pill(c, x, y, w, h, fill);
    c.text_c(label, x + w / 2.0, y + h / 2.0 - 6.5, 13.0, INK);
}

pub fn icon_tile(c: &mut Canvas, x: f32, y: f32, d: f32, tint: Rgb) {
    c.rrect_a(x, y, d, d, d * 0.32, tint, 40);
}

pub fn ring_track(c: &mut Canvas, cx: f32, cy: f32, r: f32, thick: f32) {
    c.ring(cx, cy, r, thick, TRACK, 1.0);
}

pub fn ring_value(c: &mut Canvas, cx: f32, cy: f32, r: f32, thick: f32, color: Rgb, frac: f32) {
    ring_track(c, cx, cy, r, thick);
    c.ring(cx, cy, r, thick, color, frac);
}

pub fn dot(c: &mut Canvas, cx: f32, cy: f32, r: f32, color: Rgb) {
    c.circle(cx, cy, r, color);
}

/// Vertical bar chart with rounded bars; `values` are 0..1 fractions.
pub fn bar_chart(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, values: &[f32], colors: &[Rgb]) {
    let n = values.len().max(1) as f32;
    let gap = 5.0;
    let bw = (w - gap * (n - 1.0)) / n;
    for (i, v) in values.iter().enumerate() {
        let bh = (h * v.clamp(0.05, 1.0)).max(6.0);
        let bx = x + i as f32 * (bw + gap);
        let by = y + h - bh;
        let color = colors.get(i).copied().unwrap_or(BLUE);
        c.rrect(bx, by, bw, bh, bw / 2.0, color);
    }
}

pub fn avatar(c: &mut Canvas, cx: f32, cy: f32, r: f32, a: Rgb, b: Rgb, initials: &str) {
    c.circle(cx, cy, r, PANEL_2);
    c.circle(cx, cy, r - 2.0, a);
    c.circle_a(cx - r * 0.25, cy - r * 0.3, r * 0.55, b, 90);
    c.text_c(initials, cx, cy - 7.0, r * 0.8, INK);
}

pub fn dots(c: &mut Canvas, cx: f32, y: f32, count: usize, active: usize) {
    for i in 0..count {
        let x = dot_center_x(cx, count, i, 12.0);
        let color = if i == active { INK } else { FAINT };
        c.circle(x, y, 3.0, color);
    }
}

pub fn progress_bar(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, frac: f32, color: Rgb) {
    c.rrect(x, y, w, h, h / 2.0, PANEL_2);
    c.rrect(x, y, (w * frac.clamp(0.0, 1.0)).max(h), h, h / 2.0, color);
}
