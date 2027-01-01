use crate::controller::Controller;
use crate::wiring::production_ports;
use renabar_core::PanelSize;
use renabar_ui::{NativeWindow, Painter, WgpuPainter, WindowPort, hit_test, view_frame};
use std::error::Error;
use tao::dpi::PhysicalPosition;
use tao::event::{ElementState, Event, MouseButton, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder};

pub struct Runtime {
    window: NativeWindow,
    painter: WgpuPainter,
    controller: Controller,
    cursor: PhysicalPosition<f64>,
    size: PanelSize,
}

impl Runtime {
    pub fn run() -> Result<(), Box<dyn Error>> {
        let mut event_loop = EventLoopBuilder::new().build();
        configure_activation(&mut event_loop);
        let mut runtime = Runtime::new(&event_loop)?;
        event_loop.run(move |event, _target, control| runtime.handle(event, control))
    }

    fn new(target: &tao::event_loop::EventLoopWindowTarget<()>) -> Result<Self, Box<dyn Error>> {
        let size = PanelSize::COMPACT;
        let window = NativeWindow::create(target, size)?;
        let painter = WgpuPainter::new(window.inner(), (size.width, size.height))?;
        let ports = production_ports();
        let controller = Controller::new(ports.media, ports.notifier);
        Ok(Self { window, painter, controller, cursor: PhysicalPosition::new(0.0, 0.0), size })
    }

    fn handle(&mut self, event: Event<()>, control: &mut ControlFlow) {
        match event {
            Event::WindowEvent { event, .. } => self.window_event(event, control),
            Event::RedrawRequested(_) => self.redraw(),
            Event::MainEventsCleared => self.window.request_redraw(),
            _ => {}
        }
    }

    fn window_event(&mut self, event: WindowEvent, control: &mut ControlFlow) {
        match event {
            WindowEvent::CloseRequested => *control = ControlFlow::Exit,
            WindowEvent::Resized(size) => self.painter.resize_physical(size.width, size.height),
            WindowEvent::CursorMoved { position, .. } => self.cursor = position,
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => self.click(),
            _ => {}
        }
    }

    fn click(&mut self) {
        let scale = self.window.inner().scale_factor();
        let x = (self.cursor.x / scale) as f32;
        let y = (self.cursor.y / scale) as f32;
        let frame = view_frame(self.controller.state());
        let Some(action) = hit_test(&frame, x, y) else {
            return;
        };
        self.controller.handle(action);
        self.sync_size();
    }

    fn sync_size(&mut self) {
        let next = self.controller.state().size();
        if next == self.size {
            return;
        }
        self.size = next;
        self.window.set_size(next);
    }

    fn redraw(&mut self) {
        let frame = view_frame(self.controller.state());
        let _ = self.painter.paint(&frame);
    }
}

#[cfg(target_os = "macos")]
fn configure_activation(event_loop: &mut EventLoop<()>) {
    use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
    event_loop.set_activation_policy(ActivationPolicy::Accessory);
}

#[cfg(not(target_os = "macos"))]
fn configure_activation(_event_loop: &mut EventLoop<()>) {}
