pub fn pct_to_frac(pct: u8) -> f32 {
    (pct as f32 / 100.0).clamp(0.0, 1.0)
}

pub fn ratio(num: u32, den: u32) -> f32 {
    if den == 0 {
        return 0.0;
    }
    (num as f32 / den as f32).clamp(0.0, 1.0)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn center_x(container_w: f32, item_w: f32) -> f32 {
    (container_w - item_w) / 2.0
}

pub fn content_width(total_w: f32, pad_x: f32) -> f32 {
    total_w - pad_x * 2.0
}

pub fn right_edge(total_w: f32, pad_x: f32) -> f32 {
    total_w - pad_x
}

pub fn grid_col_center(start_x: f32, col_w: f32, idx: usize) -> f32 {
    start_x + col_w / 2.0 + idx as f32 * col_w
}

pub fn list_row_y(start_y: f32, step: f32, idx: usize) -> f32 {
    start_y + idx as f32 * step
}

pub fn eq_bar_height(phase: f32, offset: f32, min_h: f32, max_h: f32) -> f32 {
    let wave = (phase + offset).sin() * 0.5 + 0.5;
    min_h + (max_h - min_h) * wave
}

pub fn dot_center_x(cx: f32, count: usize, idx: usize, spacing: f32) -> f32 {
    cx + (idx as f32 - count as f32 / 2.0) * spacing + spacing / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_percentages_and_ratios() {
        assert_eq!(pct_to_frac(50), 0.5);
        assert_eq!(pct_to_frac(150), 1.0);
        assert_eq!(ratio(30, 0), 0.0);
        assert_eq!(ratio(30, 60), 0.5);
    }

    #[test]
    fn interpolates_and_aligns_grid() {
        assert_eq!(lerp(10.0, 20.0, 0.5), 15.0);
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert_eq!(content_width(400.0, 24.0), 352.0);
        assert_eq!(grid_col_center(24.0, 88.0, 1), 156.0);
        assert_eq!(list_row_y(40.0, 28.0, 2), 96.0);
    }
}
