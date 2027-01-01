use thiserror::Error;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Notification {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Error)]
pub enum NotifyError {
    #[error("notification command failed: {0}")]
    Command(String),
}

pub trait ShellRunner: Send + Sync {
    fn run(&self, program: &str, args: &[&str]) -> Result<String, NotifyError>;
}

pub trait Notifier: Send + Sync {
    fn notify(&self, note: &Notification) -> Result<(), NotifyError>;
}
