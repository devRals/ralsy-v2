use rals_math::camera::Camera;

use crate::{
    context::{GraphicsContext, RenderError},
    resource_manager::ResourceManager,
};

#[derive(Clone, Copy)]
pub struct RenderContext<'a> {
    pub resource_manager: &'a ResourceManager,
    pub queue: &'a wgpu::Queue,
}

pub trait Draw {
    fn draw<'a>(&self, pass: &mut wgpu::RenderPass<'_>, cx: &RenderContext<'a>);
}

pub struct Renderer<C: Camera<Scalar = f32>> {
    context: GraphicsContext,
    pub camera: C,
}

impl<C: Camera<Scalar = f32>> Renderer<C> {
    pub fn new(context: GraphicsContext, camera: C) -> Renderer<C> {
        Renderer { context, camera }
    }

    pub fn context(&self) -> &GraphicsContext {
        &self.context
    }

    pub fn resize(&mut self, dim: (u32, u32)) {
        self.context.resize(dim);
    }

    pub fn render(
        &self,
        drawable: &impl Draw,
        resource_manager: &ResourceManager,
    ) -> Result<(), RenderError> {
        let cam = &self.camera;
        let (view_mat, proj_mat) = (cam.view_matrix(), cam.projection_matrix());
        let queue = self.context.queue();
        let cam_resources = &resource_manager.defaults.camera_resources;
        queue.write_buffer(
            &cam_resources.proj_view_buffer,
            0,
            bytemuck::cast_slice(&[view_mat, proj_mat]),
        );

        let mut frame = match self.context.aquire_frame()? {
            Some(f) => f,
            None => return Ok(()),
        };

        let default_pipeline = &resource_manager.defaults.default_pipeline;

        {
            let mut pass = frame.begin_render_pass(wgpu::Color::TRANSPARENT);
            pass.set_pipeline(default_pipeline);
            pass.set_bind_group(0, &cam_resources.bind_group, &[]);

            let render_context = RenderContext {
                resource_manager,
                queue,
            };

            drawable.draw(&mut pass, &render_context);
        }
        self.context.submit_frame(frame)
    }
}
