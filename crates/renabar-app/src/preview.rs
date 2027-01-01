use renabar_core::{Msg, State};
use renabar_ui::render_preview;
use std::error::Error;

pub fn run(args: &[String]) -> Result<(), Box<dyn Error>> {
    let dir = preview_dir(args);
    save_compact(&dir)?;
    save_expanded(&dir)?;
    println!("preview written to {dir}");
    Ok(())
}

fn preview_dir(args: &[String]) -> String {
    args.iter().position(|a| a == "--preview").and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| ".".to_string())
}

fn save_compact(dir: &str) -> Result<(), Box<dyn Error>> {
    let pixmap = render_preview(&State::default());
    let path = format!("{dir}/renabar-compact.png");
    pixmap.save_png(&path)?;
    Ok(())
}

fn save_expanded(dir: &str) -> Result<(), Box<dyn Error>> {
    let mut state = State::default();
    let _ = state.update(Msg::DemoNote);
    let pixmap = render_preview(&state);
    let path = format!("{dir}/renabar-expanded.png");
    pixmap.save_png(&path)?;
    Ok(())
}
