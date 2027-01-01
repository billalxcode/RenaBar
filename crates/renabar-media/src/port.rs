use renabar_core::{MediaAction, Track};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum MediaError {
    #[error("no media player is running")]
    NoPlayer,
    #[error("media command failed: {0}")]
    Command(String),
}

pub trait CommandRunner: Send + Sync {
    fn run(&self, program: &str, args: &[&str]) -> Result<String, MediaError>;
}

pub trait MediaGateway: Send + Sync {
    fn control(&self, action: MediaAction) -> Result<String, MediaError>;
    fn poll(&self) -> Option<Track>;
}
