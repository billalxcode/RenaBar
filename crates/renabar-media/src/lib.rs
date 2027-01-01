#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod port;
mod runner;
#[cfg(target_os = "windows")]
mod windows;

pub use port::{CommandRunner, MediaError, MediaGateway};
pub use runner::SystemRunner;

#[cfg(target_os = "macos")]
pub fn platform_media() -> Box<dyn MediaGateway> {
    Box::new(macos::MacOsMedia::new(SystemRunner))
}

#[cfg(target_os = "linux")]
pub fn platform_media() -> Box<dyn MediaGateway> {
    Box::new(linux::LinuxMedia::new(SystemRunner))
}

#[cfg(target_os = "windows")]
pub fn platform_media() -> Box<dyn MediaGateway> {
    Box::new(windows::WindowsMedia::new(SystemRunner))
}
