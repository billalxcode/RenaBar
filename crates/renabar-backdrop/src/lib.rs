use std::cell::RefCell;
use tiny_skia::{
    Color, FillRule, GradientStop, Mask, Paint, Path, PathBuilder, Pixmap, Point, RadialGradient, SpreadMode, Transform,
};

type MaskKey = (u32, u32, u32, u32, u32, u32, u32);

thread_local! {
    static MASK_CACHE: RefCell<Option<(MaskKey, Mask)>> = const { RefCell::new(None) };
}

pub type Rgb = (u8, u8, u8);

pub struct BackdropSpec {
    pub x: f32,
    pub w: f32,
    pub h: f32,
    pub ear: f32,
    pub rad: f32,
    pub bg: Rgb,
    pub accent: Rgb,
    pub phase: f32,
    pub cursor: Option<(f32, f32)>,
}

pub fn paint_aurora(pm: &mut Pixmap, scale: f32, spec: &BackdropSpec) {
    let key = mask_key(pm, spec);
    MASK_CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_none_or(|(k, _)| *k != key) {
            let Some(m) = build_mask(pm.width(), pm.height(), scale, spec) else { return };
            *slot = Some((key, m));
        }
        if let Some((_, mask)) = slot.as_ref() {
            draw_layers(pm, scale, spec, mask);
        }
    });
}

fn mask_key(pm: &Pixmap, s: &BackdropSpec) -> MaskKey {
    (pm.width(), pm.height(), s.x.to_bits(), s.w.to_bits(), s.h.to_bits(), s.ear.to_bits(), s.rad.to_bits())
}

fn draw_layers(pm: &mut Pixmap, scale: f32, spec: &BackdropSpec, mask: &Mask) {
    let (ax, ay) =
        (spec.x + spec.w * (0.34 + 0.18 * spec.phase.sin()), spec.h * (0.38 + 0.18 * (spec.phase * 0.7).cos()));
    paint_glow(pm, scale, (ax, ay), spec.w * 0.48, (1.4, 0.75), spec.accent, 34, mask);
    let (sx, sy) = spotlight_pos(spec);
    paint_glow(pm, scale, (sx, sy), spec.w * 0.36, (1.0, 1.0), shift_hue(spec.accent), 28, mask);
}

fn spotlight_pos(spec: &BackdropSpec) -> (f32, f32) {
    if let Some((cx, cy)) = spec.cursor {
        return (cx.clamp(spec.x + 16.0, spec.x + spec.w - 16.0), cy.clamp(10.0, spec.h - 10.0));
    }
    let sx = spec.x + spec.w * (0.68 - 0.16 * (spec.phase * 0.8).cos());
    let sy = spec.h * (0.6 - 0.18 * (spec.phase * 1.1).sin());
    (sx, sy)
}

#[allow(clippy::too_many_arguments)]
fn paint_glow(
    pm: &mut Pixmap,
    scale: f32,
    (cx, cy): (f32, f32),
    radius: f32,
    stretch: (f32, f32),
    rgb: Rgb,
    alpha: u8,
    mask: &Mask,
) {
    let r = radius * scale;
    let center = Point::from_xy(cx * scale, cy * scale);
    let Some(shader) = glow_shader(center, r, stretch, rgb, alpha) else { return };
    let mut b = PathBuilder::new();
    b.push_circle(center.x, center.y, r * stretch.0.max(stretch.1));
    if let Some(path) = b.finish() {
        let paint = Paint { shader, ..Paint::default() };
        pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), Some(mask));
    }
}

fn glow_shader(
    center: Point,
    r: f32,
    (sx, sy): (f32, f32),
    (red, grn, blu): Rgb,
    a: u8,
) -> Option<tiny_skia::Shader<'static>> {
    let stops = vec![
        GradientStop::new(0.0, Color::from_rgba8(red, grn, blu, a)),
        GradientStop::new(0.45, Color::from_rgba8(red, grn, blu, a / 3)),
        GradientStop::new(1.0, Color::from_rgba8(red, grn, blu, 0)),
    ];
    let ts = Transform::from_translate(center.x, center.y).pre_scale(sx, sy).pre_translate(-center.x, -center.y);
    RadialGradient::new(center, 0.0, center, r, stops, SpreadMode::Pad, ts)
}

fn shift_hue((r, g, b): Rgb) -> Rgb {
    (b.saturating_add(24), r.saturating_add(12), g.saturating_add(28))
}

fn build_mask(pw: u32, ph: u32, scale: f32, s: &BackdropSpec) -> Option<Mask> {
    let mut mask = Mask::new(pw, ph)?;
    let path = notch_path(s.x, 0.0, s.w, s.h, s.ear, s.rad, scale)?;
    mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
    Some(mask)
}

fn notch_path(x: f32, y: f32, w: f32, h: f32, ear: f32, rad: f32, s: f32) -> Option<Path> {
    let (x, y, w, h) = (x * s, y * s, w * s, h * s);
    let (e, r) = ((ear * s).min(w / 4.0), (rad * s).min(h / 2.0));
    let mut b = PathBuilder::new();
    notch_top(&mut b, x, y, w, e);
    b.line_to(x + w - e, y + h - r);
    notch_bottom(&mut b, x + e, y + h, w - e * 2.0, r);
    b.line_to(x + e, y + e);
    b.quad_to(x + e, y, x, y);
    b.close();
    b.finish()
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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_spec() -> BackdropSpec {
        let (x, w, h, ear, rad) = (0.0, 420.0, 148.0, 20.0, 28.0);
        let (bg, accent, phase, cursor) = ((6, 6, 8), (10, 132, 255), 0.5, Some((210.0, 74.0)));
        BackdropSpec { x, w, h, ear, rad, bg, accent, phase, cursor }
    }

    #[test]
    fn aurora_stays_clipped_inside_notch_and_tints_interior() {
        let mut pm = Pixmap::new(840, 296).unwrap();
        paint_aurora(&mut pm, 2.0, &sample_spec());
        assert_eq!(pm.pixel(0, 295).unwrap().alpha(), 0);
        assert!(pm.pixel(420, 148).unwrap().alpha() > 0);
    }
}
