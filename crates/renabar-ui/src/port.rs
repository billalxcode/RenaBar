use renabar_core::{Appearance, CustomWidget, DeviceSnapshot, MediaAction, Mode, PanelSize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UiError {
    #[error("window error: {0}")]
    Window(String),
    #[error("graphics error: {0}")]
    Graphics(String),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActionId {
    Toggle,
    Collapse,
    SelectPage(usize),
    DismissNote,
    Media(MediaAction),
}

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        if x < self.x || y < self.y {
            return false;
        }
        x <= self.x + self.w && y <= self.y + self.h
    }
}

#[derive(Clone, Debug)]
pub struct ButtonSpec {
    pub id: ActionId,
    pub label: String,
    pub rect: Rect,
    pub accent: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ViewFrame {
    pub size: PanelSize,
    pub mode: Mode,
    pub appearance: Appearance,
    pub title: String,
    pub note_source: String,
    pub note_title: String,
    pub note_body: String,
    pub track_title: String,
    pub track_artist: String,
    pub track_line: String,
    pub status: String,
    pub playing: bool,
    pub duration_secs: Option<u32>,
    pub elapsed_secs: Option<u32>,
    pub artwork: Option<Vec<u8>>,
    pub morph: f32,
    pub eq_phase: f32,
    pub marquee_phase: f32,
    pub page: usize,
    pub page_count: usize,
    pub prev_page: usize,
    pub swipe_progress: f32,
    pub swipe_dir: f32,
    pub bg_phase: f32,
    pub cursor: Option<(f32, f32)>,
    pub telemetry: DeviceSnapshot,
    pub custom_widgets: Vec<CustomWidget>,
    pub buttons: Vec<ButtonSpec>,
}

impl ViewFrame {
    pub fn has_note(&self) -> bool {
        !self.note_title.is_empty() || !self.note_body.is_empty()
    }
}

pub trait WindowPort {
    fn set_size(&self, size: PanelSize);
    fn request_redraw(&self);
}

pub trait Painter {
    fn paint(&mut self, frame: &ViewFrame) -> Result<(), UiError>;
}
