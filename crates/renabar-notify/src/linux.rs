use crate::port::{Notification, Notifier, NotifyError, ShellRunner};

pub struct LinuxNotifier<S: ShellRunner> {
    shell: S,
}

impl<S: ShellRunner> LinuxNotifier<S> {
    pub fn new(shell: S) -> Self {
        Self { shell }
    }
}

impl<S: ShellRunner> Notifier for LinuxNotifier<S> {
    fn notify(&self, note: &Notification) -> Result<(), NotifyError> {
        self.shell.run("notify-send", &[&note.title, &note.body])?;
        Ok(())
    }
}
