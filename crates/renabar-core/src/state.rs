use crate::model::{Intent, MediaAction, Mode, Msg, Note, PanelSize, Track};

pub struct State {
    pub mode: Mode,
    pub notes: Vec<Note>,
    pub track: Track,
    pub status: String,
}

impl Default for State {
    fn default() -> Self {
        Self { mode: Mode::Compact, notes: Vec::new(), track: Track::idle(), status: "Click the pill to expand".into() }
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
            Msg::DemoNote => self.on_demo_note(),
            Msg::PushNote(note) => self.on_push_note(note),
            Msg::DismissNote => self.on_dismiss_note(),
            other => self.update_rest(other),
        }
    }

    fn update_rest(&mut self, msg: Msg) -> Intent {
        match msg {
            Msg::Media(action) => self.on_media(action),
            Msg::MediaResult(text) => self.on_media_result(text),
            Msg::TrackResult(track) => self.on_track_result(track),
            Msg::SystemNote => Intent::SystemNote(Note::system()),
            Msg::SystemNoteResult(text) => self.on_status(text),
            _ => Intent::None,
        }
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

    fn on_demo_note(&mut self) -> Intent {
        let note = Note::demo();
        let _ = self.on_push_note(note.clone());
        Intent::SystemNote(note)
    }

    fn on_push_note(&mut self, note: Note) -> Intent {
        self.status = note.title.clone();
        self.notes.push(note);
        self.mode = Mode::Expanded;
        Intent::None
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

    fn on_status(&mut self, text: impl Into<String>) -> Intent {
        self.status = text.into();
        Intent::None
    }
}
