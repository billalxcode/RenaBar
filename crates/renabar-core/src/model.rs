#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Appearance {
    #[default]
    Dark,
    Light,
}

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

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub duration_secs: Option<u32>,
    pub elapsed_secs: Option<u32>,
    pub artwork: Option<Vec<u8>>,
}

impl Track {
    pub fn idle() -> Self {
        Self {
            title: "Nothing playing".into(),
            artist: "No active player".into(),
            playing: false,
            duration_secs: None,
            elapsed_secs: None,
            artwork: None,
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SystemStats {
    pub battery_pct: Option<u8>,
    pub cpu_pct: u8,
    pub mem_pct: u8,
    pub disk_pct: u8,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BtDevice {
    pub name: String,
    pub battery_pct: Option<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgendaItem {
    pub title: String,
    pub time: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DeviceSnapshot {
    pub stats: SystemStats,
    pub wifi: Option<String>,
    pub bluetooth: Vec<BtDevice>,
    pub agenda: Vec<AgendaItem>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CustomWidget {
    pub kind: String,
    pub title: String,
    pub value: String,
    pub subtitle: String,
    pub progress: Option<u8>,
    pub bars: Vec<u8>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Msg {
    Toggle,
    Collapse,
    NextPage,
    PrevPage,
    SelectPage(usize),
    PushNote(Note),
    PushWidget(CustomWidget),
    DismissNote,
    Media(MediaAction),
    MediaResult(String),
    TrackResult(Track),
    TelemetryResult(DeviceSnapshot),
    AppearanceChanged(Appearance),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Intent {
    None,
    Media(MediaAction),
    PollTrack,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PanelSize {
    pub width: u32,
    pub height: u32,
}

impl PanelSize {
    pub const COMPACT: Self = Self { width: 220, height: 36 };
    pub const EXPANDED: Self = Self { width: 400, height: 148 };
}
