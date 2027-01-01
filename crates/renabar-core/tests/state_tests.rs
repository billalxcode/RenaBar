use renabar_core::{CustomWidget, Intent, MediaAction, Mode, Msg, Note, PanelSize, State, Track};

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
    let note = Note { title: "Mail".into(), body: "Ping".into(), source: "Mail".into() };
    let _ = state.update(Msg::PushNote(note));
    let _ = state.update(Msg::DismissNote);
    assert!(state.notes.is_empty());
}

#[test]
fn page_navigation_respects_bounds() {
    let mut state = State::default();
    assert_eq!(state.update(Msg::PrevPage), Intent::None);
    assert_eq!(state.page, 0);
    let _ = state.update(Msg::NextPage);
    assert_eq!(state.page, 1);
    let _ = state.update(Msg::SelectPage(4));
    let _ = state.update(Msg::NextPage);
    assert_eq!(state.page, 4);
    let _ = state.update(Msg::SelectPage(0));
    assert_eq!(state.page, 0);
}

fn sample_widget(val: &str) -> CustomWidget {
    CustomWidget {
        kind: "washer".into(),
        title: "Build".into(),
        value: val.into(),
        subtitle: "ok".into(),
        progress: Some(75),
        bars: vec![],
    }
}

#[test]
fn push_widget_adds_and_updates_dynamic_page() {
    let mut state = State::default();
    assert_eq!(state.update(Msg::PushWidget(sample_widget("75%"))), Intent::None);
    assert_eq!((state.page_count, state.page, state.mode), (6, 5, Mode::Expanded));
    let _ = state.update(Msg::PushWidget(sample_widget("100%")));
    assert_eq!(state.page_count, 6);
    assert_eq!(state.custom_widgets[0].value, "100%");
}

#[test]
fn media_intent_flows_to_result_and_track() {
    let mut state = State::default();
    assert_eq!(state.update(Msg::Media(MediaAction::Toggle)), Intent::Media(MediaAction::Toggle));
    assert_eq!(state.update(Msg::MediaResult("Spotify: playpause".into())), Intent::PollTrack);
    let track = Track { title: "Song".into(), artist: "Artist".into(), playing: true, ..Track::idle() };
    assert_eq!(state.update(Msg::TrackResult(track.clone())), Intent::None);
    assert_eq!(state.track, track);
}
