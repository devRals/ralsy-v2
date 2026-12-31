use rals_math::matrices::Matrix4;
use wgpu::{util::DeviceExt, *};

use crate::{context::GraphicsContext, vertices::Vertex};

pub struct ResourceManager {
    pub(crate) defaults: DefaultResources,
}

impl ResourceManager {
    pub fn new(cx: &GraphicsContext) -> ResourceManager {
        ResourceManager {
            defaults: DefaultResources::new(cx),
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
    pub texture_resources: TextureResources,
}

impl DefaultResources {
    pub fn new(cx: &GraphicsContext) -> DefaultResources {
        let device = cx.device();
        let shader = device.create_shader_module(include_wgsl!("./shaders/default.wgsl"));

        let proj_view_bg_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                count: None,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            }],
        });

        let model_matrix_bg_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("model matrix bind group layout"),
            entries: &[BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::VERTEX,
                count: None,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            }],
        });

        let texture_bg_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("texture bind group layout"),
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
                Some(&proj_view_bg_layout),
                Some(&model_matrix_bg_layout),
                Some(&texture_bg_layout),
            ],
        });

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: Some(&pipeline_layout),
            multiview_mask: None,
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
                cull_mode: Some(Face::Front),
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

            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
        });

        let proj_view_buffer = device.create_buffer_init(&util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&[Matrix4::<f32>::identity(), Matrix4::identity()]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let proj_view_bg = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &proj_view_bg_layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: proj_view_buffer.as_entire_binding(),
            }],
        });

        DefaultResources {
            camera_resources: CameraResource {
                pipeline,
                proj_view_buffer,
                proj_view_bg,
                proj_view_bg_layout,
                model_matrix_bg_layout,
            },
            texture_resources: TextureResources {
                layout: texture_bg_layout,
            },
        }
    }
}

pub struct CameraResource {
    pub proj_view_buffer: wgpu::Buffer,
    pub proj_view_bg_layout: wgpu::BindGroupLayout,
    pub model_matrix_bg_layout: wgpu::BindGroupLayout,
    pub proj_view_bg: wgpu::BindGroup,
    pub pipeline: wgpu::RenderPipeline,
}

pub struct TextureResources {
    pub layout: BindGroupLayout,
}
