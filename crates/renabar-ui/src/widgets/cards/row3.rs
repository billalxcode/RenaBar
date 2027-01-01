use super::super::canvas::Canvas;
use super::super::components::*;
use super::super::icons;
use super::super::theme::*;
use super::common::*;

pub fn quest(c: &mut Canvas) {
    card_surface(c);
    quest_head(c);
    quest_controllers(c);
    quest_headset(c);
    quest_bottom(c);
}

fn quest_head(c: &mut Canvas) {
    dot(c, X0 + 4.0, 52.0, 4.0, GREEN);
    c.text("Quest 2", X0 + 14.0, 46.0, 13.0, INK);
    c.text_r("Beat saber", X1 - 18.0, 46.0, 13.0, SUB);
    c.circle(X1 - 6.0, 51.0, 8.0, PANEL_2);
    c.text_c("›", X1 - 6.0, 44.0, 13.0, SUB);
}

fn quest_controllers(c: &mut Canvas) {
    controller(c, 104.0, 150.0, 0.81, "81%");
    controller(c, 348.0, 150.0, 0.43, "43%");
}

fn controller(c: &mut Canvas, cx: f32, cy: f32, frac: f32, pct: &str) {
    ring_value(c, cx, cy, 34.0, 5.0, PURPLE, frac);
    c.rrect(cx - 11.0, cy - 18.0, 22.0, 38.0, 11.0, (235, 235, 240));
    c.circle(cx, cy - 6.0, 5.0, (60, 60, 70));
    c.text_cb(pct, cx, cy - 52.0, 14.0, INK);
}

fn quest_headset(c: &mut Canvas) {
    c.rrect(178.0, 96.0, 96.0, 50.0, 25.0, (238, 238, 244));
    c.circle(206.0, 121.0, 15.0, (30, 30, 38));
    c.circle(246.0, 121.0, 15.0, (30, 30, 38));
    c.rrect(214.0, 116.0, 24.0, 10.0, 5.0, (180, 180, 190));
    c.rrect(168.0, 108.0, 14.0, 26.0, 7.0, (210, 210, 220));
    c.rrect(270.0, 108.0, 14.0, 26.0, 7.0, (210, 210, 220));
}

fn quest_bottom(c: &mut Canvas) {
    c.text_cb("67%", 226.0, 176.0, 15.0, INK);
    c.arc(226.0, 196.0, 22.0, 4.0, PURPLE, 200.0, 340.0);
}

pub fn music_circles(c: &mut Canvas) {
    card_surface(c);
    music_head(c);
    music_discs(c);
}

fn music_head(c: &mut Canvas) {
    c.circle(X0 + 8.0, 52.0, 11.0, PANEL_2);
    icons::play(c, X0 + 8.0, 52.0, 14.0, INK);
    c.text("Vishnu's prayer", X0 + 26.0, 46.0, 14.0, INK);
    c.text_r("128", X1 - 18.0, 46.0, 14.0, ORANGE);
    c.ring(X1 - 6.0, 51.0, 7.0, 2.5, ORANGE, 0.7);
}

fn music_discs(c: &mut Canvas) {
    let xs = [82.0, 130.0, 178.0, 274.0, 322.0, 370.0];
    for (i, x) in xs.iter().enumerate() {
        let col = if i % 2 == 0 { (96, 58, 42) } else { (128, 80, 58) };
        c.circle(*x, 142.0, 25.0, col);
    }
    c.circle(226.0, 142.0, 52.0, (255, 190, 60));
    c.circle(226.0, 142.0, 42.0, (255, 205, 80));
    c.circle(226.0, 142.0, 30.0, (255, 176, 46));
    icons::play(c, 228.0, 142.0, 26.0, (120, 60, 10));
}

pub fn tennis(c: &mut Canvas) {
    card_surface(c);
    tennis_players(c);
    tennis_score(c);
    tennis_footer(c);
}

fn tennis_players(c: &mut Canvas) {
    avatar(c, 96.0, 108.0, 34.0, BLUE, TEAL, "D");
    avatar(c, 356.0, 108.0, 34.0, RED, ORANGE, "F");
    flag(c, 70.0, 150.0, BLUE);
    c.text_b("DJO", 84.0, 150.0, 15.0, INK);
    icons::play(c, 128.0, 156.0, 12.0, SUB);
    flag(c, 330.0, 150.0, RED);
    c.text_b("FED", 344.0, 150.0, 15.0, INK);
    c.rrect(382.0, 146.0, 18.0, 18.0, 5.0, RED);
    icons::plus(c, 391.0, 155.0, 12.0, INK);
}

fn flag(c: &mut Canvas, x: f32, y: f32, col: Rgb) {
    c.rrect(x, y, 18.0, 12.0, 2.0, col);
    c.rrect(x, y + 4.0, 18.0, 4.0, 1.0, INK);
}

fn tennis_score(c: &mut Canvas) {
    c.text_c("2", 200.0, 52.0, 15.0, SUB);
    icons::trophy(c, 226.0, 58.0, 18.0, YELLOW);
    c.text_c("1", 252.0, 52.0, 15.0, SUB);
    c.text_cb("30 : 30", 226.0, 74.0, 38.0, INK);
    c.text_c("4 : 3", 226.0, 122.0, 16.0, SUB);
}

fn tennis_footer(c: &mut Canvas) {
    c.rrect(158.0, 150.0, 136.0, 30.0, 15.0, RED);
    c.text_cb("AU OPEN", 214.0, 158.0, 13.0, INK);
    icons::speaker(c, 272.0, 165.0, 16.0, INK);
}
