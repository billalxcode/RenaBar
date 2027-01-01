use crate::port::{CommandRunner, MediaError};
use std::process::Command;

pub struct SystemRunner;

impl CommandRunner for SystemRunner {
    fn run(&self, program: &str, args: &[&str]) -> Result<String, MediaError> {
        let output = Command::new(program).args(args).output().map_err(|e| MediaError::Command(e.to_string()))?;
        if !output.status.success() {
            return Err(MediaError::Command(format!("{program} exited unsuccessfully")));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}
