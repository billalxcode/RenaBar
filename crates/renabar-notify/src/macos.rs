use crate::port::{Notification, Notifier, NotifyError, ShellRunner};

pub struct MacOsNotifier<S: ShellRunner> {
    shell: S,
}

impl<S: ShellRunner> MacOsNotifier<S> {
    pub fn new(shell: S) -> Self {
        Self { shell }
    }

    fn escape(text: &str) -> String {
        text.replace('\\', "\\\\").replace('"', "\\\"")
    }

    fn script(note: &Notification) -> String {
        let title = Self::escape(&note.title);
        let body = Self::escape(&note.body);
        format!("display notification \"{body}\" with title \"{title}\"")
    }
}

impl<S: ShellRunner> Notifier for MacOsNotifier<S> {
    fn notify(&self, note: &Notification) -> Result<(), NotifyError> {
        self.shell.run("osascript", &["-e", &Self::script(note)])?;
        Ok(())
    }
}
