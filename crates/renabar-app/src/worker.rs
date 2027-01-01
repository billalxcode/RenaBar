use crate::wiring::Ports;
use renabar_core::{Intent, MediaAction, Msg, Note, Track};
use renabar_media::MediaGateway;
use renabar_notify::{Notification, Notifier};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;
use tao::event_loop::EventLoopProxy;

const POLL_INTERVAL: Duration = Duration::from_secs(2);

pub struct WorkerHandle {
    tx: mpsc::Sender<Intent>,
}

impl WorkerHandle {
    pub fn spawn(ports: Ports, proxy: EventLoopProxy<Msg>) -> Self {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || run_worker(rx, ports.media, ports.notifier, proxy));
        Self { tx }
    }

    pub fn send(&self, intent: Intent) {
        if intent != Intent::None {
            let _ = self.tx.send(intent);
        }
    }
}

fn run_worker(
    rx: mpsc::Receiver<Intent>,
    media: Box<dyn MediaGateway>,
    notifier: Box<dyn Notifier>,
    proxy: EventLoopProxy<Msg>,
) {
    let mut last = Track::idle();
    poll_if_changed(&*media, &proxy, &mut last);
    loop {
        match rx.recv_timeout(POLL_INTERVAL) {
            Ok(intent) => handle_intent(intent, &*media, &*notifier, &proxy, &mut last),
            Err(RecvTimeoutError::Timeout) => poll_if_changed(&*media, &proxy, &mut last),
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn handle_intent(
    intent: Intent,
    media: &dyn MediaGateway,
    notifier: &dyn Notifier,
    proxy: &EventLoopProxy<Msg>,
    last: &mut Track,
) {
    if let Some(msg) = execute_intent(intent, media, notifier, last) {
        let _ = proxy.send_event(msg);
    }
}

fn poll_if_changed(media: &dyn MediaGateway, proxy: &EventLoopProxy<Msg>, last: &mut Track) {
    let current = media.poll().unwrap_or_else(Track::idle);
    if current != *last {
        *last = current.clone();
        let _ = proxy.send_event(Msg::TrackResult(current));
    }
}

fn execute_intent(intent: Intent, media: &dyn MediaGateway, notifier: &dyn Notifier, last: &mut Track) -> Option<Msg> {
    match intent {
        Intent::None => None,
        Intent::Media(action) => Some(run_media(media, action)),
        Intent::PollTrack => poll_track(media, last),
        Intent::SystemNote(note) => Some(run_notify(notifier, note)),
    }
}

fn poll_track(media: &dyn MediaGateway, last: &mut Track) -> Option<Msg> {
    let current = media.poll().unwrap_or_else(Track::idle);
    *last = current.clone();
    Some(Msg::TrackResult(current))
}

fn run_media(media: &dyn MediaGateway, action: MediaAction) -> Msg {
    let result = media.control(action).unwrap_or_else(|e| e.to_string());
    Msg::MediaResult(result)
}

fn run_notify(notifier: &dyn Notifier, note: Note) -> Msg {
    let notification = Notification { title: note.title, body: note.body };
    let text = match notifier.notify(&notification) {
        Ok(()) => "Notifikasi OS terkirim".to_string(),
        Err(e) => format!("Notifikasi OS: {e}"),
    };
    Msg::SystemNoteResult(text)
}
