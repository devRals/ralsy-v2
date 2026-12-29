use rals_math::camera::Camera;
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

    pub fn create_shader(&self, cx: &GraphicsContext, source: ShaderSource) -> ShaderModule {
        cx.device().create_shader_module(ShaderModuleDescriptor {
            label: None,
            source,
        })
    }
}

pub struct DefaultResources {
    pub camera_resources: CameraResources,
}

impl DefaultResources {
    pub fn new<C: Camera<Scalar = f32>>(cx: &GraphicsContext, cam: &C) -> DefaultResources {
        DefaultResources {
            camera_resources: CameraResources::new(cx, cam),
        }
    }
}

pub struct CameraResources {
    pub buffer: wgpu::Buffer,
    pub pipeline: wgpu::RenderPipeline,
}

impl CameraResources {
    pub fn new<C: Camera<Scalar = f32>>(cx: &GraphicsContext, cam: &C) -> CameraResources {
        CameraResources {
            buffer: generate_camera_buffer(cx, cam),
            pipeline: create_camera_pipeline(cx),
        }
    }
}

fn generate_camera_buffer<C: Camera<Scalar = f32>>(cx: &GraphicsContext, cam: &C) -> Buffer {
    let device = cx.device();
    device.create_buffer_init(&util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(&[cam.view_matrix(), cam.projection_matrix()]),
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
    })
}

fn create_camera_pipeline(cx: &GraphicsContext) -> RenderPipeline {
    let device = cx.device();
    let shader = device.create_shader_module(include_wgsl!("./shaders/camera.wgsl"));

    let camera_bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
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

    device.create_render_pipeline(&RenderPipelineDescriptor {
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
    })
}
