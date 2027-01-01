use super::super::canvas::Canvas;
use super::super::components::*;
use super::super::icons;
use super::super::theme::*;
use super::common::*;

pub fn ride(c: &mut Canvas) {
    card_surface(c);
    ride_head(c);
    ride_timer(c);
    ride_map(c);
    ride_actions(c);
}

fn ride_head(c: &mut Canvas) {
    c.text("Ride left", X0, 48.0, 13.0, GREEN);
    icons::bike(c, 330.0, 52.0, 20.0, GREEN);
    c.text("5.7 km", 344.0, 48.0, 13.0, GREEN);
}

fn ride_timer(c: &mut Canvas) {
    c.text_b("00:03:32", X0, 66.0, 40.0, INK);
    c.text("£1 for next 30min", X0, 116.0, 12.0, SUB);
}

fn ride_map(c: &mut Canvas) {
    let (x, y, w, h) = (250.0, 64.0, 154.0, 96.0);
    c.rrect(x, y, w, h, 18.0, (232, 238, 232));
    map_roads(c, x, y, w, h);
    c.line(x + 20.0, y + h - 18.0, x + w - 24.0, y + 22.0, 5.0, GREEN);
    c.circle(x + w - 24.0, y + 22.0, 7.0, GREEN);
    c.circle(x + 20.0, y + h - 18.0, 6.0, GREEN);
    map_pin(c, x + 52.0, y + 30.0);
}

fn map_roads(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    let road = (206, 214, 206);
    c.line(x + 8.0, y + 30.0, x + w - 8.0, y + 44.0, 7.0, road);
    c.line(x + 30.0, y + 6.0, x + 44.0, y + h - 6.0, 7.0, road);
    c.line(x + 96.0, y + 4.0, x + 84.0, y + h - 4.0, 6.0, road);
    c.line(x + 4.0, y + 74.0, x + w - 10.0, y + 66.0, 6.0, road);
}

fn map_pin(c: &mut Canvas, x: f32, y: f32) {
    c.circle(x, y, 9.0, GREEN);
    c.circle(x, y, 4.0, INK);
}

fn ride_actions(c: &mut Canvas) {
    pill_tinted(c, X0, 168.0, 62.0, 38.0, GREEN);
    icons::qr(c, X0 + 19.0, 177.0, 20.0, GREEN);
    pill_tinted(c, 120.0, 168.0, 62.0, 38.0, GREEN);
    icons::nav_arrow(c, 151.0, 187.0, 22.0, GREEN);
}

pub fn rings(c: &mut Canvas) {
    card_surface(c);
    ring_row_top(c);
    ring_row_bottom(c);
}

fn ring_row_top(c: &mut Canvas) {
    ring_stat(c, 108.0, 80.0, 26.0, (150, 140, 170), 1.0, RingIcon::Bed, "DONE", (190, 184, 205));
    ring_stat(c, 200.0, 80.0, 26.0, RED, 1.0, RingIcon::Heart, "DONE", RED);
    ring_stat(c, 292.0, 80.0, 26.0, GREEN, 0.78, RingIcon::Foot, "4,235", GREEN);
}

fn ring_row_bottom(c: &mut Canvas) {
    ring_stat(c, 154.0, 158.0, 26.0, YELLOW, 1.0, RingIcon::Dumbbell, "DONE", YELLOW);
    ring_stat(c, 246.0, 158.0, 26.0, BLUE_2, 0.62, RingIcon::Cup, "1.7L", BLUE_2);
}

#[derive(Clone, Copy)]
enum RingIcon {
    Bed,
    Heart,
    Foot,
    Dumbbell,
    Cup,
}

fn ring_stat(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgb, frac: f32, icon: RingIcon, label: &str, lc: Rgb) {
    ring_value(c, cx, cy, r, 7.0, col, frac);
    ring_icon(c, cx, cy, icon, INK);
    c.text_cb(label, cx, cy + r + 10.0, 10.5, lc);
}

fn ring_icon(c: &mut Canvas, cx: f32, cy: f32, icon: RingIcon, col: Rgb) {
    match icon {
        RingIcon::Bed => icons::bed(c, cx, cy, 24.0, col),
        RingIcon::Heart => icons::heart(c, cx, cy, 24.0, col),
        RingIcon::Foot => icons::foot(c, cx, cy, 24.0, col),
        RingIcon::Dumbbell => icons::dumbbell(c, cx, cy, 24.0, col),
        RingIcon::Cup => icons::cup(c, cx, cy, 24.0, col),
    }
}

pub fn transit(c: &mut Canvas) {
    card_surface(c);
    transit_head(c);
    transit_rows(c);
}

fn transit_head(c: &mut Canvas) {
    icons::card_chip(c, X0, 46.0, 26.0, 18.0);
    c.text_b("£23.90", 82.0, 46.0, 21.0, INK);
    status_bars(c, 330.0, 48.0);
    icons::warning(c, 388.0, 55.0, 20.0, RED);
}

fn status_bars(c: &mut Canvas, x: f32, y: f32) {
    let cols = [YELLOW, PINK, GREEN];
    for (i, col) in cols.iter().enumerate() {
        c.rrect(x + i as f32 * 9.0, y + 8.0 - i as f32 * 3.0, 5.0, 14.0 + i as f32 * 3.0, 2.5, *col);
    }
}

fn transit_rows(c: &mut Canvas) {
    transit_row(c, 96.0, TransitKind::Tube, BLUE, "Hyde Park Corner", "5m", false);
    transit_row(c, 134.0, TransitKind::Rail, YELLOW, "Hammersmith", "1m", true);
    transit_row(c, 172.0, TransitKind::Bus, RED, "Hyde Park Corner (Stop F)", "2m", false);
}

#[derive(Clone, Copy)]
enum TransitKind {
    Tube,
    Rail,
    Bus,
}

fn transit_row(c: &mut Canvas, y: f32, kind: TransitKind, col: Rgb, name: &str, eta: &str, warn: bool) {
    match kind {
        TransitKind::Tube => icons::tube(c, 60.0, y + 8.0, 22.0, col),
        TransitKind::Rail => rail_logo(c, 60.0, y + 8.0, col),
        TransitKind::Bus => icons::bus(c, 60.0, y + 8.0, 22.0, col),
    }
    c.text_fit(name, 82.0, y, 15.0, INK, 240.0);
    if warn {
        let wx = 82.0 + c.measure(name, 15.0).min(228.0) + 12.0;
        icons::warning(c, wx, y + 7.0, 15.0, YELLOW);
    }
    c.text_r(eta, X1, y, 14.0, SUB);
}

fn rail_logo(c: &mut Canvas, cx: f32, cy: f32, col: Rgb) {
    c.circle(cx, cy, 11.0, col);
    c.line(cx - 5.0, cy - 3.0, cx + 5.0, cy - 3.0, 2.4, BLACK);
    c.line(cx - 5.0, cy + 2.0, cx + 5.0, cy + 2.0, 2.4, BLACK);
}
