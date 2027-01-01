use crate::preview;
use crate::runtime::Runtime;
use std::error::Error;

pub fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if wants(&args, "--gallery") {
        return gallery(&args);
    }
    if wants(&args, "--preview") {
        return preview::run(&args);
    }
    Runtime::run()
}

fn wants(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn gallery(args: &[String]) -> Result<(), Box<dyn Error>> {
    let dir = value_after(args, "--gallery").unwrap_or("./gallery");
    renabar_ui::widgets::render_gallery(dir)?;
    println!("gallery written to {dir}");
    Ok(())
}

fn value_after<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let i = args.iter().position(|a| a == flag)?;
    args.get(i + 1).map(String::as_str)
}
