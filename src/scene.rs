use rals_math::transform::Transform;

use crate::renderer::Draw;

pub struct Actor {
    pub transform: Transform<f32>,
}

impl Draw for Actor {
    fn draw(
        &self,
        mut frame: crate::context::Frame,
    ) -> (wgpu::CommandBuffer, wgpu::SurfaceTexture) {
        let pass = frame.begin_render_pass(wgpu::Color::BLACK);

        drop(pass);
        frame.finish()
    }
}

#[derive(Default)]
pub struct Scene {
    pub(crate) actors: Vec<Actor>,
}

impl Scene {
    pub const fn new() -> Scene {
        Scene { actors: Vec::new() }
    }

    pub fn add_actor(&mut self, actor: impl Into<Actor>) {
        self.actors.push(actor.into())
    }
}
