//! Visual tokens distilled from the RenaBar reference board.

pub const CARD_W: f32 = 400.0;
pub const CARD_H: f32 = 200.0;
pub const CARD_R: f32 = 38.0;
pub const SHADOW_M: f32 = 26.0;

pub const COMPACT_W: f32 = 256.0;
pub const COMPACT_H: f32 = 36.0;
pub const COMPACT_R: f32 = 14.0;
pub const COMPACT_EAR: f32 = 18.0;
pub const COMPACT_PAD_X: f32 = 28.0;
pub const COMPACT_IND_X: f32 = 30.0;
pub const COMPACT_TEXT_IND_X: f32 = 44.0;
pub const COMPACT_CHEVRON_W: f32 = 10.0;
pub const COMPACT_TEXT_GAP: f32 = 4.0;

pub const EXP_W: f32 = 420.0;
pub const EXP_H: f32 = 148.0;
pub const EXP_R: f32 = 28.0;
pub const EXP_EAR: f32 = 20.0;
pub const EXP_PAD_X: f32 = 30.0;
pub const EXP_PAD_Y: f32 = 14.0;
pub const EXP_GAP: f32 = 12.0;
pub const TILE_SIZE: f32 = 54.0;
pub const HEADER_TEXT_X: f32 = EXP_PAD_X + TILE_SIZE + 12.0;
pub const CHROME_BTN: f32 = 28.0;
pub const MID_Y: f32 = 78.0;
pub const ART_SIZE: f32 = 104.0;
pub const MEDIA_COL_X: f32 = EXP_PAD_X + ART_SIZE + 16.0;
pub const MEDIA_SM: f32 = 36.0;
pub const MEDIA_LG: f32 = 40.0;
pub const ROW_CY: f32 = 102.0;

pub type Rgb = (u8, u8, u8);
pub type Rgba = (u8, u8, u8, u8);

#[derive(Clone, Copy)]
pub struct ThemePalette {
    pub bg: Rgb,
    pub surface: Rgb,
    pub surface_2: Rgb,
    pub border: Rgb,
    pub ink: Rgb,
    pub sub: Rgb,
    pub accent: Rgb,
    pub ok: Rgb,
}

impl ThemePalette {
    pub fn for_appearance(app: renabar_core::Appearance) -> Self {
        match app {
            renabar_core::Appearance::Dark => Self::dark(),
            renabar_core::Appearance::Light => Self::light(),
        }
    }

    pub const fn dark() -> Self {
        Self {
            bg: (6, 6, 8),
            surface: PANEL,
            surface_2: PANEL_2,
            border: TRACK,
            ink: INK,
            sub: SUB,
            accent: BLUE,
            ok: GREEN,
        }
    }

    pub const fn light() -> Self {
        Self {
            bg: (245, 245, 247),
            surface: (229, 229, 234),
            surface_2: (212, 212, 218),
            border: (199, 199, 204),
            ink: (28, 28, 30),
            sub: (88, 88, 96),
            accent: (0, 108, 224),
            ok: (28, 150, 62),
        }
    }
}

pub const BLACK: Rgb = (0, 0, 0);
pub const INK: Rgb = (255, 255, 255);
pub const SUB: Rgb = (152, 152, 160);
pub const FAINT: Rgb = (128, 128, 138);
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
