use crate::graphics::RenderContext;

pub trait Material {
    fn data(&self) -> MaterialData;

    fn apply(&self, pass: &mut wgpu::RenderPass<'_>, cx: &RenderContext) {
        self.data().apply(pass, cx);
    }
}

#[derive(Clone)]
pub enum MaterialData {
    Texture { bind_group: wgpu::BindGroup },
    // Color { r: u8, g: u8, b: u8, a: u8 },
}

impl MaterialData {
    fn apply_texture(
        pass: &mut wgpu::RenderPass<'_>,
        cx: &RenderContext,
        bind_group: &wgpu::BindGroup,
    ) {
        let pipeline = &cx.resource_manager.defaults.camera_resources.pipeline;

        pass.set_pipeline(pipeline);
        pass.set_bind_group(2, bind_group, &[]);
    }
}

impl Material for MaterialData {
    fn data(&self) -> MaterialData {
        self.clone()
    }

    fn apply(&self, pass: &mut wgpu::RenderPass<'_>, cx: &RenderContext) {
        match self {
            MaterialData::Texture { bind_group } => {
                MaterialData::apply_texture(pass, cx, bind_group)
            }
        }
    }
}
