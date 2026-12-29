use rals_math::transform::Transform;

use crate::renderer::Draw;

pub struct Actor {
    pub transform: Transform<f32>,
}

impl Actor {
    fn draw(&self, _pass: &wgpu::RenderPass) {}
}

#[derive(Default)]
pub struct Scene {
    pub(crate) actors: Vec<Actor>,
    background_color: wgpu::Color,
}

impl Scene {
    pub const fn new(background_color: wgpu::Color) -> Scene {
        Scene {
            actors: Vec::new(),
            background_color,
        }
    }

    pub fn add_actor(&mut self, actor: impl Into<Actor>) {
        self.actors.push(actor.into())
    }
}

impl Draw for Scene {
    fn draw(
        &self,
        mut frame: crate::context::Frame,
        _queue: &wgpu::Queue,
        _resouce_manager: &crate::resource_manager::ResourceManager,
    ) -> (wgpu::CommandBuffer, wgpu::SurfaceTexture) {
        {
            let pass = frame.begin_render_pass(self.background_color);
            for actor in &self.actors {
                actor.draw(&pass);
            }
        }
        frame.finish()
    }
}
