use rals_math::camera::Camera;
use wgpu::{CommandBuffer, SurfaceTexture};

use crate::{
    context::{Frame, GraphicsContext, RenderError},
    resource_manager::ResourceManager,
};

pub trait Draw {
    fn draw(
        &self,
        frame: Frame,
        queue: &wgpu::Queue,
        resouce_manager: &ResourceManager,
    ) -> (CommandBuffer, SurfaceTexture);
}

pub struct Renderer<C: Camera<Scalar = f32>> {
    context: GraphicsContext,
    resource_manager: ResourceManager,
    pub camera: C,
}

impl<C: Camera<Scalar = f32>> Renderer<C> {
    pub fn new(context: GraphicsContext, camera: C) -> Renderer<C> {
        let resource_manager = ResourceManager::new(&context, &camera);
        Renderer {
            resource_manager,
            context,
            camera,
        }
    }

    pub fn resize(&mut self, dim: (u32, u32)) {
        self.context.resize(dim);
    }

    pub fn render(&self, drawable: &impl Draw) -> Result<(), RenderError> {
        let camera_buffer = &self.resource_manager.defaults.camera_resources.buffer;
        let camera = &self.camera;
        let (view_matrix, projection_matrix) = (camera.view_matrix(), camera.projection_matrix());
        self.context.queue().write_buffer(
            camera_buffer,
            0,
            bytemuck::cast_slice(&[view_matrix, projection_matrix]),
        );

        let frame = match self.context.aquire_frame()? {
            Some(frame) => frame,
            None => return Ok(()),
        };

        let queue = self.context.queue();
        let resource_manager = &self.resource_manager;
        let draw_command = drawable.draw(frame, queue, resource_manager);
        self.context.render(draw_command)?;

        Ok(())
    }
}
