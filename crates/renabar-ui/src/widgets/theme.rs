//! Visual tokens distilled from the RenaBar reference board.

pub const CARD_W: f32 = 400.0;
pub const CARD_H: f32 = 200.0;
pub const CARD_R: f32 = 38.0;
pub const SHADOW_M: f32 = 26.0;

pub type Rgb = (u8, u8, u8);
pub type Rgba = (u8, u8, u8, u8);

pub const BLACK: Rgb = (0, 0, 0);
pub const INK: Rgb = (255, 255, 255);
pub const SUB: Rgb = (152, 152, 160);
pub const FAINT: Rgb = (108, 108, 118);
pub const PANEL: Rgb = (28, 28, 32);
pub const PANEL_2: Rgb = (44, 44, 50);
pub const TRACK: Rgb = (58, 58, 66);

pub const GREEN: Rgb = (48, 209, 88);
pub const RED: Rgb = (255, 69, 58);
pub const YELLOW: Rgb = (255, 214, 10);
pub const BLUE: Rgb = (10, 132, 255);
pub const BLUE_2: Rgb = (64, 156, 255);
pub const PURPLE: Rgb = (191, 90, 242);
pub const TEAL: Rgb = (100, 210, 255);
pub const ORANGE: Rgb = (255, 159, 10);
pub const PINK: Rgb = (255, 55, 95);
pub const MINT: Rgb = (99, 230, 190);

pub const SHEET_BG: Rgb = (214, 214, 218);

pub fn rgba(c: Rgb, a: u8) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(c.0, c.1, c.2, a)
}

pub fn solid(c: Rgb) -> tiny_skia::Color {
    tiny_skia::Color::from_rgba8(c.0, c.1, c.2, 255)
}
