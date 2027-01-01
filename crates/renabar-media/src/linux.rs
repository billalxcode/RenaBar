use crate::port::{CommandRunner, MediaError, MediaGateway};
use renabar_core::{MediaAction, Track};

pub struct LinuxMedia<R: CommandRunner> {
    runner: R,
}

impl<R: CommandRunner> LinuxMedia<R> {
    pub fn new(runner: R) -> Self {
        Self { runner }
    }

    fn action_arg(action: MediaAction) -> &'static str {
        match action {
            MediaAction::Toggle => "play-pause",
            MediaAction::Next => "next",
            MediaAction::Previous => "previous",
        }
    }

    fn parse_track(line: &str) -> Option<Track> {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 3 {
            return None;
        }
        Some(Track { title: parts[0].into(), artist: parts[1].into(), playing: parts[2] == "Playing" })
    }
}

impl<R: CommandRunner> MediaGateway for LinuxMedia<R> {
    fn control(&self, action: MediaAction) -> Result<String, MediaError> {
        self.runner.run("playerctl", &[Self::action_arg(action)])
    }

    fn poll(&self) -> Option<Track> {
        let line = self.runner.run("playerctl", &["metadata", "--format", "{{title}}\t{{artist}}\t{{status}}"]).ok()?;
        Self::parse_track(&line)
    }
}
