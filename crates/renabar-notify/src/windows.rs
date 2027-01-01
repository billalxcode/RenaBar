use crate::port::{Notification, Notifier, NotifyError, ShellRunner};

pub struct WindowsNotifier<S: ShellRunner> {
    shell: S,
}

impl<S: ShellRunner> WindowsNotifier<S> {
    pub fn new(shell: S) -> Self {
        Self { shell }
    }

    fn script(note: &Notification) -> String {
        format!(
            "Add-Type -AssemblyName System.Windows.Forms; $n = New-Object System.Windows.Forms.NotifyIcon; $n.Icon = [System.Drawing.SystemIcons]::Information; $n.Visible = $true; $n.ShowBalloonTip(5000, '{}', '{}', [System.Windows.Forms.ToolTipIcon]::Info)",
            note.title.replace('\'', "''"),
            note.body.replace('\'', "''")
        )
    }
}

impl<S: ShellRunner> Notifier for WindowsNotifier<S> {
    fn notify(&self, note: &Notification) -> Result<(), NotifyError> {
        self.shell.run("powershell", &["-NoProfile", "-Command", &Self::script(note)])?;
        Ok(())
    }
}
