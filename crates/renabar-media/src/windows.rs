use crate::port::{CommandRunner, MediaError, MediaGateway};
use renabar_core::{MediaAction, Track};

pub struct WindowsMedia<R: CommandRunner> {
    runner: R,
}

impl<R: CommandRunner> WindowsMedia<R> {
    pub fn new(runner: R) -> Self {
        Self { runner }
    }

    fn key(action: MediaAction) -> &'static str {
        match action {
            MediaAction::Toggle => "{MEDIA_PLAY_PAUSE}",
            MediaAction::Next => "{MEDIA_NEXT}",
            MediaAction::Previous => "{MEDIA_PREVIOUS}",
        }
    }

    fn script(action: MediaAction) -> String {
        format!(
            "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('{}')",
            Self::key(action)
        )
    }
}

impl<R: CommandRunner> MediaGateway for WindowsMedia<R> {
    fn control(&self, action: MediaAction) -> Result<String, MediaError> {
        self.runner.run("powershell", &["-NoProfile", "-Command", &Self::script(action)])
    }

    fn poll(&self) -> Option<Track> {
        None
    }
}
