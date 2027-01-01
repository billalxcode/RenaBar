use crate::port::{CommandRunner, MediaError, MediaGateway};
use renabar_core::{MediaAction, Track};

pub struct MacOsMedia<R: CommandRunner> {
    runner: R,
}

impl<R: CommandRunner> MacOsMedia<R> {
    pub fn new(runner: R) -> Self {
        Self { runner }
    }

    fn script(&self, action: MediaAction) -> String {
        let verb = match action {
            MediaAction::Toggle => "playpause",
            MediaAction::Next => "next track",
            MediaAction::Previous => "previous track",
        };
        format!(
            "set a to \"\"\nif application \"Spotify\" is running then\nset a to \"Spotify\"\nelse if application \"Music\" is running then\nset a to \"Music\"\nend if\nif a is \"\" then return \"No player running\"\ntell application a to {verb}\nreturn a & \": {verb}\""
        )
    }

    fn poll_script(&self) -> &'static str {
        "if application \"Spotify\" is running then\ntell application \"Spotify\" to return (name of current track) & tab & (artist of current track) & tab & (player state as text)\nend if\nif application \"Music\" is running then\ntell application \"Music\" to return (name of current track) & tab & (artist of current track) & tab & (player state as text)\nend if\nreturn \"\""
    }

    fn parse_track(line: &str) -> Option<Track> {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 3 {
            return None;
        }
        Some(Track {
            title: parts[0].trim().into(),
            artist: parts[1].trim().into(),
            playing: parts[2].trim() == "playing",
        })
    }

    fn run_script(&self, script: &str) -> Result<String, MediaError> {
        self.runner.run("osascript", &["-e", script])
    }
}

impl<R: CommandRunner> MediaGateway for MacOsMedia<R> {
    fn control(&self, action: MediaAction) -> Result<String, MediaError> {
        let result = self.run_script(&self.script(action))?;
        if result.is_empty() {
            return Err(MediaError::NoPlayer);
        }
        Ok(result)
    }

    fn poll(&self) -> Option<Track> {
        let line = self.run_script(self.poll_script()).ok()?;
        Self::parse_track(&line)
    }
}
