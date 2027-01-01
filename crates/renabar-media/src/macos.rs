use crate::port::{CommandRunner, MediaError, MediaGateway};
use renabar_core::{MediaAction, Track};

const POLL_SCRIPT: &str = r#"
if application "Spotify" is running then
    tell application "Spotify"
        if player state is not stopped then return (name of current track) & tab & (artist of current track) & tab & (player state as text)
    end tell
end if
if application "Music" is running then
    tell application "Music"
        if player state is not stopped then return (name of current track) & tab & (artist of current track) & tab & (player state as text)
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
        Some(Track { title, artist, playing: parts[2].trim() == "playing" })
    }

    pub fn parse_media_control(json: &str) -> Option<Track> {
        let title = json_str(json, "title")?;
        let playing = json.contains("\"playing\":true") || json.contains("\"playing\": true");
        let artist = json_str(json, "artist").filter(|s| !s.is_empty()).unwrap_or_else(|| "Now Playing".into());
        let (title, artist) = clean_browser_meta(&title, &artist);
        Some(Track { title, artist, playing })
    }

    fn poll_media_control(&self) -> Option<Track> {
        let out = self.runner.run("media-control", &["get"]).ok()?;
        Self::parse_media_control(&out)
    }

    fn control_media_control(&self, action: MediaAction) -> Result<String, MediaError> {
        let cmd = match action {
            MediaAction::Toggle => "toggle-play-pause",
            MediaAction::Next => "next",
            MediaAction::Previous => "previous",
        };
        self.runner.run("media-control", &[cmd])?;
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

fn json_str(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\":");
    let start = json.find(&pat)? + pat.len();
    let rest = json[start..].trim_start();
    let inner = rest.strip_prefix('"')?;
    let end = inner.find('"')?;
    Some(inner[..end].replace("\\\"", "\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_youtube_browser_tab() {
        let track =
            MacOsMedia::<crate::SystemRunner>::parse_track("Lo-fi Beats - YouTube\tGoogle Chrome\tplaying").unwrap();
        assert_eq!(track, Track { title: "Lo-fi Beats".into(), artist: "YouTube".into(), playing: true });
    }

    #[test]
    fn parses_media_control_json() {
        let json = r#"{"title":"Bohemian Rhapsody","artist":"Queen","playing":true}"#;
        let track = MacOsMedia::<crate::SystemRunner>::parse_media_control(json).unwrap();
        assert_eq!(track, Track { title: "Bohemian Rhapsody".into(), artist: "Queen".into(), playing: true });
    }
}
