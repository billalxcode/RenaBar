use super::super::canvas::Canvas;
use super::super::components::*;
use super::super::icons;
use super::super::theme::*;
use super::common::*;

pub fn voice(c: &mut Canvas) {
    card_surface(c);
    voice_wave(c);
    voice_text(c);
    voice_actions(c);
}

fn voice_wave(c: &mut Canvas) {
    let hs = [10.0, 18.0, 24.0, 16.0, 22.0];
    for (i, h) in hs.iter().enumerate() {
        c.rrect(352.0 + i as f32 * 9.0, 52.0 - h / 2.0, 5.0, *h, 2.5, BLUE_2);
    }
}

fn voice_text(c: &mut Canvas) {
    c.text_fit("Okay, so you just have to walk straight", X0, 84.0, 19.0, INK, 356.0);
    c.text_fit("and turn left. The washroom is|", X0, 112.0, 19.0, INK, 356.0);
}

fn voice_actions(c: &mut Canvas) {
    dark_button(c, X0, 168.0, 128.0, "Please repeat");
    dark_button(c, 184.0, 168.0, 152.0, "Got it. Thanks!");
    c.circle(378.0, 186.0, 19.0, ORANGE);
    icons::stop_square(c, 378.0, 186.0, 18.0, INK);
}

fn dark_button(c: &mut Canvas, x: f32, y: f32, w: f32, label: &str) {
    pill(c, x, y, w, 36.0, PANEL);
    c.text_c(label, x + w / 2.0, y + 11.0, 13.0, INK);
}

pub fn uv(c: &mut Canvas) {
    card_surface(c);
    uv_head(c);
    uv_chart(c);
    uv_axis(c);
}

fn uv_head(c: &mut Canvas) {
    c.text_b("UV High", X0, 46.0, 20.0, INK);
    c.text_rb("32°C", 360.0, 46.0, 20.0, INK);
    icons::sun(c, 388.0, 54.0, 22.0, INK);
}

fn uv_chart(c: &mut Canvas) {
    let vals = [0.3, 0.34, 0.28, 0.4, 0.46, 0.55, 0.7, 0.85, 1.0, 0.92, 0.78, 0.88, 0.95, 0.82, 0.7, 0.55, 0.4, 0.3];
    let cols = uv_colors();
    bar_chart(c, 52.0, 82.0, 348.0, 104.0, &vals, &cols);
}

fn uv_colors() -> Vec<Rgb> {
    let mut cols = Vec::new();
    cols.extend(std::iter::repeat_n((44, 52, 66), 4));
    cols.extend([TEAL, GREEN, YELLOW, ORANGE, RED]);
    cols.extend(std::iter::repeat_n(PURPLE, 6));
    cols.extend([(44, 52, 66), (44, 52, 66), (44, 52, 66)]);
    cols
}

fn uv_axis(c: &mut Canvas) {
    c.text("9AM", 118.0, 192.0, 11.0, SUB);
    c.text_c("12PM", 226.0, 192.0, 11.0, SUB);
    c.text("3PM", 300.0, 192.0, 11.0, SUB);
    c.text_r("6h", X1, 192.0, 11.0, SUB);
}

pub fn washer(c: &mut Canvas) {
    card_surface(c);
    washer_head(c);
    washer_controls(c);
    washer_footer(c);
}

fn washer_head(c: &mut Canvas) {
    c.text_b("DOBY HS100", X0, 44.0, 12.0, BLUE_2);
    c.text_b("Delicate Cycle", X0, 62.0, 19.0, INK);
    c.text_rb("22m", X1, 50.0, 30.0, INK);
}

fn washer_controls(c: &mut Canvas) {
    c.rrect(X0, 102.0, X1 - X0, 58.0, 20.0, BLUE);
    icons::trash(c, 82.0, 131.0, 24.0, INK);
    c.line(112.0, 116.0, 112.0, 146.0, 1.5, (120, 180, 255));
    icons::refresh(c, 140.0, 131.0, 22.0, INK);
    c.text_b("Spin", 158.0, 123.0, 16.0, INK);
    c.line(232.0, 116.0, 232.0, 146.0, 1.5, (120, 180, 255));
    icons::waves(c, 262.0, 131.0, 24.0, INK);
    c.circle(356.0, 131.0, 22.0, (120, 180, 255));
    icons::pause(c, 356.0, 131.0, 20.0, BLUE);
}

fn washer_footer(c: &mut Canvas) {
    c.text_b("WATER 23L", X0, 178.0, 13.0, BLUE_2);
    c.text_rb("TEMP 46°C", X1, 178.0, 13.0, BLUE_2);
}
