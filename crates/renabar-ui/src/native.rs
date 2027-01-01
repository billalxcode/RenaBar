use crate::port::{UiError, WindowPort};
use renabar_core::PanelSize;
use tao::dpi::LogicalSize;
#[cfg(not(target_os = "macos"))]
use tao::dpi::PhysicalPosition;
use tao::event_loop::EventLoopWindowTarget;
use tao::window::{Window, WindowBuilder};

pub struct NativeWindow {
    inner: Window,
}

impl NativeWindow {
    pub fn create<T>(target: &EventLoopWindowTarget<T>, size: PanelSize) -> Result<Self, UiError> {
        let window = platform_builder(base_builder(size)).build(target).map_err(|e| UiError::Window(e.to_string()))?;
        apply_platform_window(&window);
        center_top(&window, size);
        Ok(Self { inner: window })
    }

    pub fn inner(&self) -> &Window {
        &self.inner
    }
}

impl WindowPort for NativeWindow {
    fn set_size(&self, size: PanelSize) {
        self.inner.set_inner_size(LogicalSize::new(size.width, size.height));
        center_top(&self.inner, size);
    }

    fn request_redraw(&self) {
        self.inner.request_redraw();
    }
}

fn base_builder(size: PanelSize) -> WindowBuilder {
    WindowBuilder::new()
        .with_title("RenaBar")
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top(true)
        .with_resizable(false)
        .with_inner_size(LogicalSize::new(size.width, size.height))
}

fn center_top(window: &Window, size: PanelSize) {
    #[cfg(target_os = "macos")]
    crate::macos::position_top_flush(window, size);
    #[cfg(not(target_os = "macos"))]
    center_top_fallback(window, size);
}

#[cfg(not(target_os = "macos"))]
fn center_top_fallback(window: &Window, size: PanelSize) {
    let Some(monitor) = window.current_monitor() else {
        return;
    };
    let scale = window.scale_factor();
    let phys_w = (size.width as f64 * scale).round() as i32;
    let x = monitor.position().x + (monitor.size().width as i32 - phys_w) / 2;
    let y = monitor.position().y + (36.0 * scale).round() as i32;
    window.set_outer_position(PhysicalPosition::new(x, y));
}

#[cfg(target_os = "macos")]
fn platform_builder(builder: WindowBuilder) -> WindowBuilder {
    builder
}

#[cfg(target_os = "windows")]
fn platform_builder(builder: WindowBuilder) -> WindowBuilder {
    use tao::platform::windows::WindowBuilderExtWindows;
    builder.with_skip_taskbar(true)
}

#[cfg(target_os = "linux")]
fn platform_builder(builder: WindowBuilder) -> WindowBuilder {
    use tao::platform::unix::WindowBuilderExtUnix;
    builder.with_skip_taskbar(true)
}

#[cfg(target_os = "macos")]
fn apply_platform_window(window: &Window) {
    crate::macos::configure_window(window);
}

#[cfg(not(target_os = "macos"))]
fn apply_platform_window(_window: &Window) {}
