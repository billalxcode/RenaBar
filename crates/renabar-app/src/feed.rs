use renabar_core::{CustomWidget, Msg, Note};
use std::io::{BufRead, BufReader};
use std::time::Duration;
use tao::event_loop::EventLoopProxy;

#[cfg(unix)]
const SOCKET_PATH: &str = "/tmp/renabar.sock";

#[cfg(target_os = "macos")]
const MACOS_WATCH_INTERVAL: Duration = Duration::from_millis(1500);

#[cfg(target_os = "macos")]
const MACOS_BANNER_JXA: &str = r#"
const se = Application("System Events");
const nc = se.processes.byName("NotificationCenter");
if (nc.exists() && nc.windows.length > 0) {
  const texts = nc.windows[0].entireContents()
    .filter(e => e.role() === "AXStaticText")
    .map(e => String(e.value() || "").trim())
    .filter(Boolean);
  texts.slice(0, 3).join("\t");
} else { ""; }
"#;

pub fn spawn(proxy: EventLoopProxy<Msg>) {
    spawn_socket_feed(proxy.clone());
    spawn_macos_watcher(proxy);
}

#[cfg(unix)]
fn spawn_socket_feed(proxy: EventLoopProxy<Msg>) {
    std::thread::spawn(move || run_unix_socket(proxy));
}

#[cfg(not(unix))]
fn spawn_socket_feed(_proxy: EventLoopProxy<Msg>) {}

#[cfg(unix)]
fn run_unix_socket(proxy: EventLoopProxy<Msg>) {
    use std::os::unix::net::UnixListener;
    let _ = std::fs::remove_file(SOCKET_PATH);
    let Ok(listener) = UnixListener::bind(SOCKET_PATH) else { return };
    for stream in listener.incoming().flatten() {
        let reader = BufReader::new(stream);
        read_feed_lines(reader, &proxy);
    }
}

fn read_feed_lines<R: std::io::Read>(reader: BufReader<R>, proxy: &EventLoopProxy<Msg>) {
    for line in reader.lines().map_while(Result::ok) {
        if let Some(msg) = parse_feed_msg(&line) {
            let _ = proxy.send_event(msg);
        }
    }
}

pub fn parse_feed_msg(raw: &str) -> Option<Msg> {
    let line = raw.trim();
    if line.starts_with('{')
        && let Some(w) = parse_widget_json(line)
    {
        return Some(Msg::PushWidget(w));
    }
    parse_feed_line(line).map(Msg::PushNote)
}

pub fn parse_widget_json(json: &str) -> Option<CustomWidget> {
    let kind = json_field(json, "widget")?;
    let title = json_field(json, "title").unwrap_or_else(|| kind.clone());
    let value = json_field(json, "value").unwrap_or_default();
    let subtitle = json_field(json, "subtitle").unwrap_or_default();
    let progress = json_u8(json, "progress").map(|p| p.min(100));
    let bars = json_u8_array(json, "bars");
    Some(CustomWidget { kind, title, value, subtitle, progress, bars })
}

pub fn parse_feed_line(raw: &str) -> Option<Note> {
    let line = raw.trim();
    if line.is_empty() {
        return None;
    }
    if line.starts_with('{') {
        return parse_feed_json(line);
    }
    Some(parse_pipe_line(line))
}

fn parse_pipe_line(line: &str) -> Note {
    let parts: Vec<&str> = line.splitn(3, '|').map(str::trim).collect();
    match parts.as_slice() {
        [source, title, body] => Note { source: (*source).into(), title: (*title).into(), body: (*body).into() },
        [title, body] => Note { source: "custom".into(), title: (*title).into(), body: (*body).into() },
        _ => Note { source: "custom".into(), title: line.into(), body: String::new() },
    }
}

fn parse_feed_json(json: &str) -> Option<Note> {
    let title = json_field(json, "title")?;
    let body = json_field(json, "body").unwrap_or_default();
    let source = json_field(json, "source").unwrap_or_else(|| "custom".into());
    Some(Note { title, body, source })
}

fn json_field(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":");
    let start = json.find(&pat)? + pat.len();
    let rest = json[start..].trim_start();
    let inner = rest.strip_prefix('"')?;
    let end = inner.find('"')?;
    Some(inner[..end].replace("\\\"", "\""))
}

fn json_u8(json: &str, key: &str) -> Option<u8> {
    let pat = format!("\"{key}\":");
    let start = json.find(&pat)? + pat.len();
    let digits: String = json[start..].trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

fn json_u8_array(json: &str, key: &str) -> Vec<u8> {
    let pat = format!("\"{key}\":");
    let Some(pos) = json.find(&pat) else { return Vec::new() };
    let rest = json[pos + pat.len()..].trim_start();
    let Some(inner) = rest.strip_prefix('[') else { return Vec::new() };
    let Some(end) = inner.find(']') else { return Vec::new() };
    inner[..end].split(',').filter_map(|s| s.trim().parse::<u8>().ok()).map(|v| v.min(100)).collect()
}

#[cfg(target_os = "macos")]
fn spawn_macos_watcher(proxy: EventLoopProxy<Msg>) {
    std::thread::spawn(move || watch_macos(proxy));
}

#[cfg(not(target_os = "macos"))]
fn spawn_macos_watcher(_proxy: EventLoopProxy<Msg>) {}

#[cfg(target_os = "macos")]
fn watch_macos(proxy: EventLoopProxy<Msg>) {
    let mut last: Option<Note> = None;
    loop {
        if let Some(note) = poll_macos_banner() {
            push_if_new(&proxy, &mut last, note);
        }
        std::thread::sleep(MACOS_WATCH_INTERVAL);
    }
}

#[cfg(target_os = "macos")]
fn push_if_new(proxy: &EventLoopProxy<Msg>, last: &mut Option<Note>, note: Note) {
    if last.as_ref() != Some(&note) {
        *last = Some(note.clone());
        let _ = proxy.send_event(Msg::PushNote(note));
    }
}

#[cfg(target_os = "macos")]
fn poll_macos_banner() -> Option<Note> {
    let out =
        std::process::Command::new("osascript").args(["-l", "JavaScript", "-e", MACOS_BANNER_JXA]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    parse_macos_banner(&text)
}

pub fn parse_macos_banner(raw: &str) -> Option<Note> {
    let parts: Vec<&str> = raw.trim().split('\t').filter(|s| !s.is_empty()).collect();
    match parts.as_slice() {
        [source, title, body] => Some(Note { source: (*source).into(), title: (*title).into(), body: (*body).into() }),
        [title, body] => Some(Note { source: "macOS".into(), title: (*title).into(), body: (*body).into() }),
        [title] => Some(Note { source: "macOS".into(), title: (*title).into(), body: String::new() }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_json_and_pipe_feed() {
        let j = parse_feed_line(r#"{"source":"CI","title":"Deploy OK","body":"main"}"#).unwrap();
        assert_eq!(j, Note { source: "CI".into(), title: "Deploy OK".into(), body: "main".into() });
        let p = parse_feed_line("Slack|Alice|Ping").unwrap();
        assert_eq!(p, Note { source: "Slack".into(), title: "Alice".into(), body: "Ping".into() });
    }

    #[test]
    fn parses_macos_banner_parts() {
        let n = parse_macos_banner("Messages\tBudi\tHalo").unwrap();
        assert_eq!(n, Note { source: "Messages".into(), title: "Budi".into(), body: "Halo".into() });
        assert!(parse_macos_banner("").is_none());
    }

    #[test]
    fn parses_widget_json_payload() {
        let raw = r#"{"widget":"uv","title":"UV Index","value":"6","subtitle":"12PM","bars":[20,60,90]}"#;
        let Some(Msg::PushWidget(w)) = parse_feed_msg(raw) else { panic!("expected PushWidget") };
        assert_eq!((w.kind.as_str(), w.bars.as_slice()), ("uv", &[20, 60, 90][..]));
    }
}
