#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod port;
mod runner;
#[cfg(target_os = "windows")]
mod windows;

pub use port::{Notification, Notifier, NotifyError, ShellRunner};
pub use runner::SystemShell;

#[cfg(target_os = "macos")]
pub fn platform_notifier() -> Box<dyn Notifier> {
    Box::new(macos::MacOsNotifier::new(SystemShell))
}

#[cfg(target_os = "linux")]
pub fn platform_notifier() -> Box<dyn Notifier> {
    Box::new(linux::LinuxNotifier::new(SystemShell))
}

#[cfg(target_os = "windows")]
pub fn platform_notifier() -> Box<dyn Notifier> {
    Box::new(windows::WindowsNotifier::new(SystemShell))
}
