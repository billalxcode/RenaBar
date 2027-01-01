use super::canvas::Canvas;
use super::components::{bar_chart, progress_bar, ring_value};
use super::icons;
use super::math::{content_width, grid_col_center, list_row_y, pct_to_frac, right_edge};
use super::theme::*;
use crate::port::ViewFrame;
use renabar_core::{BtDevice, CustomWidget};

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
    let col_w = content_width(EXP_W, EXP_PAD_X) / 4.0;
    draw_wifi_slot(c, grid_col_center(EXP_PAD_X, col_w, 0), f.telemetry.wifi.as_deref(), pal);
    for (i, dev) in f.telemetry.bluetooth.iter().take(3).enumerate() {
        draw_bt_slot(c, grid_col_center(EXP_PAD_X, col_w, i + 1), dev, pal);
    }
    if f.telemetry.bluetooth.is_empty() {
        draw_bt_empty(c, grid_col_center(EXP_PAD_X, col_w, 1), pal);
    }
}

fn draw_wifi_slot(c: &mut Canvas, cx: f32, wifi: Option<&str>, pal: ThemePalette) {
    let (cy, r) = (68.0, 21.0);
    let (col, frac, lbl) = match wifi {
        Some(name) => (pal.ok, 1.0, name),
        None => (pal.sub, 0.0, "Off"),
    };
    ring_value(c, cx, cy, r, 4.5, col, frac);
    icons::wifi(c, cx, cy, 22.0, col);
    c.text_c(lbl, cx, cy + 28.0, 11.0, pal.ink);
}

fn draw_bt_slot(c: &mut Canvas, cx: f32, dev: &BtDevice, pal: ThemePalette) {
    let (cy, r) = (68.0, 21.0);
    let (col, frac) = dev.battery_pct.map_or((pal.accent, 1.0), |p| (pal.ok, pct_to_frac(p)));
    ring_value(c, cx, cy, r, 4.5, col, frac);
    paint_bt_icon(c, cx, cy, &dev.name, col);
    let label = dev.battery_pct.map_or_else(|| dev.name.clone(), |p| format!("{p}%"));
    c.text_c(&label, cx, cy + 28.0, 11.0, pal.ink);
}

fn draw_bt_empty(c: &mut Canvas, cx: f32, pal: ThemePalette) {
    let cy = 68.0;
    ring_value(c, cx, cy, 21.0, 4.5, pal.sub, 0.0);
    icons::bluetooth(c, cx, cy, 22.0, pal.sub);
    c.text_c("None", cx, cy + 28.0, 11.0, pal.sub);
}

fn paint_bt_icon(c: &mut Canvas, cx: f32, cy: f32, name: &str, col: Rgb) {
    let low = name.to_ascii_lowercase();
    if low.contains("pod") || low.contains("head") || low.contains("beats") || low.contains("sony") {
        icons::headphones(c, cx, cy, 22.0, col);
    } else {
        icons::bluetooth(c, cx, cy, 22.0, col);
    }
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
