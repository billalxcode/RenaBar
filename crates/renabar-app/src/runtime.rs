use crate::controller::map_action;
use crate::wiring::production_ports;
use crate::worker::WorkerHandle;
use renabar_core::{Msg, PanelSize, State};
use renabar_ui::{ActionId, NativeWindow, Painter, WgpuPainter, WindowPort, hit_test, view_frame};
use std::error::Error;
use tao::dpi::PhysicalPosition;
use tao::event::{ElementState, Event, KeyEvent, MouseButton, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopWindowTarget};
use tao::keyboard::KeyCode;

pub struct Runtime {
    window: NativeWindow,
    painter: WgpuPainter,
    state: State,
    worker: WorkerHandle,
    cursor: PhysicalPosition<f64>,
    size: PanelSize,
    dirty: bool,
}

impl Runtime {
    pub fn run() -> Result<(), Box<dyn Error>> {
        let mut event_loop = EventLoopBuilder::<Msg>::with_user_event().build();
        configure_activation(&mut event_loop);
        let mut runtime = Runtime::new(&event_loop)?;
        event_loop.run(move |event, _target, control| runtime.handle(event, control))
    }

    fn new(event_loop: &EventLoop<Msg>) -> Result<Self, Box<dyn Error>> {
        let size = PanelSize::COMPACT;
        let window = create_window(event_loop, size)?;
        let painter = WgpuPainter::new(window.inner(), (size.width, size.height))?;
        let worker = WorkerHandle::spawn(production_ports(), event_loop.create_proxy());
        crate::feed::spawn(event_loop.create_proxy());
        Ok(Self::init(window, painter, worker, size))
    }

    fn init(window: NativeWindow, painter: WgpuPainter, worker: WorkerHandle, size: PanelSize) -> Self {
        Self {
            window,
            painter,
            state: State::default(),
            worker,
            cursor: PhysicalPosition::new(0.0, 0.0),
            size,
            dirty: true,
        }
    }

    fn handle(&mut self, event: Event<Msg>, control: &mut ControlFlow) {
        match event {
            Event::WindowEvent { event, .. } => self.window_event(event, control),
            Event::UserEvent(msg) => self.apply_msg(msg),
            Event::RedrawRequested(_) => self.redraw(),
            Event::MainEventsCleared => self.request_if_dirty(),
            _ => {}
        }
    }

    fn window_event(&mut self, event: WindowEvent, control: &mut ControlFlow) {
        match event {
            WindowEvent::CloseRequested => *control = ControlFlow::Exit,
            WindowEvent::Resized(size) => self.on_resize(size.width, size.height),
            WindowEvent::CursorMoved { position, .. } => self.cursor = position,
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => self.click(),
            WindowEvent::KeyboardInput { event, .. } => self.key(&event),
            _ => {}
        }
    }

    fn on_resize(&mut self, width: u32, height: u32) {
        self.painter.resize_physical(width, height);
        self.dirty = true;
    }

    fn request_if_dirty(&self) {
        if self.dirty {
            self.window.request_redraw();
        }
    }

    fn click(&mut self) {
        let scale = self.window.inner().scale_factor();
        let x = (self.cursor.x / scale) as f32;
        let y = (self.cursor.y / scale) as f32;
        let frame = view_frame(&self.state);
        if let Some(action) = hit_test(&frame, x, y) {
            self.dispatch(action);
        }
    }

    fn key(&mut self, event: &KeyEvent) {
        if event.state != ElementState::Pressed {
            return;
        }
        let action = match event.physical_key {
            KeyCode::Escape => ActionId::Collapse,
            KeyCode::Space | KeyCode::Enter => ActionId::Toggle,
            _ => return,
        };
        self.dispatch(action);
    }

    fn dispatch(&mut self, action: ActionId) {
        self.apply_msg(map_action(action));
    }

    fn apply_msg(&mut self, msg: Msg) {
        let intent = self.state.update(msg);
        self.worker.send(intent);
        self.dirty = true;
        self.sync_size();
    }

    fn sync_size(&mut self) {
        let next = self.state.size();
        if next == self.size {
            return;
        }
        self.size = next;
        self.window.set_size(next);
    }

    fn redraw(&mut self) {
        self.dirty = false;
        let frame = view_frame(&self.state);
        let _ = self.painter.paint(&frame);
    }
}

fn create_window(target: &EventLoopWindowTarget<Msg>, size: PanelSize) -> Result<NativeWindow, Box<dyn Error>> {
    Ok(NativeWindow::create(target, size)?)
}

#[cfg(target_os = "macos")]
fn configure_activation<T>(event_loop: &mut EventLoop<T>) {
    use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
    event_loop.set_activation_policy(ActivationPolicy::Accessory);
}

#[cfg(not(target_os = "macos"))]
fn configure_activation<T>(_event_loop: &mut EventLoop<T>) {}
