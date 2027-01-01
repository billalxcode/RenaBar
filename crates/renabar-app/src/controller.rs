use renabar_core::{Intent, MediaAction, Msg, Note, State};
use renabar_media::MediaGateway;
use renabar_notify::{Notification, Notifier};
use renabar_ui::ActionId;

pub struct Controller {
    state: State,
    media: Box<dyn MediaGateway>,
    notifier: Box<dyn Notifier>,
}

impl Controller {
    pub fn new(media: Box<dyn MediaGateway>, notifier: Box<dyn Notifier>) -> Self {
        Self { state: State::default(), media, notifier }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn handle(&mut self, action: ActionId) {
        let intent = self.state.update(map_action(action));
        self.execute(intent);
    }

    fn execute(&mut self, intent: Intent) {
        match intent {
            Intent::None => {}
            Intent::Media(action) => self.run_media(action),
            Intent::PollTrack => self.run_poll(),
            Intent::SystemNote(note) => self.run_notify(note),
        }
    }

    fn run_media(&mut self, action: MediaAction) {
        let result = self.media.control(action).unwrap_or_else(|e| e.to_string());
        let _ = self.state.update(Msg::MediaResult(result));
    }

    fn run_poll(&mut self) {
        let Some(track) = self.media.poll() else {
            return;
        };
        let _ = self.state.update(Msg::TrackResult(track));
    }

    fn run_notify(&mut self, note: Note) {
        let notification = Notification { title: note.title, body: note.body };
        let result = self.notify_result(&notification);
        let _ = self.state.update(Msg::SystemNoteResult(result));
    }

    fn notify_result(&self, note: &Notification) -> String {
        match self.notifier.notify(note) {
            Ok(()) => "Notifikasi OS terkirim".to_string(),
            Err(e) => format!("Notifikasi OS: {e}"),
        }
    }
}

pub fn map_action(action: ActionId) -> Msg {
    match action {
        ActionId::Toggle => Msg::Toggle,
        ActionId::Collapse => Msg::Collapse,
        ActionId::DemoNote => Msg::DemoNote,
        ActionId::DismissNote => Msg::DismissNote,
        ActionId::Media(action) => Msg::Media(action),
        ActionId::SystemNote => Msg::SystemNote,
    }
}
