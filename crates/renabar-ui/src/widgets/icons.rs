//! Tiny monochrome vector icons drawn with canvas primitives.
//! Each icon is centered at `(cx, cy)` inside a box of `s` points.

use super::canvas::Canvas;
use super::theme::{BLACK, Rgb};

pub fn heart(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    let mut b = tiny_skia::PathBuilder::new();
    let k = s * 0.5;
    b.move_to(cx, cy + k * 0.75);
    b.cubic_to(cx - k * 1.25, cy - k * 0.05, cx - k * 0.62, cy - k * 0.95, cx, cy - k * 0.35);
    b.cubic_to(cx + k * 0.62, cy - k * 0.95, cx + k * 1.25, cy - k * 0.05, cx, cy + k * 0.75);
    b.close();
    if let Some(p) = b.finish() {
        c.fill_path_pub(&p, col);
    }
}

pub fn cup(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.rrect(cx - s * 0.26, cy - s * 0.3, s * 0.5, s * 0.56, s * 0.12, col);
    c.rrect(cx - s * 0.18, cy - s * 0.02, s * 0.34, s * 0.2, s * 0.08, (30, 120, 220));
    c.arc(cx + s * 0.26, cy - s * 0.02, s * 0.14, s * 0.08, col, -70.0, 70.0);
}

pub fn dumbbell(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.line(cx - s * 0.28, cy, cx + s * 0.28, cy, s * 0.12, col);
    c.rrect(cx - s * 0.42, cy - s * 0.18, s * 0.14, s * 0.36, 3.0, col);
    c.rrect(cx + s * 0.28, cy - s * 0.18, s * 0.14, s * 0.36, 3.0, col);
    c.rrect(cx - s * 0.3, cy - s * 0.12, s * 0.08, s * 0.24, 2.0, col);
    c.rrect(cx + s * 0.22, cy - s * 0.12, s * 0.08, s * 0.24, 2.0, col);
}

pub fn bed(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.line(cx - s * 0.4, cy + s * 0.25, cx - s * 0.4, cy - s * 0.2, s * 0.1, col);
    c.rrect(cx - s * 0.38, cy - s * 0.05, s * 0.78, s * 0.3, 5.0, col);
    c.rrect(cx - s * 0.3, cy - s * 0.22, s * 0.22, s * 0.18, 5.0, col);
}

pub fn foot(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    footprint(c, cx - s * 0.16, cy + s * 0.08, s * 0.62, col);
    footprint(c, cx + s * 0.17, cy - s * 0.1, s * 0.62, col);
}

fn footprint(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.rrect(cx - s * 0.16, cy - s * 0.05, s * 0.32, s * 0.42, s * 0.16, col);
    for i in 0..3 {
        c.circle(cx - s * 0.14 + i as f32 * s * 0.14, cy - s * 0.18, s * 0.05, col);
    }
}

pub fn play(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    let mut b = tiny_skia::PathBuilder::new();
    let k = s * 0.34;
    b.move_to(cx - k * 0.7, cy - k);
    b.line_to(cx + k, cy);
    b.line_to(cx - k * 0.7, cy + k);
    b.close();
    if let Some(p) = b.finish() {
        c.fill_path_pub(&p, col);
    }
}

pub fn pause(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.rrect(cx - s * 0.22, cy - s * 0.3, s * 0.16, s * 0.6, 3.0, col);
    c.rrect(cx + s * 0.06, cy - s * 0.3, s * 0.16, s * 0.6, 3.0, col);
}

pub fn next(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    play(c, cx - s * 0.12, cy, s * 0.8, col);
    c.rrect(cx + s * 0.22, cy - s * 0.26, s * 0.1, s * 0.52, 2.0, col);
}

pub fn prev(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    let mut b = tiny_skia::PathBuilder::new();
    let k = s * 0.34;
    b.move_to(cx + s * 0.12 + k * 0.7, cy - k);
    b.line_to(cx + s * 0.12 - k, cy);
    b.line_to(cx + s * 0.12 + k * 0.7, cy + k);
    b.close();
    if let Some(p) = b.finish() {
        c.fill_path_pub(&p, col);
    }
    c.rrect(cx - s * 0.32, cy - s * 0.26, s * 0.1, s * 0.52, 2.0, col);
}

pub fn plus(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.line(cx - s * 0.28, cy, cx + s * 0.28, cy, s * 0.12, col);
    c.line(cx, cy - s * 0.28, cx, cy + s * 0.28, s * 0.12, col);
}

pub fn close(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.line(cx - s * 0.24, cy - s * 0.24, cx + s * 0.24, cy + s * 0.24, s * 0.1, col);
    c.line(cx + s * 0.24, cy - s * 0.24, cx - s * 0.24, cy + s * 0.24, s * 0.1, col);
}

pub fn refresh(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.arc(cx, cy, s * 0.28, s * 0.09, col, 30.0, 300.0);
    let ax = cx + s * 0.24;
    let ay = cy - s * 0.16;
    c.line(ax, ay, ax + s * 0.16, ay - s * 0.02, s * 0.09, col);
    c.line(ax, ay, ax + s * 0.02, ay + s * 0.16, s * 0.09, col);
}

pub fn waves(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    for i in -1..=1 {
        let y = cy + i as f32 * s * 0.18;
        c.arc(cx - s * 0.1, y, s * 0.18, s * 0.07, col, -50.0, 50.0);
    }
}

pub fn trash(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.rrect(cx - s * 0.24, cy - s * 0.12, s * 0.48, s * 0.42, 4.0, col);
    c.line(cx - s * 0.3, cy - s * 0.18, cx + s * 0.3, cy - s * 0.18, s * 0.09, col);
    c.line(cx - s * 0.1, cy - s * 0.3, cx + s * 0.1, cy - s * 0.3, s * 0.09, col);
}

pub fn stop_square(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.rrect(cx - s * 0.24, cy - s * 0.24, s * 0.48, s * 0.48, 2.0, col);
}

pub fn wifi(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.arc(cx, cy + s * 0.24, s * 0.5, s * 0.09, col, -48.0, 48.0);
    c.arc(cx, cy + s * 0.24, s * 0.3, s * 0.09, col, -48.0, 48.0);
    c.circle(cx, cy + s * 0.24, s * 0.08, col);
}

pub fn bluetooth(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    let (dx, dy) = (s * 0.22, s * 0.34);
    c.line(cx, cy - dy, cx, cy + dy, s * 0.09, col);
    c.line(cx, cy - dy, cx + dx, cy - dy * 0.4, s * 0.09, col);
    c.line(cx + dx, cy - dy * 0.4, cx - dx, cy + dy * 0.45, s * 0.09, col);
    c.line(cx, cy + dy, cx + dx, cy + dy * 0.4, s * 0.09, col);
    c.line(cx + dx, cy + dy * 0.4, cx - dx, cy - dy * 0.45, s * 0.09, col);
}

pub fn headphones(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.arc(cx, cy + s * 0.04, s * 0.34, s * 0.09, col, -90.0, 90.0);
    c.rrect(cx - s * 0.42, cy + s * 0.02, s * 0.16, s * 0.3, 4.0, col);
    c.rrect(cx + s * 0.26, cy + s * 0.02, s * 0.16, s * 0.3, 4.0, col);
}

pub fn sun(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.circle(cx, cy, s * 0.2, col);
    for i in 0..8 {
        let a = i as f32 * 45.0;
        let (x1, y1) = polar(cx, cy, s * 0.3, a);
        let (x2, y2) = polar(cx, cy, s * 0.42, a);
        c.line(x1, y1, x2, y2, s * 0.07, col);
    }
}

pub fn warning(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    let mut b = tiny_skia::PathBuilder::new();
    let k = s * 0.42;
    b.move_to(cx, cy - k);
    b.line_to(cx + k, cy + k * 0.8);
    b.line_to(cx - k, cy + k * 0.8);
    b.close();
    if let Some(p) = b.finish() {
        c.fill_path_pub(&p, col);
    }
    c.circle(cx, cy + s * 0.12, s * 0.05, (20, 20, 24));
    c.rrect(cx - s * 0.035, cy - s * 0.16, s * 0.07, s * 0.2, 3.0, (20, 20, 24));
}

pub fn trophy(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.rrect(cx - s * 0.2, cy - s * 0.32, s * 0.4, s * 0.34, 5.0, col);
    c.line(cx - s * 0.2, cy - s * 0.22, cx - s * 0.34, cy - s * 0.18, s * 0.08, col);
    c.line(cx + s * 0.2, cy - s * 0.22, cx + s * 0.34, cy - s * 0.18, s * 0.08, col);
    c.rrect(cx - s * 0.05, cy + s * 0.02, s * 0.1, s * 0.16, 2.0, col);
    c.rrect(cx - s * 0.16, cy + s * 0.16, s * 0.32, s * 0.08, 3.0, col);
}

pub fn speaker(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.rrect(cx - s * 0.34, cy - s * 0.1, s * 0.16, s * 0.2, 3.0, col);
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(cx - s * 0.18, cy - s * 0.1);
    b.line_to(cx + s * 0.02, cy - s * 0.28);
    b.line_to(cx + s * 0.02, cy + s * 0.28);
    b.line_to(cx - s * 0.18, cy + s * 0.1);
    b.close();
    if let Some(p) = b.finish() {
        c.fill_path_pub(&p, col);
    }
    c.arc(cx + s * 0.08, cy, s * 0.16, s * 0.06, col, -45.0, 45.0);
}

pub fn qr(c: &mut Canvas, x: f32, y: f32, d: f32, col: Rgb) {
    let u = d / 7.0;
    for (ix, iy) in [(0, 0), (4, 0), (0, 4)] {
        c.rrect(x + ix as f32 * u, y + iy as f32 * u, u * 3.0, u * 3.0, 2.0, col);
        c.rrect(x + (ix + 1) as f32 * u, y + (iy + 1) as f32 * u, u, u, 1.0, (10, 40, 20));
    }
    c.rrect(x + 4.0 * u, y + 4.0 * u, u * 2.0, u * 2.0, 1.0, col);
}

pub fn nav_arrow(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    let mut b = tiny_skia::PathBuilder::new();
    b.move_to(cx, cy - s * 0.36);
    b.line_to(cx + s * 0.3, cy + s * 0.3);
    b.line_to(cx, cy + s * 0.14);
    b.line_to(cx - s * 0.3, cy + s * 0.3);
    b.close();
    if let Some(p) = b.finish() {
        c.fill_path_pub(&p, col);
    }
}

pub fn bike(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.circle_stroke_pub(cx - s * 0.26, cy + s * 0.2, s * 0.18, s * 0.07, col);
    c.circle_stroke_pub(cx + s * 0.26, cy + s * 0.2, s * 0.18, s * 0.07, col);
    c.line(cx - s * 0.26, cy + s * 0.2, cx - s * 0.05, cy - s * 0.12, s * 0.07, col);
    c.line(cx - s * 0.05, cy - s * 0.12, cx + s * 0.12, cy + s * 0.2, s * 0.07, col);
    c.line(cx - s * 0.05, cy - s * 0.12, cx + s * 0.14, cy - s * 0.12, s * 0.07, col);
}

pub fn train(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.rrect(cx - s * 0.26, cy - s * 0.34, s * 0.52, s * 0.56, 8.0, col);
    c.rrect(cx - s * 0.18, cy - s * 0.24, s * 0.36, s * 0.2, 4.0, (10, 30, 60));
    c.circle(cx - s * 0.12, cy + s * 0.12, s * 0.05, (10, 30, 60));
    c.circle(cx + s * 0.12, cy + s * 0.12, s * 0.05, (10, 30, 60));
}

pub fn bus(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.rrect(cx - s * 0.3, cy - s * 0.3, s * 0.6, s * 0.52, 7.0, col);
    c.rrect(cx - s * 0.22, cy - s * 0.22, s * 0.44, s * 0.18, 3.0, (40, 10, 10));
    c.circle(cx - s * 0.16, cy + s * 0.14, s * 0.06, (20, 20, 24));
    c.circle(cx + s * 0.16, cy + s * 0.14, s * 0.06, (20, 20, 24));
}

pub fn tube(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgb) {
    c.circle(cx, cy, s * 0.34, col);
    c.circle(cx, cy, s * 0.2, BLACK);
    c.rrect(cx - s * 0.3, cy - s * 0.05, s * 0.6, s * 0.1, 2.0, col);
}

pub fn card_chip(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    c.rrect(x, y, w, h, 6.0, (255, 255, 255));
    c.rrect(x + 8.0, y + 8.0, w * 0.28, h * 0.3, 4.0, (255, 214, 10));
    c.rrect(x + 8.0, y + h - 16.0, w * 0.5, 4.0, 2.0, (220, 220, 226));
}

fn polar(cx: f32, cy: f32, r: f32, deg: f32) -> (f32, f32) {
    let a = deg.to_radians();
    (cx + r * a.sin(), cy - r * a.cos())
}
