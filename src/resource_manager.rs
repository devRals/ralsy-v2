use rals_math::{camera::Camera, matrices::Matrix4};
use wgpu::{util::DeviceExt, *};

use crate::{context::GraphicsContext, vertices::Vertex};

pub struct ResourceManager {
    pub(crate) defaults: DefaultResources,
}

impl ResourceManager {
    pub fn new<C: Camera<Scalar = f32>>(cx: &GraphicsContext, cam: &C) -> ResourceManager {
        ResourceManager {
            defaults: DefaultResources::new(cx, cam),
        }
    }

    pub fn create_shader_resource(
        &self,
        cx: &GraphicsContext,
        source: ShaderSource,
    ) -> ShaderModule {
        cx.device().create_shader_module(ShaderModuleDescriptor {
            label: None,
            source,
        })
    }
}

pub struct DefaultResources {
    pub camera_resources: CameraResource,
    pub default_pipeline: RenderPipeline,
    pub texture_resources: TextureResources,
}

impl DefaultResources {
    pub fn new<C: Camera<Scalar = f32>>(cx: &GraphicsContext, cam: &C) -> DefaultResources {
        let (default_pipeline, camera_bind_group_layout, texture_bind_group_layout) =
            create_default_pipeline(cx);

        DefaultResources {
            camera_resources: CameraResource::new(cx, cam, camera_bind_group_layout),
            default_pipeline,
            texture_resources: TextureResources {
                layout: texture_bind_group_layout,
            },
        }
    }
}

pub struct CameraResource {
    pub proj_view_buffer: wgpu::Buffer,
    pub model_buffer: wgpu::Buffer,
    pub bind_group: wgpu::BindGroup,
    pub bind_group_layout: wgpu::BindGroupLayout,
}

impl CameraResource {
    pub fn new<C: Camera<Scalar = f32>>(
        cx: &GraphicsContext,
        cam: &C,
        bind_group_layout: BindGroupLayout,
    ) -> CameraResource {
        let device = cx.device();

        let proj_view_buffer = device.create_buffer_init(&util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&[cam.view_matrix(), cam.projection_matrix()]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let model_buffer = device.create_buffer_init(&util::BufferInitDescriptor {
            label: None,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            contents: bytemuck::cast_slice(&[Matrix4::<f32>::identity()]),
        });

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &bind_group_layout,
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: proj_view_buffer.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: model_buffer.as_entire_binding(),
                },
            ],
        });

        CameraResource {
            proj_view_buffer,
            model_buffer,
            bind_group,
            bind_group_layout,
        }
    }
}

pub struct TextureResources {
    pub layout: BindGroupLayout,
}

fn create_default_pipeline(
    cx: &GraphicsContext,
) -> (RenderPipeline, BindGroupLayout, BindGroupLayout) {
    let device = cx.device();
    let shader = device.create_shader_module(include_wgsl!("./shaders/default.wgsl"));

    let camera_bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                count: None,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            },
            BindGroupLayoutEntry {
                binding: 1,
                visibility: ShaderStages::VERTEX,
                count: None,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            },
        ],
    });

    let texture_bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            BindGroupLayoutEntry {
                binding: 0,
                count: None,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: TextureViewDimension::D2,
                    multisampled: false,
                },
            },
            BindGroupLayoutEntry {
                binding: 1,
                visibility: ShaderStages::FRAGMENT,
                count: None,
                ty: BindingType::Sampler(SamplerBindingType::Filtering),
            },
        ],
    });

    let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: None,
        immediate_size: 0,
        bind_group_layouts: &[
            Some(&camera_bind_group_layout),
            Some(&texture_bind_group_layout),
        ],
    });

    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: Some(&pipeline_layout),
        multiview_mask: None,
        depth_stencil: None,
        cache: None,
        multisample: MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        primitive: PrimitiveState {
            topology: PrimitiveTopology::TriangleList,
            polygon_mode: PolygonMode::Fill,
            front_face: FrontFace::Ccw,
            cull_mode: Some(Face::Back),
            conservative: false,
            unclipped_depth: false,
            strip_index_format: None,
        },
        vertex: VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            compilation_options: PipelineCompilationOptions::default(),
            buffers: &[Some(Vertex::desc())],
        },

        fragment: Some(FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            compilation_options: PipelineCompilationOptions::default(),
            targets: &[Some(ColorTargetState {
                format: cx.config.format,
                blend: Some(BlendState::REPLACE),
                write_mask: ColorWrites::ALL,
            })],
        }),
    });
    (
        pipeline,
        camera_bind_group_layout,
        texture_bind_group_layout,
    )
}
