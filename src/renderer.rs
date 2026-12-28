use rals_math::camera::Camera;
use wgpu::{CommandBuffer, SurfaceTexture};
use winit::dpi::PhysicalSize;

use crate::{
    context::{Frame, GraphicsContext, RenderError},
    scene::Scene,
};

pub trait Draw {
    fn draw(&self, frame: Frame) -> (CommandBuffer, SurfaceTexture);
}

pub struct Renderer {
    context: GraphicsContext,
}

impl Renderer {
    pub const fn new(context: GraphicsContext) -> Renderer {
        Renderer { context }
    }

    pub fn resize(&mut self, dim: PhysicalSize<u32>) {
        self.context.resize(dim);
    }
}

impl Renderer {
    pub fn render(
        &self,
        scene: &Scene,
        camera: &impl Camera<Scalar = f32>,
    ) -> Result<(), RenderError> {
        let _view_matrix = camera.view_matrix();
        let _proj_matrix = camera.projection_matrix();

        for actor in &scene.actors {
            let frame = match self.context.aquire_frame()? {
                Some(f) => f,
                None => continue,
            };

            let draw_command = actor.draw(frame);

            self.context.render(draw_command)?
        }

        Ok(())
    }
}
