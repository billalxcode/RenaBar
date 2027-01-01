use super::super::canvas::Canvas;
use super::super::components::*;
use super::super::theme::*;
use super::common::*;

pub fn wallet(c: &mut Canvas) {
    card_surface(c);
    wallet_card(c);
    c.text_r("Oct 2025", X1, 48.0, 12.0, SUB);
    c.text_rb("$104.02", X1, 66.0, 42.0, INK);
    dots(c, 74.0, 112.0, 3, 0);
    wallet_latest(c);
}

fn wallet_card(c: &mut Canvas) {
    let (x, y, w, h) = (X0, 46.0, 76.0, 50.0);
    c.rrect(x, y, w, h, 10.0, (38, 44, 52));
    c.rrect(x, y + h - 14.0, w, 14.0, 10.0, (214, 78, 96));
    c.rrect(x + 8.0, y + 8.0, 20.0, 14.0, 4.0, (255, 214, 10));
    c.circle(x + w - 16.0, y + 15.0, 7.0, (90, 200, 220));
}

fn wallet_latest(c: &mut Canvas) {
    c.rrect(X0, 132.0, X1 - X0, 70.0, 18.0, PANEL);
    c.text("Latest", X0 + 18.0, 146.0, 12.0, SUB);
    c.text_b("Starbucks Corp", X0 + 18.0, 166.0, 17.0, INK);
    c.text_rb("$5.42", X1 - 18.0, 166.0, 17.0, INK);
}

pub fn audiobook(c: &mut Canvas) {
    card_surface(c);
    book_cover(c);
    book_meta(c);
    book_progress(c);
    dots(c, 226.0, 192.0, 5, 2);
}

fn book_cover(c: &mut Canvas) {
    let (x, y, w, h) = (X0, 50.0, 74.0, 96.0);
    c.rrect(x, y, w, h, 10.0, (96, 28, 34));
    c.rrect(x + 6.0, y + 6.0, w - 12.0, h - 12.0, 6.0, (130, 44, 48));
    c.text_cb("HARRY", x + w / 2.0, y + 18.0, 11.0, YELLOW);
    c.text_cb("POTTER", x + w / 2.0, y + 32.0, 11.0, YELLOW);
    c.text_cb("⚡", x + w / 2.0, y + 52.0, 22.0, YELLOW);
}

fn book_meta(c: &mut Canvas) {
    c.text_fit("Harry Potter à l'école des", 138.0, 56.0, 16.0, INK, 200.0);
    c.text_fit("socières", 138.0, 76.0, 16.0, INK, 200.0);
    c.text("JK Rowling", 138.0, 102.0, 13.0, SUB);
    chip(c, "8d", 356.0, 52.0, 44.0, PANEL_2);
}

fn book_progress(c: &mut Canvas) {
    c.text("44p", X0, 158.0, 12.0, SUB);
    progress_bar(c, 84.0, 158.0, 236.0, 6.0, 0.32, (190, 190, 198));
    c.text_r("-281p", X1, 154.0, 12.0, SUB);
}

pub fn equalizer(c: &mut Canvas) {
    card_surface(c);
    eq_headers(c);
    eq_emoji(c);
    eq_chart(c);
}

fn eq_headers(c: &mut Canvas) {
    c.text("💙 You", X0, 46.0, 12.0, BLUE_2);
    c.text_b("82 bpm", X0, 62.0, 20.0, INK);
    c.text_r("Taylor 💜", X1, 46.0, 12.0, PINK);
    c.text_rb("96 bpm", X1, 62.0, 20.0, INK);
}

fn eq_emoji(c: &mut Canvas) {
    c.rrect(168.0, 44.0, 116.0, 34.0, 17.0, PANEL);
    c.text_c("😘 😘 😘", 226.0, 50.0, 20.0, INK);
}

fn eq_chart(c: &mut Canvas) {
    let vals = [0.35, 0.5, 0.42, 0.7, 0.55, 0.9, 0.62, 0.48, 0.78, 0.5, 0.85, 0.6, 0.95, 0.7];
    let cols = [PURPLE, BLUE, PINK, PURPLE, BLUE, PINK, PURPLE, BLUE, PINK, PURPLE, BLUE, PINK, PURPLE, PINK];
    chart_grid(c);
    bar_chart(c, 54.0, 104.0, 344.0, 92.0, &vals, &cols);
}

fn chart_grid(c: &mut Canvas) {
    for i in 0..5 {
        let x = 54.0 + i as f32 * 86.0;
        c.line(x, 104.0, x, 196.0, 1.0, (26, 26, 30));
    }
}
