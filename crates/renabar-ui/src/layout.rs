use crate::port::{ActionId, ButtonSpec, Rect, ViewFrame};
use renabar_core::{MediaAction, Mode, PanelSize, State};

pub fn view_frame(state: &State) -> ViewFrame {
    match state.mode {
        Mode::Compact => compact_frame(state),
        Mode::Expanded => expanded_frame(state),
    }
}

pub fn hit_test(frame: &ViewFrame, x: f32, y: f32) -> Option<ActionId> {
    for button in &frame.buttons {
        if button.rect.contains(x, y) {
            return Some(button.id);
        }
    }
    None
}

fn empty_frame(size: PanelSize, mode: Mode) -> ViewFrame {
    ViewFrame { size, mode, ..ViewFrame::default() }
}

fn button(id: ActionId, label: &str, x: f32, y: f32, w: f32, h: f32, accent: bool) -> ButtonSpec {
    ButtonSpec { id, label: label.into(), rect: Rect { x, y, w, h }, accent }
}

fn compact_frame(state: &State) -> ViewFrame {
    let mut frame = empty_frame(PanelSize::COMPACT, Mode::Compact);
    frame.title = compact_title(state);
    frame.playing = state.track.playing;
    frame.buttons.push(button(ActionId::Toggle, "", 0.0, 0.0, 220.0, 48.0, false));
    frame
}

fn compact_title(state: &State) -> String {
    if state.track.playing {
        return format!("{} — {}", state.track.title, state.track.artist);
    }
    if let Some(note) = state.notes.last() {
        return note.title.clone();
    }
    "RenaBar".into()
}

fn expanded_frame(state: &State) -> ViewFrame {
    let mut frame = empty_frame(PanelSize::EXPANDED, Mode::Expanded);
    frame.title = "RenaBar".into();
    frame.track_line = format!("{} — {}", state.track.title, state.track.artist);
    frame.status = state.status.clone();
    frame.playing = state.track.playing;
    fill_note(&mut frame, state);
    frame.buttons = expanded_buttons(state);
    frame
}

fn fill_note(frame: &mut ViewFrame, state: &State) {
    let Some(note) = state.notes.last() else { return };
    frame.note_source = note.source.clone();
    frame.note_title = note.title.clone();
    frame.note_body = note.body.clone();
}

fn expanded_buttons(state: &State) -> Vec<ButtonSpec> {
    let mut items = vec![button(ActionId::Collapse, "×", 320.0, 12.0, 28.0, 28.0, false)];
    items.push(note_action(state));
    items.extend(media_buttons(state.track.playing));
    items.push(button(ActionId::SystemNote, "Notifikasi OS", 214.0, 182.0, 130.0, 34.0, false));
    items
}

fn note_action(state: &State) -> ButtonSpec {
    if state.notes.is_empty() {
        return button(ActionId::DemoNote, "Demo notifikasi", 105.0, 55.0, 150.0, 34.0, true);
    }
    button(ActionId::DismissNote, "×", 316.0, 54.0, 24.0, 24.0, false)
}

fn media_buttons(playing: bool) -> [ButtonSpec; 3] {
    let icon = if playing { "❚❚" } else { "▶" };
    [
        button(ActionId::Media(MediaAction::Previous), "◀◀", 96.0, 124.0, 46.0, 44.0, false),
        button(ActionId::Media(MediaAction::Toggle), icon, 154.0, 124.0, 52.0, 44.0, true),
        button(ActionId::Media(MediaAction::Next), "▶▶", 218.0, 124.0, 46.0, 44.0, false),
    ]
}
