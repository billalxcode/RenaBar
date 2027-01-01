use crate::port::{CommandRunner, MediaError, MediaGateway};
use renabar_core::{MediaAction, Track};

const POLL_SCRIPT: &str = r#"
if application "Spotify" is running then
    tell application "Spotify"
        if player state is not stopped then return (name of current track) & tab & (artist of current track) & tab & (player state as text) & tab & ((duration of current track) / 1000) & tab & (player position)
    end tell
end if
if application "Music" is running then
    tell application "Music"
        if player state is not stopped then return (name of current track) & tab & (artist of current track) & tab & (player state as text) & tab & (duration of current track) & tab & (player position)
    end tell
end if
if application "VLC" is running then
    tell application "VLC"
        if playing then return (name of current item) & tab & "VLC" & tab & "playing"
    end tell
end if
if application "Safari" is running then
    tell application "Safari"
        if (count of windows) > 0 then
            set u to URL of current tab of front window
            set t to name of current tab of front window
            if u contains "youtube.com" or u contains "youtu.be" or u contains "soundcloud.com" then return t & tab & "Safari" & tab & "playing"
        end if
    end tell
end if
repeat with b in {"Google Chrome", "Arc", "Brave Browser", "Microsoft Edge"}
    if application b is running then
        tell application b
            if (count of windows) > 0 then
                set u to URL of active tab of front window
                set t to title of active tab of front window
                if u contains "youtube.com" or u contains "youtu.be" or u contains "soundcloud.com" then return t & tab & (b as text) & tab & "playing"
            end if
        end tell
    end if
end repeat
return ""
"#;

pub struct MacOsMedia<R: CommandRunner> {
    runner: R,
}

impl<R: CommandRunner> MacOsMedia<R> {
    pub fn new(runner: R) -> Self {
        Self { runner }
    }

    fn script(&self, action: MediaAction) -> String {
        let verb = action_verb(action);
        format!(
            "set a to \"\"\nif application \"Spotify\" is running then\nset a to \"Spotify\"\nelse if application \"Music\" is running then\nset a to \"Music\"\nend if\nif a is \"\" then return \"\"\ntell application a to {verb}\nreturn a & \": {verb}\""
        )
    }

    pub fn parse_track(line: &str) -> Option<Track> {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 3 {
            return None;
        }
        let (title, artist) = clean_browser_meta(parts[0].trim(), parts[1].trim());
        let duration_secs = parts.get(3).and_then(|s| s.trim().parse::<f64>().ok()).map(|v| v.round().max(0.0) as u32);
        let elapsed_secs = parts.get(4).and_then(|s| s.trim().parse::<f64>().ok()).map(|v| v.round().max(0.0) as u32);
        Some(Track { title, artist, playing: parts[2].trim() == "playing", duration_secs, elapsed_secs, artwork: None })
    }

    pub fn parse_media_control(json: &str) -> Option<Track> {
        let title = json_str(json, "title")?;
        let playing = json.contains("\"playing\":true") || json.contains("\"playing\": true");
        let artist = media_control_artist(json);
        let (title, artist) = clean_browser_meta(&title, &artist);
        let duration_secs = json_num(json, "duration");
        let elapsed_secs = json_num(json, "elapsedTimeNow").or_else(|| json_num(json, "elapsedTime"));
        let artwork = json_str(json, "artworkData").and_then(|b64| decode_base64(&b64.replace("\\/", "/")));
        Some(Track { title, artist, playing, duration_secs, elapsed_secs, artwork })
    }

    fn poll_media_control(&self) -> Option<Track> {
        let out = self.runner.run(media_control_bin(), &["get", "--now"]).ok()?;
        Self::parse_media_control(&out)
    }

    fn control_media_control(&self, action: MediaAction) -> Result<String, MediaError> {
        let cmd = match action {
            MediaAction::Toggle => "toggle-play-pause",
            MediaAction::Next => "next-track",
            MediaAction::Previous => "previous-track",
        };
        self.runner.run(media_control_bin(), &[cmd])?;
        Ok(format!("Now Playing: {cmd}"))
    }

    fn run_script(&self, script: &str) -> Result<String, MediaError> {
        self.runner.run("osascript", &["-e", script])
    }
}

impl<R: CommandRunner> MediaGateway for MacOsMedia<R> {
    fn control(&self, action: MediaAction) -> Result<String, MediaError> {
        let result = self.run_script(&self.script(action))?;
        if !result.is_empty() {
            return Ok(result);
        }
        self.control_media_control(action).map_err(|_| MediaError::NoPlayer)
    }

    fn poll(&self) -> Option<Track> {
        if let Some(track) = self.poll_media_control() {
            return Some(track);
        }
        let line = self.run_script(POLL_SCRIPT).ok()?;
        Self::parse_track(&line)
    }
}

fn action_verb(action: MediaAction) -> &'static str {
    match action {
        MediaAction::Toggle => "playpause",
        MediaAction::Next => "next track",
        MediaAction::Previous => "previous track",
    }
}

fn clean_browser_meta(raw_title: &str, raw_artist: &str) -> (String, String) {
    if let Some(t) = raw_title.strip_suffix(" - YouTube Music") {
        return (t.trim().into(), "YouTube Music".into());
    }
    if let Some(t) = raw_title.strip_suffix(" - YouTube") {
        return (t.trim().into(), "YouTube".into());
    }
    (raw_title.into(), raw_artist.into())
}

fn media_control_bin() -> &'static str {
    for p in ["/opt/homebrew/bin/media-control", "/usr/local/bin/media-control"] {
        if std::path::Path::new(p).exists() {
            return p;
        }
    }
    "media-control"
}

fn media_control_artist(json: &str) -> String {
    if let Some(a) = json_str(json, "artist").filter(|s| !s.is_empty()) {
        return a;
    }
    if let Some(a) = json_str(json, "album").filter(|s| !s.is_empty()) {
        return a;
    }
    if let Some(b) = json_str(json, "bundleIdentifier").and_then(|s| s.rsplit('.').next().map(str::to_string)) {
        return b;
    }
    "Now Playing".into()
}

fn json_num(json: &str, key: &str) -> Option<u32> {
    let pat = format!("\"{key}\":");
    let start = json.find(&pat)? + pat.len();
    let num: String = json[start..].trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    num.parse::<f64>().ok().map(|v| v.round().max(0.0) as u32)
}

fn json_str(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":");
    let start = json.find(&pat)? + pat.len();
    let inner = json[start..].trim_start().strip_prefix('"')?;
    let mut esc = false;
    for (i, ch) in inner.char_indices() {
        if !esc && ch == '"' {
            return Some(inner[..i].replace("\\\"", "\""));
        }
        esc = ch == '\\' && !esc;
    }
    None
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let (mut buf, mut bits) = (0u32, 0u8);
    for b in input.bytes().filter(|b| !b.is_ascii_whitespace() && *b != b'=') {
        let val = b64_val(b)?;
        buf = (buf << 6) | val as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Some(out)
}

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_youtube_browser_tab() {
        let track =
            MacOsMedia::<crate::SystemRunner>::parse_track("Lo-fi Beats - YouTube\tGoogle Chrome\tplaying\t240\t65.4")
                .unwrap();
        assert_eq!(track.duration_secs, Some(240));
        assert_eq!(track.elapsed_secs, Some(65));
    }

    #[test]
    fn parses_media_control_json() {
        let json = r#"{"title":"Bohemian \"Live\"","artist":"","bundleIdentifier":"com.aeri.Music","duration":433.0,"elapsedTimeNow":60.2,"artworkData":"AQID","playing":true}"#;
        let track = MacOsMedia::<crate::SystemRunner>::parse_media_control(json).unwrap();
        assert_eq!(track.duration_secs, Some(433));
        assert_eq!(track.elapsed_secs, Some(60));
        assert_eq!(track.artwork, Some(vec![1, 2, 3]));
    }
}
