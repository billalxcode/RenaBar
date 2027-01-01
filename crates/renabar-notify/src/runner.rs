use crate::port::{NotifyError, ShellRunner};
use std::process::Command;

pub struct SystemShell;

impl ShellRunner for SystemShell {
    fn run(&self, program: &str, args: &[&str]) -> Result<String, NotifyError> {
        let output = Command::new(program).args(args).output().map_err(|e| NotifyError::Command(e.to_string()))?;
        if !output.status.success() {
            return Err(NotifyError::Command(format!("{program} failed")));
        }
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }
}
