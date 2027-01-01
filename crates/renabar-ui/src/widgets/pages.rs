use super::canvas::Canvas;
use super::components::{bar_chart, icon_tile, progress_bar, ring_value};
use super::math::{content_width, grid_col_center, list_row_y, pct_to_frac, right_edge};
use super::theme::*;
use crate::port::ViewFrame;
use renabar_core::CustomWidget;

pub fn paint_rings_page(c: &mut Canvas, f: &ViewFrame) {
    let pal = ThemePalette::for_appearance(f.appearance);
    c.text_b("System", EXP_PAD_X, EXP_PAD_Y + 2.0, 15.0, pal.ink);
    let s = &f.telemetry.stats;
    let bat_lbl = s.battery_pct.map_or_else(|| "AC".into(), |p| format!("{p}%"));
    draw_stat_ring(c, 0, ("Battery", &bat_lbl), (pal.ok, pct_to_frac(s.battery_pct.unwrap_or(100))), pal);
    draw_stat_ring(c, 1, ("CPU", &format!("{}%", s.cpu_pct)), (pal.accent, pct_to_frac(s.cpu_pct)), pal);
    draw_stat_ring(c, 2, ("RAM", &format!("{}%", s.mem_pct)), (ORANGE, pct_to_frac(s.mem_pct)), pal);
    draw_stat_ring(c, 3, ("Disk", &format!("{}%", s.disk_pct)), (PURPLE, pct_to_frac(s.disk_pct)), pal);
}

fn draw_stat_ring(c: &mut Canvas, idx: usize, (name, val): (&str, &str), (col, frac): (Rgb, f32), pal: ThemePalette) {
    let col_w = content_width(EXP_W, EXP_PAD_X) / 4.0;
    let (cx, cy) = (grid_col_center(EXP_PAD_X, col_w, idx), 70.0);
    ring_value(c, cx, cy, 22.0, 5.0, col, frac);
    c.text_cb(val, cx, cy - 6.0, 12.0, pal.ink);
    c.text_c(name, cx, cy + 28.0, 11.5, pal.sub);
}

pub fn paint_bluetooth_page(c: &mut Canvas, f: &ViewFrame) {
    let pal = ThemePalette::for_appearance(f.appearance);
    c.text_b("Devices", EXP_PAD_X, EXP_PAD_Y, 15.0, pal.ink);
    paint_wifi_badge(c, f.telemetry.wifi.as_deref(), pal);
    let devs = &f.telemetry.bluetooth;
    if devs.is_empty() {
        c.text_fit("No Bluetooth devices connected", EXP_PAD_X, 50.0, 13.0, pal.sub, content_width(EXP_W, EXP_PAD_X));
        return;
    }
    for (i, dev) in devs.iter().enumerate() {
        draw_bt_row(c, i, &dev.name, dev.battery_pct, pal);
    }
}

fn paint_wifi_badge(c: &mut Canvas, wifi: Option<&str>, pal: ThemePalette) {
    let (label, col) = match wifi {
        Some(name) => (format!("Wi-Fi: {name}"), pal.ok),
        None => ("Wi-Fi: Off".into(), pal.sub),
    };
    c.text_r(&label, right_edge(EXP_W, EXP_PAD_X) - 36.0, EXP_PAD_Y + 2.0, 11.5, col);
}

fn draw_bt_row(c: &mut Canvas, idx: usize, name: &str, pct: Option<u8>, pal: ThemePalette) {
    let y = list_row_y(38.0, 30.0, idx);
    icon_tile(c, EXP_PAD_X, y, 24.0, TEAL);
    c.text_fit(name, EXP_PAD_X + 34.0, y + 5.0, 12.5, pal.ink, 220.0);
    let (lbl, col) = pct.map_or_else(|| ("Connected".into(), pal.accent), |p| (format!("{p}%"), pal.ok));
    c.text_rb(&lbl, right_edge(EXP_W, EXP_PAD_X), y + 5.0, 12.5, col);
}

pub fn paint_agenda_page(c: &mut Canvas, f: &ViewFrame) {
    let pal = ThemePalette::for_appearance(f.appearance);
    c.text_b("Today", EXP_PAD_X, EXP_PAD_Y, 15.0, pal.ink);
    if f.telemetry.agenda.is_empty() {
        c.text_fit("No upcoming events today", EXP_PAD_X, 50.0, 13.0, pal.sub, content_width(EXP_W, EXP_PAD_X));
        return;
    }
    for (i, item) in f.telemetry.agenda.iter().enumerate() {
        let y = list_row_y(40.0, 28.0, i);
        c.circle(EXP_PAD_X + 6.0, y + 8.0, 4.0, pal.accent);
        c.text_fit(&item.title, EXP_PAD_X + 20.0, y, 12.5, pal.ink, 260.0);
        c.text_r(&item.time, right_edge(EXP_W, EXP_PAD_X), y, 12.0, pal.sub);
    }
}

pub fn paint_custom_page(c: &mut Canvas, f: &ViewFrame, idx: usize) {
    let pal = ThemePalette::for_appearance(f.appearance);
    let Some(w) = f.custom_widgets.get(idx) else { return };
    c.text_b(&w.title, EXP_PAD_X, EXP_PAD_Y, 15.0, pal.ink);
    c.text_r(&w.subtitle, right_edge(EXP_W, EXP_PAD_X) - 36.0, EXP_PAD_Y + 2.0, 11.5, pal.sub);
    if !w.bars.is_empty() {
        return paint_bars_widget(c, w, pal);
    }
    if let Some(pct) = w.progress {
        return paint_progress_widget(c, w, pct, pal);
    }
    c.text_b(&w.value, EXP_PAD_X, 46.0, 30.0, pal.ink);
    c.text_fit(&w.kind, EXP_PAD_X, 88.0, 12.0, pal.accent, 160.0);
}

fn paint_progress_widget(c: &mut Canvas, w: &CustomWidget, pct: u8, pal: ThemePalette) {
    c.text_b(&w.value, EXP_PAD_X, 40.0, 24.0, pal.ink);
    progress_bar(c, EXP_PAD_X, 80.0, content_width(EXP_W, EXP_PAD_X), 10.0, pct_to_frac(pct), pal.accent);
    c.text_fit(&format!("{pct}%"), EXP_PAD_X, 100.0, 12.0, pal.sub, 80.0);
}

fn paint_bars_widget(c: &mut Canvas, w: &CustomWidget, pal: ThemePalette) {
    c.text_b(&w.value, EXP_PAD_X, 36.0, 18.0, pal.accent);
    let vals: Vec<f32> = w.bars.iter().copied().map(pct_to_frac).collect();
    let cols: Vec<Rgb> = w.bars.iter().enumerate().map(|(i, _)| bar_palette(i)).collect();
    bar_chart(c, EXP_PAD_X, 64.0, content_width(EXP_W, EXP_PAD_X), 56.0, &vals, &cols);
}

fn bar_palette(i: usize) -> Rgb {
    match i % 3 {
        0 => BLUE,
        1 => PURPLE,
        _ => PINK,
    }
}
