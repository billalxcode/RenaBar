use crate::port::{ActionId, ButtonSpec, Rect, ViewFrame};
use crate::widgets::math::{dot_center_x, right_edge};
use crate::widgets::theme::*;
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
    frame.morph = 0.0;
    frame.appearance = state.appearance;
    frame.title = compact_title(state);
    frame.playing = state.track.playing;
    frame.buttons.push(button(ActionId::Toggle, "", 0.0, 0.0, COMPACT_W, COMPACT_H, false));
    frame
}

fn compact_title(state: &State) -> String {
    if state.track.playing {
        return format!("{}, {}", state.track.title, state.track.artist);
    }
    if let Some(note) = state.notes.last() {
        return note.title.clone();
    }
    "RenaBar".into()
}

fn expanded_frame(state: &State) -> ViewFrame {
    let mut frame = empty_frame(PanelSize::EXPANDED, Mode::Expanded);
    frame.morph = 1.0;
    frame.appearance = state.appearance;
    frame.title = "RenaBar".into();
    frame.status = state.status.clone();
    fill_carousel(&mut frame, state);
    fill_track(&mut frame, state);
    fill_note(&mut frame, state);
    frame.buttons = expanded_buttons(state);
    frame
}

fn fill_carousel(frame: &mut ViewFrame, state: &State) {
    frame.page = state.page;
    frame.page_count = state.page_count;
    frame.prev_page = state.page;
    frame.swipe_progress = 1.0;
    frame.telemetry = state.telemetry.clone();
    frame.custom_widgets = state.custom_widgets.clone();
}

fn fill_track(frame: &mut ViewFrame, state: &State) {
    frame.track_title = state.track.title.clone();
    frame.track_artist = state.track.artist.clone();
    frame.track_line = format!("{}, {}", state.track.title, state.track.artist);
    frame.playing = state.track.playing;
    frame.duration_secs = state.track.duration_secs;
    frame.elapsed_secs = state.track.elapsed_secs;
    frame.artwork = state.track.artwork.clone();
}

fn fill_note(frame: &mut ViewFrame, state: &State) {
    let Some(note) = state.notes.last() else { return };
    frame.note_source = note.source.clone();
    frame.note_title = note.title.clone();
    frame.note_body = note.body.clone();
}

fn expanded_buttons(state: &State) -> Vec<ButtonSpec> {
    let collapse_x = EXP_W - EXP_PAD_X - CHROME_BTN;
    let mut items = vec![button(ActionId::Collapse, "×", collapse_x, EXP_PAD_Y, CHROME_BTN, CHROME_BTN, false)];
    if state.page == 0 {
        items.extend(media_buttons(state.track.playing));
    } else if state.page == 1 && !state.notes.is_empty() {
        items.push(dismiss_button());
    }
    items.extend(dot_buttons(state.page_count));
    items
}

fn dot_buttons(count: usize) -> Vec<ButtonSpec> {
    let y = EXP_H - 19.0;
    (0..count)
        .map(|i| {
            let cx = dot_center_x(EXP_W / 2.0, count, i, 12.0);
            button(ActionId::SelectPage(i), "", cx - 7.0, y, 14.0, 14.0, false)
        })
        .collect()
}

pub(crate) fn dismiss_button() -> ButtonSpec {
    let collapse_x = EXP_W - EXP_PAD_X - CHROME_BTN;
    let dismiss_x = collapse_x - 8.0 - CHROME_BTN;
    button(ActionId::DismissNote, "×", dismiss_x, EXP_PAD_Y, CHROME_BTN, CHROME_BTN, false)
}

pub(crate) fn media_buttons(playing: bool) -> [ButtonSpec; 3] {
    let center_x = (MEDIA_COL_X + right_edge(EXP_W, EXP_PAD_X)) / 2.0;
    let tog_x = center_x - MEDIA_LG / 2.0;
    let prev_x = tog_x - 14.0 - MEDIA_SM;
    let next_x = tog_x + MEDIA_LG + 14.0;
    let (sm_y, lg_y) = (ROW_CY - MEDIA_SM / 2.0, ROW_CY - MEDIA_LG / 2.0);
    let icon = if playing { "❚❚" } else { "▶" };
    [
        button(ActionId::Media(MediaAction::Previous), "◀◀", prev_x, sm_y, MEDIA_SM, MEDIA_SM, false),
        button(ActionId::Media(MediaAction::Toggle), icon, tog_x, lg_y, MEDIA_LG, MEDIA_LG, true),
        button(ActionId::Media(MediaAction::Next), "▶▶", next_x, sm_y, MEDIA_SM, MEDIA_SM, false),
    ]
}
