use std::panic::{self, AssertUnwindSafe};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use cpal_audio::CpalAudio;
use psp_core::Psp;
use psp_core::display::{DISPLAY_HEIGHT, DISPLAY_WIDTH, FRAME_DURATION};
use psp_core::input::Button;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::present::{Frame, Present};

const ANALOG_DRAG_RADIUS: f64 = 320.0;

pub struct Emulator<R: Present> {
    psp: Psp,
    audio: CpalAudio,
    frontend: Option<Frontend<R>>,
    next_frame: Instant,

    cursor: PhysicalPosition<f64>,
    analog_anchor: Option<PhysicalPosition<f64>>,

    title: String,
    frames: u32,
    fps_start: Instant,
}

impl<R: Present> Emulator<R> {
    pub fn new(executable: Vec<u8>, path: &Path) -> Self {
        let psp = Psp::new(executable, path);
        let title = format!("peespee - {}", psp.title().unwrap_or("unknown"));

        Self {
            psp,
            audio: CpalAudio::new(),
            frontend: None,
            next_frame: Instant::now(),

            cursor: PhysicalPosition::default(),
            analog_anchor: None,

            title,
            frames: 0,
            fps_start: Instant::now(),
        }
    }
}

impl<R: Present> ApplicationHandler for Emulator<R> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.frontend.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title(&self.title)
            .with_inner_size(LogicalSize::new(DISPLAY_WIDTH * 2, DISPLAY_HEIGHT * 2));
        let window = event_loop
            .create_window(attributes)
            .expect("Failed to create window");
        self.frontend = Some(Frontend::new(Arc::new(window)));
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(frontend) = &mut self.frontend else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => frontend.resize(size.width, size.height),
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key
                    && let Some(button) = key_button(code)
                {
                    self.psp.set_button(button, event.state.is_pressed());
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = position;
                if let Some(anchor) = self.analog_anchor {
                    let radius = ANALOG_DRAG_RADIUS * frontend.window.scale_factor();
                    let x = (position.x - anchor.x) / radius;
                    let y = (position.y - anchor.y) / radius;
                    let length = x.hypot(y).max(1.0);
                    self.psp
                        .set_analog((x / length) as f32, (y / length) as f32);
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Right,
                ..
            } => {
                if state.is_pressed() {
                    self.analog_anchor = Some(self.cursor);
                } else {
                    self.analog_anchor = None;
                    self.psp.set_analog(0.0, 0.0);
                }
            }
            WindowEvent::RedrawRequested => {
                let result = panic::catch_unwind(AssertUnwindSafe(|| {
                    self.psp.run_frame(&mut frontend.renderer, &mut self.audio)
                }));
                if let Err(payload) = result {
                    eprintln!("{}", self.psp.crash_report());
                    panic::resume_unwind(payload);
                }
                frontend.render();

                spin_sleep::sleep_until(self.next_frame);
                self.next_frame = (self.next_frame + FRAME_DURATION).max(Instant::now());

                self.frames += 1;
                let elapsed = self.fps_start.elapsed();
                if elapsed >= Duration::from_secs(1) {
                    let fps = self.frames as f64 / elapsed.as_secs_f64();
                    frontend
                        .window
                        .set_title(&format!("{} @ {fps:.1} FPS", self.title));
                    self.frames = 0;
                    self.fps_start = Instant::now();
                }
                frontend.window.request_redraw();
            }
            _ => {}
        }
    }
}

struct Frontend<R: Present> {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,

    renderer: R,
    framebuffer_texture: wgpu::Texture,
    framebuffer_texture_view: wgpu::TextureView,
    framebuffer_blitter: wgpu::util::TextureBlitter,
}

impl<R: Present> Frontend<R> {
    fn new(window: Arc<Window>) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance
            .create_surface(window.clone())
            .expect("Failed to create surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("Failed to find a GPU adapter");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            required_features: wgpu::Features::DUAL_SOURCE_BLENDING,
            ..Default::default()
        }))
        .expect("Failed to create GPU device");

        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("Surface is not supported by the adapter");
        config.format = wgpu::TextureFormat::Rgba8Unorm;
        config.present_mode = wgpu::PresentMode::AutoNoVsync;
        surface.configure(&device, &config);

        let framebuffer_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: DISPLAY_WIDTH,
                height: DISPLAY_HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let framebuffer_texture_view =
            framebuffer_texture.create_view(&wgpu::TextureViewDescriptor::default());
        let framebuffer_blitter = wgpu::util::TextureBlitter::new(&device, config.format);
        let renderer = R::new(&device, &queue);

        Self {
            window,
            surface,
            device,
            queue,
            config,

            renderer,
            framebuffer_texture,
            framebuffer_texture_view,
            framebuffer_blitter,
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }

        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }

    fn render(&mut self) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            _ => return,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let source = match self.renderer.frame() {
            Frame::Pixels(pixels) => {
                self.queue.write_texture(
                    self.framebuffer_texture.as_image_copy(),
                    pixels,
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(DISPLAY_WIDTH * 4),
                        rows_per_image: Some(DISPLAY_HEIGHT),
                    },
                    self.framebuffer_texture.size(),
                );
                &self.framebuffer_texture_view
            }
            Frame::Texture(texture) => texture,
        };

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        self.framebuffer_blitter
            .copy(&self.device, &mut encoder, source, &view);

        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }
}

fn key_button(code: KeyCode) -> Option<Button> {
    let button = match code {
        KeyCode::ArrowUp => Button::Up,
        KeyCode::ArrowRight => Button::Right,
        KeyCode::ArrowDown => Button::Down,
        KeyCode::ArrowLeft => Button::Left,
        KeyCode::KeyZ | KeyCode::KeyY => Button::Cross,
        KeyCode::KeyX => Button::Circle,
        KeyCode::KeyA => Button::Square,
        KeyCode::KeyS => Button::Triangle,
        KeyCode::KeyQ => Button::LeftTrigger,
        KeyCode::KeyW => Button::RightTrigger,
        KeyCode::Enter => Button::Start,
        KeyCode::Backspace => Button::Select,
        _ => return None,
    };

    Some(button)
}
