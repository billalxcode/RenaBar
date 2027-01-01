use crate::model::{Appearance, CustomWidget, DeviceSnapshot, Intent, MediaAction, Mode, Msg, Note, PanelSize, Track};

pub struct State {
    pub mode: Mode,
    pub appearance: Appearance,
    pub page: usize,
    pub page_count: usize,
    pub notes: Vec<Note>,
    pub track: Track,
    pub telemetry: DeviceSnapshot,
    pub custom_widgets: Vec<CustomWidget>,
    pub status: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mode: Mode::Compact,
            appearance: Appearance::Dark,
            page: 0,
            page_count: 5,
            notes: Vec::new(),
            track: Track::idle(),
            telemetry: DeviceSnapshot::default(),
            custom_widgets: Vec::new(),
            status: "Ready".into(),
        }
    }
}

impl State {
    pub fn size(&self) -> PanelSize {
        match self.mode {
            Mode::Compact => PanelSize::COMPACT,
            Mode::Expanded => PanelSize::EXPANDED,
        }
    }

    pub fn update(&mut self, msg: Msg) -> Intent {
        match msg {
            Msg::Toggle => self.on_toggle(),
            Msg::Collapse => self.on_collapse(),
            Msg::PushNote(note) => self.on_push_note(note),
            Msg::PushWidget(widget) => self.on_push_widget(widget),
            Msg::DismissNote => self.on_dismiss_note(),
            other => self.update_rest(other),
        }
    }

    fn update_rest(&mut self, msg: Msg) -> Intent {
        match msg {
            Msg::NextPage => self.on_page(if self.page + 1 < self.page_count { self.page + 1 } else { 0 }),
            Msg::PrevPage => self.on_page(self.prev_page_idx()),
            Msg::SelectPage(idx) => self.on_page(idx),
            Msg::Media(action) => self.on_media(action),
            Msg::MediaResult(text) => self.on_media_result(text),
            Msg::TrackResult(track) => self.on_track_result(track),
            Msg::TelemetryResult(snap) => self.on_telemetry(snap),
            Msg::AppearanceChanged(app) => self.on_appearance(app),
            _ => Intent::None,
        }
    }

    fn prev_page_idx(&self) -> usize {
        if self.page > 0 { self.page - 1 } else { self.page_count.saturating_sub(1) }
    }

    fn on_page(&mut self, idx: usize) -> Intent {
        if idx < self.page_count {
            self.page = idx;
        }
        Intent::None
    }

    fn on_toggle(&mut self) -> Intent {
        self.mode = match self.mode {
            Mode::Compact => Mode::Expanded,
            Mode::Expanded => Mode::Compact,
        };
        if self.mode == Mode::Expanded {
            return Intent::PollTrack;
        }
        Intent::None
    }

    fn on_collapse(&mut self) -> Intent {
        self.mode = Mode::Compact;
        Intent::None
    }

    fn on_push_note(&mut self, note: Note) -> Intent {
        self.status = note.title.clone();
        self.notes.push(note);
        self.mode = Mode::Expanded;
        Intent::None
    }

    fn on_push_widget(&mut self, widget: CustomWidget) -> Intent {
        let idx = self.upsert_widget(widget);
        self.page_count = 5 + self.custom_widgets.len();
        self.page = 5 + idx;
        self.mode = Mode::Expanded;
        Intent::None
    }

    fn upsert_widget(&mut self, widget: CustomWidget) -> usize {
        if let Some(i) = self.custom_widgets.iter().position(|w| w.kind == widget.kind && w.title == widget.title) {
            self.custom_widgets[i] = widget;
            return i;
        }
        self.custom_widgets.push(widget);
        self.custom_widgets.len() - 1
    }

    fn on_dismiss_note(&mut self) -> Intent {
        if self.notes.is_empty() {
            return self.on_status("No notifications");
        }
        self.notes.pop();
        self.on_status("Notification dismissed")
    }

    fn on_media(&mut self, action: MediaAction) -> Intent {
        self.status = "Sending media command...".into();
        Intent::Media(action)
    }

    fn on_media_result(&mut self, text: String) -> Intent {
        let _ = self.on_status(text);
        Intent::PollTrack
    }

    fn on_track_result(&mut self, track: Track) -> Intent {
        self.track = track;
        Intent::None
    }

    fn on_telemetry(&mut self, snap: DeviceSnapshot) -> Intent {
        self.telemetry = snap;
        Intent::None
    }

    fn on_appearance(&mut self, app: Appearance) -> Intent {
        self.appearance = app;
        Intent::None
    }

    fn on_status(&mut self, text: impl Into<String>) -> Intent {
        self.status = text.into();
        Intent::None
    }
}
