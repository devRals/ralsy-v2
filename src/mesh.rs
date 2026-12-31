use rals_math::transform::{Transform, Transformation};

use crate::{
    context::GraphicsContext,
    geometry::{Geometry, GeometryBufferData},
    material::{Material, MaterialData},
    renderer::Draw,
    scene::Actor,
};

pub struct Mesh {
    geometry: GeometryBufferData,
    material: MaterialData,
    transform: Transform<f32>,
}

impl Mesh {
    pub fn new<G: Geometry, M: Material>(ctx: &GraphicsContext, geometry: G, material: M) -> Mesh {
        Mesh {
            geometry: geometry.buffer_data(ctx.device()),
            material: material.data(),
            transform: Transform::default(),
        }
    }
}

impl Transformation for Mesh {
    type Scalar = f32;

    fn transform(&self) -> Transform<Self::Scalar> {
        self.transform
    }

    fn transform_mut(&mut self) -> &mut Transform<Self::Scalar> {
        &mut self.transform
    }
}

impl Draw for Mesh {
    fn draw<'a>(&self, pass: &mut wgpu::RenderPass<'_>, cx: &crate::renderer::RenderContext<'a>) {
        let pipeline = &cx.resource_manager.defaults.default_pipeline;
        let model_mat = self.transform.model_matrix();
        let object_model_mat_buffer = &cx.resource_manager.defaults.camera_resources.model_buffer;
        let camera_bind_group = &cx.resource_manager.defaults.camera_resources.bind_group;

        self.material.apply(pass, cx);

        cx.queue.write_buffer(
            object_model_mat_buffer,
            0,
            bytemuck::cast_slice(&[model_mat]),
        );

        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, camera_bind_group, &[]);

        let vertex_buffer = &self.geometry.vertex_buffer;
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));

        let draw_count = self.geometry.draw_count;
        match &self.geometry.index_buffer {
            Some(index_buffer) => {
                pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..draw_count as u32, 0, 0..1);
            }
            None => pass.draw(0..draw_count as u32, 0..1),
        }
    }
}

impl Actor for Mesh {}
