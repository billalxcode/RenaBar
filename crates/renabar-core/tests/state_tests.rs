use renabar_core::{Intent, MediaAction, Mode, Msg, Note, PanelSize, State, Track};

#[test]
fn toggle_expands_and_requests_track() {
    let mut state = State::default();
    assert_eq!(state.size(), PanelSize::COMPACT);
    assert_eq!(state.update(Msg::Toggle), Intent::PollTrack);
    assert_eq!(state.mode, Mode::Expanded);
    assert_eq!(state.size(), PanelSize::EXPANDED);
}

#[test]
fn collapse_returns_to_compact() {
    let mut state = State::default();
    let _ = state.update(Msg::Toggle);
    assert_eq!(state.update(Msg::Collapse), Intent::None);
    assert_eq!(state.mode, Mode::Compact);
}

#[test]
fn demo_note_is_queued_and_posts_system_note() {
    let mut state = State::default();
    let intent = state.update(Msg::DemoNote);
    assert_eq!(intent, Intent::SystemNote(Note::demo()));
    assert_eq!(state.notes.len(), 1);
    assert_eq!(state.mode, Mode::Expanded);
}

#[test]
fn push_note_queues_and_expands_without_system_intent() {
    let mut state = State::default();
    let note = Note { title: "Slack".into(), body: "New message".into(), source: "Slack".into() };
    assert_eq!(state.update(Msg::PushNote(note.clone())), Intent::None);
    assert_eq!(state.notes, vec![note]);
    assert_eq!(state.mode, Mode::Expanded);
}

#[test]
fn dismiss_note_guards_empty_queue() {
    let mut state = State::default();
    assert_eq!(state.update(Msg::DismissNote), Intent::None);
    assert_eq!(state.status, "No notifications");
    let _ = state.update(Msg::DemoNote);
    let _ = state.update(Msg::DismissNote);
    assert!(state.notes.is_empty());
}

#[test]
fn media_intent_flows_to_result_and_track() {
    let mut state = State::default();
    assert_eq!(state.update(Msg::Media(MediaAction::Toggle)), Intent::Media(MediaAction::Toggle));
    assert_eq!(state.update(Msg::MediaResult("Spotify: playpause".into())), Intent::PollTrack);
    let track = Track { title: "Song".into(), artist: "Artist".into(), playing: true };
    assert_eq!(state.update(Msg::TrackResult(track.clone())), Intent::None);
    assert_eq!(state.track, track);
}
