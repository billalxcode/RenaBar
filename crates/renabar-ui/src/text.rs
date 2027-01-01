use cosmic_text::{Attrs, Buffer, Color as CtColor, Family, FontSystem, Metrics, Shaping, SwashCache, Weight};
use tiny_skia::Pixmap;

pub struct TextRenderer {
    fonts: FontSystem,
    cache: SwashCache,
}

impl Default for TextRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl TextRenderer {
    pub fn new() -> Self {
        Self { fonts: FontSystem::new(), cache: SwashCache::new() }
    }

    pub fn line(&mut self, target: &mut Pixmap, text: &str, at: (f32, f32), size: f32, rgb: (u8, u8, u8)) {
        self.line_weight(target, text, at, size, rgb, Weight::NORMAL);
    }

    pub fn line_weight(
        &mut self,
        target: &mut Pixmap,
        text: &str,
        at: (f32, f32),
        size: f32,
        rgb: (u8, u8, u8),
        weight: Weight,
    ) {
        let mut buffer = self.buffer(text, size, weight);
        let color = CtColor::rgb(rgb.0, rgb.1, rgb.2);
        buffer.draw(&mut self.fonts, &mut self.cache, color, |px, py, _w, _h, c| {
            blend_pixel(target, at.0 as i32 + px, at.1 as i32 + py, c);
        });
    }

    pub fn measure(&mut self, text: &str, size: f32) -> f32 {
        self.measure_weight(text, size, Weight::NORMAL)
    }

    pub fn measure_weight(&mut self, text: &str, size: f32, weight: Weight) -> f32 {
        let mut buffer = self.buffer(text, size, weight);
        buffer.shape_until_scroll(&mut self.fonts, false);
        buffer.layout_runs().map(|run| run.line_w).fold(0.0, f32::max)
    }

    pub fn line_clipped(
        &mut self,
        target: &mut Pixmap,
        text: &str,
        at: (f32, f32),
        size: f32,
        rgb: (u8, u8, u8),
        max_width: f32,
    ) {
        let fitted = self.fit(text, size, max_width);
        self.line(target, &fitted, at, size, rgb);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn line_window(
        &mut self,
        target: &mut Pixmap,
        text: &str,
        at: (f32, f32),
        size: f32,
        rgb: (u8, u8, u8),
        max_width: f32,
        offset_x: f32,
    ) {
        let mut buffer = self.buffer(text, size, Weight::NORMAL);
        let color = CtColor::rgb(rgb.0, rgb.1, rgb.2);
        let (min_x, max_x) = (at.0 as i32, (at.0 + max_width) as i32);
        let draw_x = (at.0 - offset_x) as i32;
        buffer.draw(&mut self.fonts, &mut self.cache, color, |px, py, _w, _h, c| {
            let x = draw_x + px;
            if x >= min_x && x < max_x {
                blend_pixel(target, x, at.1 as i32 + py, c);
            }
        });
    }

    fn fit(&mut self, text: &str, size: f32, max_width: f32) -> String {
        if self.measure(text, size) <= max_width {
            return text.to_string();
        }
        let mut end = text.len();
        while end > 0 {
            end = prev_char_boundary(text, end);
            if self.fits_prefix(text, end, size, max_width) {
                return format!("{}…", &text[..end]);
            }
        }
        "…".to_string()
    }

    fn fits_prefix(&mut self, text: &str, end: usize, size: f32, max_width: f32) -> bool {
        let candidate = format!("{}…", &text[..end]);
        self.measure(&candidate, size) <= max_width
    }

    fn buffer(&mut self, text: &str, size: f32, weight: Weight) -> Buffer {
        let metrics = Metrics::new(size, size * 1.35);
        let mut buffer = Buffer::new(&mut self.fonts, metrics);
        buffer.set_size(Some(4096.0), Some(size * 1.6));
        let attrs = Attrs::new().family(Family::SansSerif).weight(weight);
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
        buffer
    }
}

fn prev_char_boundary(text: &str, end: usize) -> usize {
    let mut i = end.saturating_sub(1);
    while i > 0 && !text.is_char_boundary(i) {
        i -= 1;
    }
    i
}

fn blend_pixel(pixmap: &mut Pixmap, x: i32, y: i32, color: CtColor) {
    if x < 0 || y < 0 {
        return;
    }
    let (w, h) = (pixmap.width() as i32, pixmap.height() as i32);
    if x >= w || y >= h {
        return;
    }
    let idx = ((y as u32 * pixmap.width() + x as u32) * 4) as usize;
    let data = pixmap.data_mut();
    source_over(&mut data[idx..idx + 4], color);
}

fn source_over(dst: &mut [u8], src: CtColor) {
    let sa = src.a() as u32;
    let inv = 255 - sa;
    dst[0] = ((src.r() as u32 * sa + dst[0] as u32 * inv) / 255) as u8;
    dst[1] = ((src.g() as u32 * sa + dst[1] as u32 * inv) / 255) as u8;
    dst[2] = ((src.b() as u32 * sa + dst[2] as u32 * inv) / 255) as u8;
    dst[3] = (sa + dst[3] as u32 * inv / 255) as u8;
}
