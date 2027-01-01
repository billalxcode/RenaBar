use super::canvas::Canvas;
use super::components::{icon_tile, ring_value};
use super::theme::*;
use crate::port::ViewFrame;

pub fn paint_rings_page(c: &mut Canvas, f: &ViewFrame) {
    c.text_b("System", EXP_PAD_X, EXP_PAD_Y + 2.0, 15.0, INK);
    let s = &f.telemetry.stats;
    let bat_lbl = s.battery_pct.map_or_else(|| "AC".into(), |p| format!("{p}%"));
    let bat_frac = s.battery_pct.unwrap_or(100) as f32 / 100.0;
    draw_stat_ring(c, 0, "Battery", &bat_lbl, GREEN, bat_frac);
    draw_stat_ring(c, 1, "CPU", &format!("{}%", s.cpu_pct), BLUE, s.cpu_pct as f32 / 100.0);
    draw_stat_ring(c, 2, "RAM", &format!("{}%", s.mem_pct), ORANGE, s.mem_pct as f32 / 100.0);
    draw_stat_ring(c, 3, "Disk", &format!("{}%", s.disk_pct), PURPLE, s.disk_pct as f32 / 100.0);
}

fn draw_stat_ring(c: &mut Canvas, idx: usize, name: &str, val: &str, col: Rgb, frac: f32) {
    let cx = EXP_PAD_X + 44.0 + idx as f32 * 88.0;
    let cy = 102.0;
    ring_value(c, cx, cy, 26.0, 6.0, col, frac);
    c.text_cb(val, cx, cy - 6.0, 12.0, INK);
    c.text_c(name, cx, cy + 36.0, 11.5, SUB);
}

pub fn paint_bluetooth_page(c: &mut Canvas, f: &ViewFrame) {
    c.text_b("Bluetooth", EXP_PAD_X, EXP_PAD_Y + 2.0, 15.0, INK);
    let devs = &f.telemetry.bluetooth;
    if devs.is_empty() {
        c.text_fit("No Bluetooth battery devices", EXP_PAD_X, 86.0, 13.0, SUB, EXP_W - EXP_PAD_X * 2.0);
        return;
    }
    for (i, dev) in devs.iter().enumerate() {
        draw_bt_row(c, i, &dev.name, dev.battery_pct);
    }
}

fn draw_bt_row(c: &mut Canvas, idx: usize, name: &str, pct: u8) {
    let y = 56.0 + idx as f32 * 40.0;
    icon_tile(c, EXP_PAD_X, y, 30.0, TEAL);
    c.text_fit(name, EXP_PAD_X + 42.0, y + 8.0, 13.0, INK, 240.0);
    c.text_rb(&format!("{pct}%"), EXP_W - EXP_PAD_X, y + 8.0, 13.0, GREEN);
}

pub fn paint_agenda_page(c: &mut Canvas, f: &ViewFrame) {
    c.text_b("Today", EXP_PAD_X, EXP_PAD_Y + 2.0, 15.0, INK);
    let items = &f.telemetry.agenda;
    if items.is_empty() {
        c.text_fit("No upcoming events today", EXP_PAD_X, 86.0, 13.0, SUB, EXP_W - EXP_PAD_X * 2.0);
        return;
    }
    for (i, item) in items.iter().enumerate() {
        let y = 58.0 + i as f32 * 38.0;
        c.circle(EXP_PAD_X + 6.0, y + 8.0, 4.0, BLUE);
        c.text_fit(&item.title, EXP_PAD_X + 20.0, y, 13.0, INK, 260.0);
        c.text_r(&item.time, EXP_W - EXP_PAD_X, y, 12.5, SUB);
    }
}
