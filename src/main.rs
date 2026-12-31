use rals_math::vectors::Vector;
use ralsy_v2::{
    camera::PerspectiveCamera,
    context::{GraphicsContext, RenderError},
    mesh::Mesh,
    renderer::Renderer,
    resource_manager::ResourceManager,
    scene::Scene,
    texture::Texture,
    vertices::Vertex,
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
    scene: Scene,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer<PerspectiveCamera<f32>>>,
    resource_manager: Option<ResourceManager>,
}

impl App {
    fn new() -> Self {
        App {
            last_render_time: Instant::now(),
            window: None,
            renderer: None,
            resource_manager: None,
            scene: Scene::new(),
        }
    }

    fn resize(&mut self, dim: PhysicalSize<u32>) {
        if let Some(renderer) = &mut self.renderer {
            renderer.resize((dim.width, dim.height));
        }
    }

    fn init(&mut self) -> anyhow::Result<()> {
        let Some(renderer) = &mut self.renderer else {
            anyhow::bail!("renderer is not initialized")
        };
        renderer.camera.transform.position = Vector::from([0.0, -2.0, 0.0]);
        let ctx = renderer.context();

        let my_geometry = [
            Vertex {
                pos: Vector::from([-1.0, -1.0, 0.0]),
                uv: Vector::from([0.0, 0.0]),
            },
            Vertex {
                pos: Vector::from([1.0, -1.0, 0.0]),
                uv: Vector::from([1.0, 0.0]),
            },
            Vertex {
                pos: Vector::from([-1.0, 1.0, 0.0]),
                uv: Vector::from([0.0, 1.0]),
            },
        ];

        let my_texture = Texture::open("./assets/happy-tree-C0rRZfsX.png")?;

        let my_texture_material =
            my_texture.into_material(ctx, self.resource_manager.as_ref().unwrap());

        let my_mesh = Mesh::new(ctx, my_geometry, my_texture_material);

        self.scene.add_actor(my_mesh);

        Ok(())
    }

    fn update(&mut self, _dt: Duration) {
        // Handle your scene updates here...
    }

    fn draw(&self) -> Result<(), RenderError> {
        let Some(renderer) = &self.renderer else {
            return Err(RenderError::SurfaceIsNotConfigured);
        };

        let resource_manager = self.resource_manager.as_ref().unwrap();

        renderer.render(&self.scene, resource_manager)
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
        let graphics_context = pollster::block_on(GraphicsContext::new(window.clone())).unwrap();
        let camera = PerspectiveCamera::new(800.0 / 600.0, 90.0f32.to_radians(), 0.1, 500.0);

        self.resource_manager = Some(ResourceManager::new(&graphics_context, &camera));
        self.renderer = Some(Renderer::new(graphics_context, camera));
        self.window = Some(window);

        self.init().unwrap();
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
