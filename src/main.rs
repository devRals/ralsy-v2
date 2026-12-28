use ralsy_v2::{
    camera::PerspectiveCamera,
    context::{GraphicsContext, RenderError},
    renderer::Renderer,
    scene::{Actor, Scene},
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowAttributes},
};

struct App {
    last_render_time: Instant,
    renderer: Option<Renderer>,
    camera: PerspectiveCamera<f32>,
    scene: Scene,
    window: Option<Arc<Window>>,
}

impl App {
    fn new() -> Self {
        App {
            last_render_time: Instant::now(),
            renderer: None,
            window: None,
            scene: Scene::new(),
            camera: PerspectiveCamera::new(800.0 / 600.0, 90.0_f32.to_radians(), 0.1, 500.0),
        }
    }

    fn resize(&mut self, dim: PhysicalSize<u32>) {
        if let Some(renderer) = &mut self.renderer {
            renderer.resize(dim);
        }
    }

    fn init(&mut self) {
        let Some(_renderer) = &mut self.renderer else {
            return;
        };

        self.scene.add_actor(Actor {
            transform: rals_math::transform::Transform::default(),
        });
    }

    fn update(&mut self, _dt: Duration) {
        // Handle your scene updates here...
    }

    fn draw(&self) -> Result<(), RenderError> {
        let Some(renderer) = &self.renderer else {
            return Err(RenderError::SurfaceIsNotConfigured);
        };

        renderer.render(&self.scene, &self.camera)
    }

    fn handle_key(&self, _key_code: KeyCode) {
        // Handle your keyboard events here...
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(WindowAttributes::default())
                .unwrap(),
        );
        let context = pollster::block_on(GraphicsContext::new(window.clone())).unwrap();
        self.renderer = Some(Renderer::new(context));
        self.window = Some(window);

        self.init();
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            WindowEvent::Resized(dim) => self.resize(dim),
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now - self.last_render_time;
                self.last_render_time = now;
                self.update(dt);
                if let Err(err) = self.draw() {
                    panic!("{err}")
                }
                self.window.as_ref().unwrap().request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key_code) = event.physical_key
                    && event.state.is_pressed()
                {
                    self.handle_key(key_code);
                }
            }
            _ => {}
        }
    }
}

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::new()?;
    let mut app = App::new();

    event_loop.run_app(&mut app)?;
    Ok(())
}
