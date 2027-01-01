//! Scale-aware 2D canvas over a CPU `Pixmap` plus shaped text.

use super::theme::{Rgb, solid};
use crate::text::TextRenderer;
use std::cell::RefCell;
use tiny_skia::{Color, FillRule, Mask, Paint, PathBuilder, Pixmap, Stroke, Transform};

type NotchMaskKey = (u32, u32, u32, u32, u32, u32, u32);

thread_local! {
    static NOTCH_MASK_CACHE: RefCell<Option<(NotchMaskKey, Mask)>> = const { RefCell::new(None) };
}

pub struct Canvas<'a> {
    pm: Pixmap,
    text: &'a mut TextRenderer,
    s: f32,
}

impl<'a> Canvas<'a> {
    pub fn new(text: &'a mut TextRenderer, w: u32, h: u32, scale: f32) -> Self {
        Self { pm: Pixmap::new(w, h).expect("canvas"), text, s: scale }
    }

    pub fn take(self) -> Pixmap {
        self.pm
    }

    pub fn pixmap_mut(&mut self) -> &mut Pixmap {
        &mut self.pm
    }

    pub fn scale(&self) -> f32 {
        self.s
    }

    pub fn clear(&mut self, color: Color) {
        self.pm.fill(color);
    }

    pub fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgb) {
        let r = tiny_skia::Rect::from_xywh(x * self.s, y * self.s, w * self.s, h * self.s);
        let Some(r) = r else { return };
        self.pm.fill_rect(r, &paint(solid(c)), Transform::identity(), None);
    }

    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, rad: f32, c: Rgb) {
        let path = rounded_path(x, y, w, h, rad, self.s);
        self.pm.fill_path(&path, &paint(solid(c)), FillRule::Winding, Transform::identity(), None);
    }

    pub fn notch_shell(&mut self, x: f32, y: f32, w: f32, h: f32, ear: f32, rad: f32, c: Rgb) {
        let path = notch_path(x, y, w, h, ear, rad, self.s);
        self.pm.fill_path(&path, &paint(solid(c)), FillRule::Winding, Transform::identity(), None);
    }

    pub fn rrect_a(&mut self, x: f32, y: f32, w: f32, h: f32, rad: f32, c: Rgb, alpha: u8) {
        let path = rounded_path(x, y, w, h, rad, self.s);
        self.pm.fill_path(
            &path,
            &paint(Color::from_rgba8(c.0, c.1, c.2, alpha)),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }

    pub fn rrect_stroke(&mut self, x: f32, y: f32, w: f32, h: f32, rad: f32, c: Rgb, width: f32) {
        let path = rounded_path(x, y, w, h, rad, self.s);
        let stroke = Stroke { width: width * self.s, ..Stroke::default() };
        self.pm.stroke_path(&path, &paint(solid(c)), &stroke, Transform::identity(), None);
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        let path = circle_path(cx, cy, r, self.s);
        self.pm.fill_path(&path, &paint(solid(c)), FillRule::Winding, Transform::identity(), None);
    }

    pub fn circle_a(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, alpha: u8) {
        let path = circle_path(cx, cy, r, self.s);
        self.pm.fill_path(
            &path,
            &paint(Color::from_rgba8(c.0, c.1, c.2, alpha)),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }

    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, thick: f32, c: Rgb, frac: f32) {
        self.arc(cx, cy, r, thick, c, -90.0, -90.0 + 360.0 * frac.clamp(0.0, 1.0));
    }

    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, thick: f32, c: Rgb, a0: f32, a1: f32) {
        let path = arc_path(cx, cy, r, a0, a1, self.s);
        let stroke = Stroke { width: thick * self.s, line_cap: tiny_skia::LineCap::Round, ..Stroke::default() };
        self.pm.stroke_path(&path, &paint(solid(c)), &stroke, Transform::identity(), None);
    }

    pub fn fill_path_pub(&mut self, path: &tiny_skia::Path, c: Rgb) {
        let transform = Transform::from_scale(self.s, self.s);
        self.pm.fill_path(path, &paint(solid(c)), FillRule::Winding, transform, None);
    }

    pub fn circle_stroke_pub(&mut self, cx: f32, cy: f32, r: f32, w: f32, c: Rgb) {
        let path = circle_path(cx, cy, r, self.s);
        let stroke = Stroke { width: w * self.s, ..Stroke::default() };
        self.pm.stroke_path(&path, &paint(solid(c)), &stroke, Transform::identity(), None);
    }

    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, w: f32, c: Rgb) {
        let mut b = PathBuilder::new();
        b.move_to(x1 * self.s, y1 * self.s);
        b.line_to(x2 * self.s, y2 * self.s);
        let Some(path) = b.finish() else { return };
        let stroke = Stroke { width: w * self.s, line_cap: tiny_skia::LineCap::Round, ..Stroke::default() };
        self.pm.stroke_path(&path, &paint(solid(c)), &stroke, Transform::identity(), None);
    }

    pub fn text(&mut self, s: &str, x: f32, y: f32, size: f32, c: Rgb) {
        self.text.line(&mut self.pm, s, (x * self.s, y * self.s), size * self.s, c);
    }

    pub fn text_b(&mut self, s: &str, x: f32, y: f32, size: f32, c: Rgb) {
        self.text.line_weight(&mut self.pm, s, (x * self.s, y * self.s), size * self.s, c, cosmic_text::Weight::BOLD);
    }

    pub fn text_cb(&mut self, s: &str, cx: f32, y: f32, size: f32, c: Rgb) {
        let w = self.measure_b(s, size);
        self.text_b(s, cx - w / 2.0, y, size, c);
    }

    pub fn text_rb(&mut self, s: &str, right: f32, y: f32, size: f32, c: Rgb) {
        let w = self.measure_b(s, size);
        self.text_b(s, right - w, y, size, c);
    }

    pub fn measure_b(&mut self, s: &str, size: f32) -> f32 {
        self.text.measure_weight(s, size * self.s, cosmic_text::Weight::BOLD) / self.s
    }

    pub fn text_c(&mut self, s: &str, cx: f32, y: f32, size: f32, c: Rgb) {
        let w = self.measure(s, size);
        self.text(s, cx - w / 2.0, y, size, c);
    }

    pub fn text_r(&mut self, s: &str, right: f32, y: f32, size: f32, c: Rgb) {
        let w = self.measure(s, size);
        self.text(s, right - w, y, size, c);
    }

    pub fn text_fit(&mut self, s: &str, x: f32, y: f32, size: f32, c: Rgb, max_w: f32) {
        self.text.line_clipped(&mut self.pm, s, (x * self.s, y * self.s), size * self.s, c, max_w * self.s);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text_marquee(&mut self, s: &str, x: f32, y: f32, size: f32, c: Rgb, max_w: f32, phase: f32) {
        let w = self.measure(s, size);
        if w <= max_w {
            self.text(s, x, y, size, c);
            return;
        }
        let off = (w - max_w) * marquee_curve(phase) * self.s;
        let (px, py) = (x * self.s, y * self.s);
        self.text.line_window(&mut self.pm, s, (px, py), size * self.s, c, max_w * self.s, off);
    }

    pub fn measure(&mut self, s: &str, size: f32) -> f32 {
        self.text.measure(s, size * self.s) / self.s
    }

    pub fn draw_pixmap(&mut self, pm: &Pixmap, x: f32, y: f32, w: f32, h: f32) {
        let sx = (w * self.s) / pm.width() as f32;
        let sy = (h * self.s) / pm.height() as f32;
        let transform = Transform::from_row(sx, 0.0, 0.0, sy, x * self.s, y * self.s);
        self.pm.draw_pixmap(0, 0, pm.as_ref(), &tiny_skia::PixmapPaint::default(), transform, None);
    }

    pub fn draw_pixmap_rounded(&mut self, pm: &Pixmap, x: f32, y: f32, w: f32, h: f32, rad: f32) {
        let Some(mut mask) = tiny_skia::Mask::new(self.pm.width(), self.pm.height()) else { return };
        mask.fill_path(&rounded_path(x, y, w, h, rad, self.s), FillRule::Winding, true, Transform::identity());
        let (sx, sy) = ((w * self.s) / pm.width() as f32, (h * self.s) / pm.height() as f32);
        let transform = Transform::from_row(sx, 0.0, 0.0, sy, x * self.s, y * self.s);
        self.pm.draw_pixmap(0, 0, pm.as_ref(), &tiny_skia::PixmapPaint::default(), transform, Some(&mask));
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_pixmap_notched(&mut self, pm: &Pixmap, x: f32, y: f32, w: f32, h: f32, ear: f32, rad: f32) {
        let key = (self.pm.width(), self.pm.height(), 0u32, w.to_bits(), h.to_bits(), ear.to_bits(), rad.to_bits());
        let s = self.s;
        NOTCH_MASK_CACHE.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.as_ref().is_none_or(|(k, _)| *k != key) {
                let Some(mut m) = Mask::new(key.0, key.1) else { return };
                m.fill_path(&notch_path(0.0, 0.0, w, h, ear, rad, s), FillRule::Winding, true, Transform::identity());
                *slot = Some((key, m));
            }
            if let Some((_, mask)) = slot.as_ref() {
                self.draw_masked(pm, x, y, w, h, 1.0, mask);
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_pixmap_morph(&mut self, pm: &Pixmap, dx: f32, clip: (f32, f32, f32, f32, f32), alpha: f32) {
        let Some(mut mask) = tiny_skia::Mask::new(self.pm.width(), self.pm.height()) else { return };
        let (mx, mw, mh, ear, rad) = clip;
        mask.fill_path(&notch_path(mx, 0.0, mw, mh, ear, rad, self.s), FillRule::Winding, true, Transform::identity());
        self.draw_masked(pm, dx, 0.0, pm.width() as f32 / self.s, pm.height() as f32 / self.s, alpha, &mask);
    }

    fn draw_masked(&mut self, pm: &Pixmap, x: f32, y: f32, w: f32, h: f32, opacity: f32, mask: &tiny_skia::Mask) {
        let (sx, sy) = ((w * self.s) / pm.width() as f32, (h * self.s) / pm.height() as f32);
        let transform = Transform::from_row(sx, 0.0, 0.0, sy, x * self.s, y * self.s);
        let p = tiny_skia::PixmapPaint { opacity, ..tiny_skia::PixmapPaint::default() };
        self.pm.draw_pixmap(0, 0, pm.as_ref(), &p, transform, Some(mask));
    }
}

fn paint(c: Color) -> Paint<'static> {
    Paint { shader: tiny_skia::Shader::SolidColor(c), ..Paint::default() }
}

fn marquee_curve(phase: f32) -> f32 {
    let p = phase.rem_euclid(1.0);
    if p < 0.2 {
        return 0.0;
    }
    if p < 0.7 {
        return (p - 0.2) / 0.5;
    }
    if p < 0.85 {
        return 1.0;
    }
    1.0 - (p - 0.85) / 0.15
}

fn notch_path(x: f32, y: f32, w: f32, h: f32, ear: f32, rad: f32, s: f32) -> tiny_skia::Path {
    let (x, y, w, h) = (x * s, y * s, w * s, h * s);
    let (e, r) = ((ear * s).min(w / 4.0), (rad * s).min(h / 2.0));
    let mut b = PathBuilder::new();
    notch_top(&mut b, x, y, w, e);
    b.line_to(x + w - e, y + h - r);
    notch_bottom(&mut b, x + e, y + h, w - e * 2.0, r);
    b.line_to(x + e, y + e);
    b.quad_to(x + e, y, x, y);
    b.close();
    b.finish().expect("notch path")
}

fn notch_top(b: &mut PathBuilder, x: f32, y: f32, w: f32, e: f32) {
    b.move_to(x, y);
    b.line_to(x + w, y);
    b.quad_to(x + w - e, y, x + w - e, y + e);
}

fn notch_bottom(b: &mut PathBuilder, x: f32, bottom: f32, inner_w: f32, r: f32) {
    b.quad_to(x + inner_w, bottom, x + inner_w - r, bottom);
    b.line_to(x + r, bottom);
    b.quad_to(x, bottom, x, bottom - r);
}

fn rounded_path(x: f32, y: f32, w: f32, h: f32, r: f32, s: f32) -> tiny_skia::Path {
    let r = r.min(w / 2.0).min(h / 2.0) * s;
    let (x, y, w, h) = (x * s, y * s, w * s, h * s);
    let mut b = PathBuilder::new();
    round_top(&mut b, x, y, w, r);
    round_right(&mut b, x, y, w, h, r);
    round_bottom(&mut b, x, y, h, r);
    round_left(&mut b, x, y, r);
    b.close();
    b.finish().expect("rounded path")
}

fn round_top(b: &mut PathBuilder, x: f32, y: f32, w: f32, r: f32) {
    b.move_to(x + r, y);
    b.line_to(x + w - r, y);
    b.cubic_to(x + w - r * 0.45, y, x + w, y + r * 0.45, x + w, y + r);
}

fn round_right(b: &mut PathBuilder, x: f32, y: f32, w: f32, h: f32, r: f32) {
    b.line_to(x + w, y + h - r);
    b.cubic_to(x + w, y + h - r * 0.45, x + w - r * 0.45, y + h, x + w - r, y + h);
}

fn round_bottom(b: &mut PathBuilder, x: f32, y: f32, h: f32, r: f32) {
    b.line_to(x + r, y + h);
    b.cubic_to(x + r * 0.45, y + h, x, y + h - r * 0.45, x, y + h - r);
}

fn round_left(b: &mut PathBuilder, x: f32, y: f32, r: f32) {
    b.line_to(x, y + r);
    b.cubic_to(x, y + r * 0.45, x + r * 0.45, y, x + r, y);
}

fn circle_path(cx: f32, cy: f32, r: f32, s: f32) -> tiny_skia::Path {
    let mut b = PathBuilder::new();
    b.push_circle(cx * s, cy * s, r * s);
    b.finish().expect("circle path")
}

fn arc_path(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, s: f32) -> tiny_skia::Path {
    let mut b = PathBuilder::new();
    for i in 0..=48 {
        let (x, y) = arc_point(cx, cy, r, a0, a1, i);
        if i == 0 {
            b.move_to(x * s, y * s);
        } else {
            b.line_to(x * s, y * s);
        }
    }
    b.finish().expect("arc path")
}

fn arc_point(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, i: i32) -> (f32, f32) {
    let deg = a0 + (a1 - a0) * i as f32 / 48.0;
    let a = deg.to_radians();
    (cx + r * a.sin(), cy - r * a.cos())
}
