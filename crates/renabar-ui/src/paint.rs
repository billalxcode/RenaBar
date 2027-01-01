use crate::port::{Painter, UiError, ViewFrame};
use crate::text::TextRenderer;
use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use tao::window::Window;
use wgpu::{BindGroup, ColorTargetState, FragmentState, RenderPipeline, ShaderModule, TextureView, VertexState};

const SHADER: &str = r#"
struct VOut { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs(@builtin(vertex_index) i: u32) -> VOut {
    var p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    var o: VOut;
    o.pos = vec4<f32>(p[i], 0.0, 1.0);
    o.uv = vec2<f32>((p[i].x + 1.0) * 0.5, (1.0 - p[i].y) * 0.5);
    return o;
}
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
@fragment fn fs(v: VOut) -> @location(0) vec4<f32> {
    return textureSample(tex, samp, v.uv);
}
"#;

pub struct WgpuPainter {
    gpu: GpuCore,
    text: TextRenderer,
}

struct GpuCore {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: RenderPipeline,
    bind_group: BindGroup,
    texture: wgpu::Texture,
    sampler: wgpu::Sampler,
}

struct GpuInit {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
}

impl WgpuPainter {
    pub fn new(window: &Window, logical: (u32, u32)) -> Result<Self, UiError> {
        let gpu = GpuCore::new(window, logical)?;
        let text = TextRenderer::new();
        Ok(Self { gpu, text })
    }

    pub fn resize_physical(&mut self, width: u32, height: u32) {
        self.gpu.resize(width, height);
    }
}

impl Painter for WgpuPainter {
    fn paint(&mut self, frame: &ViewFrame) -> Result<(), UiError> {
        let pixmap = crate::widgets::render_live(frame, &mut self.text);
        let dims = (pixmap.width(), pixmap.height());
        self.gpu.ensure_texture(dims);
        self.gpu.upload(&pixmap);
        let Some(output) = self.gpu.acquire() else { return Ok(()) };
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.gpu.render_pass(&view)?;
        self.gpu.queue.present(output);
        Ok(())
    }
}

impl GpuCore {
    fn new(window: &Window, logical: (u32, u32)) -> Result<Self, UiError> {
        let init = init_gpu(window, logical)?;
        let sampler = init.device.create_sampler(&wgpu::SamplerDescriptor::default());
        let texture = make_texture(&init.device, render_dims(logical));
        let (pipeline, bind_group) = pipeline_resources(&init.device, init.config.format, &texture, &sampler);
        let GpuInit { surface, device, queue, config } = init;
        Ok(Self { surface, device, queue, config, pipeline, bind_group, texture, sampler })
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    fn ensure_texture(&mut self, logical: (u32, u32)) {
        if self.texture.width() == logical.0 && self.texture.height() == logical.1 {
            return;
        }
        self.texture = make_texture(&self.device, logical);
        let view = self.texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.bind_group = build_bind_group(&self.device, &self.pipeline, &view, &self.sampler);
    }

    fn upload(&self, pixmap: &tiny_skia::Pixmap) {
        let (w, h) = (pixmap.width(), pixmap.height());
        self.queue.write_texture(tex_info(&self.texture), pixmap.data(), data_layout(w, h), extent(w, h));
    }

    fn acquire(&self) -> Option<wgpu::SurfaceTexture> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => Some(t),
            _ => None,
        }
    }

    fn render_pass(&self, view: &TextureView) -> Result<(), UiError> {
        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let attachments = [Some(color_attachment(view))];
        let mut pass = encoder.begin_render_pass(&pass_descriptor(&attachments));
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        self.queue.submit([encoder.finish()]);
        Ok(())
    }
}

fn init_gpu(window: &Window, logical: (u32, u32)) -> Result<GpuInit, UiError> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let surface = create_surface(&instance, window)?;
    let adapter = request_adapter(&instance, &surface)?;
    let (device, queue) = request_device(&adapter)?;
    let config = build_config(&surface, &adapter, window, logical);
    surface.configure(&device, &config);
    Ok(GpuInit { surface, device, queue, config })
}

fn pass_descriptor<'a>(
    attachments: &'a [Option<wgpu::RenderPassColorAttachment<'a>>],
) -> wgpu::RenderPassDescriptor<'a> {
    wgpu::RenderPassDescriptor {
        label: Some("island"),
        color_attachments: attachments,
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    }
}

fn color_attachment(view: &TextureView) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view,
        resolve_target: None,
        ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
        depth_slice: None,
    }
}

fn create_surface(instance: &wgpu::Instance, window: &Window) -> Result<wgpu::Surface<'static>, UiError> {
    let display = window.display_handle().map_err(|e| UiError::Window(e.to_string()))?;
    let handle = window.window_handle().map_err(|e| UiError::Window(e.to_string()))?;
    let target = wgpu::SurfaceTargetUnsafe::RawHandle {
        raw_display_handle: Some(display.as_raw()),
        raw_window_handle: handle.as_raw(),
    };
    unsafe { instance.create_surface_unsafe(target) }.map_err(|e| UiError::Graphics(e.to_string()))
}

fn request_adapter(instance: &wgpu::Instance, surface: &wgpu::Surface) -> Result<wgpu::Adapter, UiError> {
    pollster::block_on(
        instance
            .request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: Some(surface), ..Default::default() }),
    )
    .map_err(|e| UiError::Graphics(e.to_string()))
}

fn request_device(adapter: &wgpu::Adapter) -> Result<(wgpu::Device, wgpu::Queue), UiError> {
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        .map_err(|e| UiError::Graphics(e.to_string()))
}

fn build_config(
    surface: &wgpu::Surface,
    adapter: &wgpu::Adapter,
    window: &Window,
    logical: (u32, u32),
) -> wgpu::SurfaceConfiguration {
    let caps = surface.get_capabilities(adapter);
    let (w, h) = physical_size(logical, window.scale_factor());
    surface_config(&caps, w, h)
}

fn surface_config(caps: &wgpu::SurfaceCapabilities, w: u32, h: u32) -> wgpu::SurfaceConfiguration {
    wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: pick_format(caps),
        color_space: wgpu::SurfaceColorSpace::Auto,
        width: w,
        height: h,
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: pick_alpha(caps),
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    }
}

fn render_dims(logical: (u32, u32)) -> (u32, u32) {
    (logical.0 * 2, logical.1 * 2)
}

fn physical_size(logical: (u32, u32), scale: f64) -> (u32, u32) {
    let w = (logical.0 as f64 * scale).round() as u32;
    let h = (logical.1 as f64 * scale).round() as u32;
    (w.max(1), h.max(1))
}

fn pick_format(caps: &wgpu::SurfaceCapabilities) -> wgpu::TextureFormat {
    caps.formats.iter().copied().find(|f| !f.has_srgb_suffix()).unwrap_or(caps.formats[0])
}

fn pick_alpha(caps: &wgpu::SurfaceCapabilities) -> wgpu::CompositeAlphaMode {
    caps.alpha_modes
        .iter()
        .copied()
        .find(|m| *m == wgpu::CompositeAlphaMode::PreMultiplied)
        .unwrap_or(wgpu::CompositeAlphaMode::Auto)
}

fn make_texture(device: &wgpu::Device, size: (u32, u32)) -> wgpu::Texture {
    device.create_texture(&texture_descriptor(size))
}

fn texture_descriptor(size: (u32, u32)) -> wgpu::TextureDescriptor<'static> {
    wgpu::TextureDescriptor {
        label: Some("island-frame"),
        size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    }
}

fn tex_info(texture: &wgpu::Texture) -> wgpu::TexelCopyTextureInfo<'_> {
    wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All }
}

fn data_layout(w: u32, h: u32) -> wgpu::TexelCopyBufferLayout {
    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * w), rows_per_image: Some(h) }
}

fn extent(w: u32, h: u32) -> wgpu::Extent3d {
    wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }
}

fn pipeline_resources(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    texture: &wgpu::Texture,
    sampler: &wgpu::Sampler,
) -> (RenderPipeline, BindGroup) {
    let pipeline = build_pipeline(device, format);
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let bind_group = build_bind_group(device, &pipeline, &view, sampler);
    (pipeline, bind_group)
}

fn build_pipeline(device: &wgpu::Device, format: wgpu::TextureFormat) -> RenderPipeline {
    let shader = make_shader(device);
    let layout = pipeline_layout(device);
    let targets = [Some(color_target(format))];
    device.create_render_pipeline(&pipeline_descriptor(&shader, &layout, &targets))
}

fn pipeline_descriptor<'a>(
    shader: &'a ShaderModule,
    layout: &'a wgpu::PipelineLayout,
    targets: &'a [Option<ColorTargetState>],
) -> wgpu::RenderPipelineDescriptor<'a> {
    wgpu::RenderPipelineDescriptor {
        label: Some("island-pipeline"),
        layout: Some(layout),
        vertex: vertex_state(shader),
        fragment: Some(fragment_state(shader, targets)),
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    }
}

fn make_shader(device: &wgpu::Device) -> ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("island-shader"),
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    })
}

fn pipeline_layout(device: &wgpu::Device) -> wgpu::PipelineLayout {
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("island-layout"),
        bind_group_layouts: &[Some(&texture_layout(device))],
        immediate_size: 0,
    })
}

fn vertex_state(shader: &ShaderModule) -> VertexState<'_> {
    VertexState { module: shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] }
}

fn fragment_state<'a>(shader: &'a ShaderModule, targets: &'a [Option<ColorTargetState>]) -> FragmentState<'a> {
    FragmentState { module: shader, entry_point: Some("fs"), compilation_options: Default::default(), targets }
}

fn color_target(format: wgpu::TextureFormat) -> ColorTargetState {
    ColorTargetState { format, blend: Some(premul_blend_state()), write_mask: wgpu::ColorWrites::ALL }
}

fn premul_blend_state() -> wgpu::BlendState {
    wgpu::BlendState { color: premul_component(), alpha: premul_component() }
}

fn premul_component() -> wgpu::BlendComponent {
    wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    }
}

fn texture_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("island-bgl"),
        entries: &texture_entries(),
    })
}

fn texture_entries() -> [wgpu::BindGroupLayoutEntry; 2] {
    [texture_entry(0, color_binding()), texture_entry(1, sampler_binding())]
}

fn color_binding() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn sampler_binding() -> wgpu::BindingType {
    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
}

fn texture_entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty, count: None }
}

fn build_bind_group(
    device: &wgpu::Device,
    pipeline: &RenderPipeline,
    view: &TextureView,
    sampler: &wgpu::Sampler,
) -> BindGroup {
    let layout = pipeline.get_bind_group_layout(0);
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("island-bg"),
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(sampler) },
        ],
    })
}
