use crate::controller::map_action;
use crate::wiring::production_ports;
use crate::worker::WorkerHandle;
use renabar_core::{Mode, Msg, PanelSize, State};
use renabar_ui::{ActionId, NativeWindow, Painter, WgpuPainter, WindowPort, hit_test, view_frame};
use std::error::Error;
use std::time::{Duration, Instant};
use tao::dpi::PhysicalPosition;
use tao::event::{ElementState, Event, KeyEvent, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopWindowTarget};
use tao::keyboard::KeyCode;
use tao::window::CursorIcon;

const FRAME_MS: Duration = Duration::from_millis(16);
const EQ_MS: Duration = Duration::from_millis(66);
const BG_MS: Duration = Duration::from_millis(42);
const PEEK_SECS: Duration = Duration::from_secs(4);

struct MorphState {
    current: f32,
    target: f32,
    last_tick: Instant,
}

impl MorphState {
    fn new() -> Self {
        Self { current: 0.0, target: 0.0, last_tick: Instant::now() }
    }

    fn set_target(&mut self, next: f32) {
        if (self.target - next).abs() > 0.01 {
            self.target = next;
            self.last_tick = Instant::now();
        }
    }

    fn is_animating(&self) -> bool {
        (self.current - self.target).abs() > 0.005
    }

    fn step(&mut self) -> bool {
        let dt = self.last_tick.elapsed().as_secs_f32().min(0.05);
        self.last_tick = Instant::now();
        let step = dt / 0.24;
        self.current = move_toward(self.current, self.target, step);
        !self.is_animating() && self.target == 0.0
    }
}

fn move_toward(cur: f32, target: f32, step: f32) -> f32 {
    if (cur - target).abs() <= step {
        return target;
    }
    if cur < target { cur + step } else { cur - step }
}

struct EqState {
    phase: f32,
    marquee: f32,
    bg_phase: f32,
    last_tick: Instant,
    last_bg: Instant,
    last_sec: Instant,
}

impl EqState {
    fn new() -> Self {
        let now = Instant::now();
        Self { phase: 0.0, marquee: 0.0, bg_phase: 0.0, last_tick: now, last_bg: now, last_sec: now }
    }
}

struct PeekState {
    deadline: Option<Instant>,
    hovered: bool,
}

impl PeekState {
    fn new() -> Self {
        Self { deadline: None, hovered: false }
    }

    fn arm(&mut self) {
        self.deadline = Some(Instant::now() + PEEK_SECS);
    }

    fn clear(&mut self) {
        self.deadline = None;
    }

    fn should_collapse(&self, mode: Mode) -> bool {
        !self.hovered && mode == Mode::Expanded && self.deadline.is_some_and(|d| Instant::now() >= d)
    }
}

struct SwipeState {
    prev: usize,
    current: usize,
    progress: f32,
    dir: f32,
    last_tick: Instant,
    accum_x: f32,
    drag_start_x: Option<f64>,
    drag_swiped: bool,
}

impl SwipeState {
    fn new() -> Self {
        Self {
            prev: 0,
            current: 0,
            progress: 1.0,
            dir: 1.0,
            last_tick: Instant::now(),
            accum_x: 0.0,
            drag_start_x: None,
            drag_swiped: false,
        }
    }

    fn sync_page(&mut self, next: usize, dir_hint: Option<f32>) {
        if next != self.current {
            self.dir = dir_hint.unwrap_or(if next > self.current { 1.0 } else { -1.0 });
            self.prev = self.current;
            self.current = next;
            self.progress = 0.0;
            self.last_tick = Instant::now();
        }
    }

    fn is_animating(&self) -> bool {
        self.progress < 1.0
    }

    fn step(&mut self) {
        let dt = self.last_tick.elapsed().as_secs_f32().min(0.05);
        self.last_tick = Instant::now();
        self.progress = (self.progress + dt / 0.22).min(1.0);
    }
}

pub struct Runtime {
    window: NativeWindow,
    painter: WgpuPainter,
    state: State,
    worker: WorkerHandle,
    cursor: PhysicalPosition<f64>,
    size: PanelSize,
    morph: MorphState,
    eq: EqState,
    peek: PeekState,
    swipe: SwipeState,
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
        crate::telemetry::spawn(event_loop.create_proxy());
        Ok(Self::init(window, painter, worker, size))
    }

    fn init(window: NativeWindow, painter: WgpuPainter, worker: WorkerHandle, size: PanelSize) -> Self {
        let cursor = PhysicalPosition::new(0.0, 0.0);
        let (morph, eq, peek, swipe) = (MorphState::new(), EqState::new(), PeekState::new(), SwipeState::new());
        Self { window, painter, state: State::default(), worker, cursor, size, morph, eq, peek, swipe, dirty: true }
    }

    fn handle(&mut self, event: Event<Msg>, control: &mut ControlFlow) {
        match event {
            Event::WindowEvent { event, .. } => self.window_event(event, control),
            Event::UserEvent(msg) => self.apply_msg(msg),
            Event::RedrawRequested(_) => self.redraw(),
            Event::MainEventsCleared => self.on_tick(control),
            _ => {}
        }
    }

    fn window_event(&mut self, event: WindowEvent, control: &mut ControlFlow) {
        match event {
            WindowEvent::CloseRequested => *control = ControlFlow::Exit,
            WindowEvent::Resized(size) => self.on_resize(size.width, size.height),
            WindowEvent::CursorMoved { position, .. } => self.on_cursor_moved(position),
            WindowEvent::CursorEntered { .. } => self.peek.hovered = true,
            WindowEvent::CursorLeft { .. } => self.on_cursor_left(),
            WindowEvent::MouseWheel { delta, phase, .. } => self.on_wheel(delta, phase),
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => self.on_mouse_left(state),
            WindowEvent::KeyboardInput { event, .. } => self.key(&event),
            _ => {}
        }
    }

    fn on_resize(&mut self, width: u32, height: u32) {
        self.painter.resize_physical(width, height);
        self.dirty = true;
    }

    fn on_cursor_moved(&mut self, position: PhysicalPosition<f64>) {
        self.cursor = position;
        if self.state.mode == Mode::Expanded && self.peek.hovered {
            self.dirty = true;
        }
        let Some(start_x) = self.swipe.drag_start_x else { return };
        let dx = (position.x - start_x) / self.window.inner().scale_factor();
        if dx <= -28.0 {
            self.finish_drag(Msg::NextPage);
        } else if dx >= 28.0 {
            self.finish_drag(Msg::PrevPage);
        }
    }

    fn finish_drag(&mut self, msg: Msg) {
        self.swipe.drag_start_x = None;
        self.swipe.drag_swiped = true;
        self.window.inner().set_cursor_icon(CursorIcon::Default);
        self.peek.clear();
        self.apply_msg(msg);
    }

    fn on_mouse_left(&mut self, state: ElementState) {
        if self.state.mode == Mode::Compact {
            if state == ElementState::Pressed {
                self.click();
            }
            return;
        }
        self.on_expanded_mouse(state);
    }

    fn on_expanded_mouse(&mut self, state: ElementState) {
        if state == ElementState::Pressed {
            self.swipe.drag_start_x = Some(self.cursor.x);
            self.swipe.drag_swiped = false;
            self.window.inner().set_cursor_icon(CursorIcon::Grabbing);
            return;
        }
        self.swipe.drag_start_x = None;
        self.window.inner().set_cursor_icon(CursorIcon::Default);
        if !self.swipe.drag_swiped {
            self.click();
        }
    }

    fn on_cursor_left(&mut self) {
        self.peek.hovered = false;
        self.swipe.drag_start_x = None;
        self.window.inner().set_cursor_icon(CursorIcon::Default);
        if self.peek.deadline.is_some() {
            self.peek.arm();
        }
    }

    fn on_wheel(&mut self, delta: MouseScrollDelta, phase: TouchPhase) {
        if self.state.mode != Mode::Expanded || self.swipe.is_animating() {
            return;
        }
        if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            self.swipe.accum_x = 0.0;
            return;
        }
        self.swipe.accum_x += wheel_dx(delta);
        self.try_swipe_page();
    }

    fn try_swipe_page(&mut self) {
        if self.swipe.accum_x <= -32.0 {
            self.swipe.accum_x = 0.0;
            self.apply_msg(Msg::NextPage);
        } else if self.swipe.accum_x >= 32.0 {
            self.swipe.accum_x = 0.0;
            self.apply_msg(Msg::PrevPage);
        }
    }

    fn on_tick(&mut self, control: &mut ControlFlow) {
        if self.peek.should_collapse(self.state.mode) {
            self.peek.clear();
            self.apply_msg(Msg::Collapse);
        }
        *control = self.next_control_flow();
        self.request_if_dirty();
    }

    fn next_control_flow(&mut self) -> ControlFlow {
        if self.morph.is_animating() {
            return self.step_morph();
        }
        if self.swipe.is_animating() {
            self.swipe.step();
            self.dirty = true;
            return ControlFlow::WaitUntil(Instant::now() + FRAME_MS);
        }
        if self.tick_equalizer() | self.tick_backdrop() {
            return ControlFlow::WaitUntil(Instant::now() + BG_MS);
        }
        self.idle_control_flow()
    }

    fn tick_backdrop(&mut self) -> bool {
        if self.state.mode != Mode::Expanded {
            return false;
        }
        if self.eq.last_bg.elapsed() >= BG_MS {
            self.eq.bg_phase = (self.eq.bg_phase + 0.03) % std::f32::consts::TAU;
            self.eq.last_bg = Instant::now();
            self.dirty = true;
        }
        true
    }

    fn idle_control_flow(&self) -> ControlFlow {
        if self.peek.hovered {
            return ControlFlow::Wait;
        }
        self.peek.deadline.map_or(ControlFlow::Wait, ControlFlow::WaitUntil)
    }

    fn step_morph(&mut self) -> ControlFlow {
        if self.morph.step() {
            self.set_window_size(PanelSize::COMPACT);
        }
        self.dirty = true;
        ControlFlow::WaitUntil(Instant::now() + FRAME_MS)
    }

    fn tick_equalizer(&mut self) -> bool {
        let on_media = self.state.mode == Mode::Compact || self.state.page == 0;
        if !self.state.track.playing || !on_media {
            return false;
        }
        if self.eq.last_tick.elapsed() >= EQ_MS {
            self.eq.phase = (self.eq.phase + 0.35) % std::f32::consts::TAU;
            self.eq.marquee = (self.eq.marquee + 0.012) % 1.0;
            self.eq.last_tick = Instant::now();
            self.dirty = true;
        }
        self.tick_track_second();
        true
    }

    fn tick_track_second(&mut self) {
        if self.eq.last_sec.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.eq.last_sec = Instant::now();
        if let Some(e) = self.state.track.elapsed_secs.as_mut() {
            let cap = self.state.track.duration_secs.unwrap_or(u32::MAX);
            *e = (*e + 1).min(cap);
            self.dirty = true;
        }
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
        let msg = match event.physical_key {
            KeyCode::Escape => Msg::Collapse,
            KeyCode::Space | KeyCode::Enter => Msg::Toggle,
            KeyCode::ArrowRight if self.state.mode == Mode::Expanded => Msg::NextPage,
            KeyCode::ArrowLeft if self.state.mode == Mode::Expanded => Msg::PrevPage,
            _ => return,
        };
        self.peek.clear();
        self.apply_msg(msg);
    }

    fn dispatch(&mut self, action: ActionId) {
        self.peek.clear();
        self.apply_msg(map_action(action));
    }

    fn apply_msg(&mut self, msg: Msg) {
        let dir_hint = msg_dir(&msg);
        self.on_before_update(&msg);
        let intent = self.state.update(msg);
        self.swipe.sync_page(self.state.page, dir_hint);
        self.worker.send(intent);
        self.dirty = true;
        self.sync_size();
    }

    fn on_before_update(&mut self, msg: &Msg) {
        if matches!(msg, Msg::PushNote(_)) {
            self.peek.arm();
            let _ = self.state.update(Msg::SelectPage(1));
        } else if matches!(msg, Msg::TrackResult(_)) {
            self.eq.last_sec = Instant::now();
        }
    }

    fn sync_size(&mut self) {
        let expanded = self.state.mode == Mode::Expanded;
        self.morph.set_target(if expanded { 1.0 } else { 0.0 });
        if expanded {
            self.set_window_size(PanelSize::EXPANDED);
        }
    }

    fn set_window_size(&mut self, next: PanelSize) {
        if next == self.size {
            return;
        }
        self.size = next;
        self.window.set_size(next);
    }

    fn redraw(&mut self) {
        self.dirty = false;
        let mut frame = view_frame(&self.state);
        (frame.morph, frame.eq_phase, frame.marquee_phase) = (self.morph.current, self.eq.phase, self.eq.marquee);
        (frame.prev_page, frame.swipe_progress, frame.swipe_dir) =
            (self.swipe.prev, self.swipe.progress, self.swipe.dir);
        (frame.bg_phase, frame.cursor) = (self.eq.bg_phase, self.logical_cursor());
        if self.morph.is_animating() {
            frame.size = self.size;
        }
        let _ = self.painter.paint(&frame);
    }

    fn logical_cursor(&self) -> Option<(f32, f32)> {
        if !self.peek.hovered {
            return None;
        }
        let s = self.window.inner().scale_factor();
        Some(((self.cursor.x / s) as f32, (self.cursor.y / s) as f32))
    }
}

fn msg_dir(msg: &Msg) -> Option<f32> {
    match msg {
        Msg::NextPage => Some(1.0),
        Msg::PrevPage => Some(-1.0),
        _ => None,
    }
}

fn wheel_dx(delta: MouseScrollDelta) -> f32 {
    match delta {
        MouseScrollDelta::PixelDelta(p) => p.x as f32,
        MouseScrollDelta::LineDelta(x, _) => x * 24.0,
        _ => 0.0,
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
