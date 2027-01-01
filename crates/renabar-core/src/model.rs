#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Mode {
    #[default]
    Compact,
    Expanded,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MediaAction {
    Toggle,
    Next,
    Previous,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Note {
    pub title: String,
    pub body: String,
    pub source: String,
}

impl Note {
    pub fn demo() -> Self {
        Self {
            title: "Build selesai".into(),
            body: "RenaBar siap menampilkan notifikasi & quick action".into(),
            source: "renabar".into(),
        }
    }

    pub fn system() -> Self {
        Self {
            title: "Halo dari RenaBar".into(),
            body: "Notifikasi sistem dikirim dari quick action".into(),
            source: "renabar".into(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
}

impl Track {
    pub fn idle() -> Self {
        Self { title: "Nothing playing".into(), artist: "No active player".into(), playing: false }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Msg {
    Toggle,
    Collapse,
    DemoNote,
    PushNote(Note),
    DismissNote,
    Media(MediaAction),
    MediaResult(String),
    TrackResult(Track),
    SystemNote,
    SystemNoteResult(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Intent {
    None,
    Media(MediaAction),
    PollTrack,
    SystemNote(Note),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PanelSize {
    pub width: u32,
    pub height: u32,
}

impl PanelSize {
    pub const COMPACT: Self = Self { width: 220, height: 36 };
    pub const EXPANDED: Self = Self { width: 400, height: 200 };
}
