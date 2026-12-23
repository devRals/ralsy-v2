use std::{sync::Arc, time::Duration};

use wgpu::{include_wgsl, util::DeviceExt};
use winit::{event_loop::ActiveEventLoop, keyboard::KeyCode, window::Window};

use crate::{camera::*, texture::Texture, vertices::Vertex};
use rals_math::prelude::*;

pub trait StateHandler: 'static {
    fn surface(&self) -> &wgpu::Surface<'static>;
    fn device(&self) -> &wgpu::Device;
    fn queue(&self) -> &wgpu::Queue;
    fn surface_config(&self) -> &wgpu::SurfaceConfiguration;

    fn configure(&mut self) {
        self.surface()
            .configure(self.device(), self.surface_config());
    }
}

const VERTICES: &[Vertex] = &[
    Vertex {
        position: Vector3::new(-0.0868241, 0.49240386, 0.0),
        tex_coords: Vector2::new(0.4131759, 0.00759614),
    }, // A
    Vertex {
        position: Vector3::new(-0.49513406, 0.06958647, 0.0),
        tex_coords: Vector2::new(0.0048659444, 0.43041354),
    }, // B
    Vertex {
        position: Vector3::new(-0.21918549, -0.44939706, 0.0),
        tex_coords: Vector2::new(0.28081453, 0.949397),
    }, // C
    Vertex {
        position: Vector3::new(0.35966998, -0.3473291, 0.0),
        tex_coords: Vector2::new(0.85967, 0.84732914),
    }, // D
    Vertex {
        position: Vector3::new(0.44147372, 0.2347359, 0.0),
        tex_coords: Vector2::new(0.9414737, 0.2652641),
    }, // E
];

const INDICES: &[u16] = &[0, 1, 4, 1, 2, 4, 2, 3, 4];

pub struct StandardState {
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub is_surface_configured: bool,
    pub window: Arc<Window>,

    pub render_pipeline: wgpu::RenderPipeline,

    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub indices_len: u32,
    pub diffuse_bind_group: wgpu::BindGroup,

    pub camera: PerspectiveCamera<f32>,
    pub camera_buffer: wgpu::Buffer,
    pub camera_bind_group: wgpu::BindGroup,
    pub camera_controller: CameraController,

    pub mouse_pressed: bool,
}

impl StandardState {
    pub async fn new(window: Arc<Window>) -> anyhow::Result<StandardState> {
        let size = window.inner_size();

        let instance_descriptor = wgpu::InstanceDescriptor {
            backends: if cfg!(target_arch = "wasm32") {
                wgpu::Backends::GL
            } else {
                wgpu::Backends::PRIMARY
            },

            flags: wgpu::InstanceFlags::debugging(),

            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),

            backend_options: wgpu::BackendOptions::default(),
            display: None,
        };
        let instance = wgpu::Instance::new(instance_descriptor);

        let surface = instance.create_surface(window.clone())?;

        let adapter_options = wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: true,
        };
        let adapter = instance.request_adapter(&adapter_options).await?;
        println!("Adapter currently using: {:#?}", adapter.get_info());

        let device_descriptor = wgpu::DeviceDescriptor {
            label: Some("Device"),
            default_queue: wgpu::QueueDescriptor {
                label: Some("device-queue-descriptor"),
            },
            required_features: wgpu::Features::empty(),
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
            required_limits: if cfg!(target_arch = "wasm32") {
                wgpu::Limits::downlevel_webgl2_defaults()
            } else {
                wgpu::Limits::default()
            },
            memory_hints: wgpu::MemoryHints::default(),
            trace: wgpu::Trace::Off,
        };
        let (device, queue) = adapter.request_device(&device_descriptor).await?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.has_srgb_suffix())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            width: size.width,
            height: size.height,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: Vec::new(),
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };

        let diffuse_bytes = include_bytes!("../assets/happy-tree-C0rRZfsX.png");
        let diffuse_texture =
            Texture::from_bytes(&device, &queue, diffuse_bytes, "diffuse texture")?;

        let texture_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("bind-group layout"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });

        let diffuse_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("diffuse-bind group"),
            layout: &texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&diffuse_texture.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&diffuse_texture.sampler),
                },
            ],
        });

        let mut camera =
            PerspectiveCamera::new(1366.0 / 768.0, core::f32::consts::FRAC_PI_2, 0.1, 500.0);
        camera.transform.position = Vector3::new(0.0, 0.0, -2.0);

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("camera-buffer"),
            contents: bytemuck::cast_slice(&[camera.view_matrix(), camera.projection_matrix()]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("camera-bind-group-layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera-bind-group"),
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });

        let shader = device.create_shader_module(include_wgsl!("./shaders/shader.wgsl"));

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("vertex buffer"),
            usage: wgpu::BufferUsages::VERTEX,
            contents: bytemuck::cast_slice(VERTICES),
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("index buffer"),
            usage: wgpu::BufferUsages::INDEX,
            contents: bytemuck::cast_slice(INDICES),
        });
        let indices_len = INDICES.len() as u32;

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("pipeline-layout"),
                immediate_size: 0,
                bind_group_layouts: &[
                    Some(&texture_bind_group_layout),
                    Some(&camera_bind_group_layout),
                ],
            });
        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("render-pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(Vertex::desc())],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    blend: Some(wgpu::BlendState::REPLACE),
                    format: config.format,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),

            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },

            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview_mask: None,
            cache: None,
        });

        let camera_controller = CameraController::new(25.0, 1.0);

        Ok(StandardState {
            window,
            surface,
            device,
            queue,
            config,
            render_pipeline,
            vertex_buffer,
            index_buffer,
            diffuse_bind_group,
            indices_len,
            is_surface_configured: false,
            camera,
            camera_buffer,
            camera_bind_group,
            camera_controller,
            mouse_pressed: false,
        })
    }

    pub fn resize(&mut self, (w, h): (u32, u32)) {
        if w > 0 && h > 0 {
            const MAX_DIM_SIZE: u32 = 2048;
            const MIN_DIM_SIZE: u32 = 400;
            self.config.width = w.clamp(MIN_DIM_SIZE, MAX_DIM_SIZE);
            self.config.height = h.clamp(MIN_DIM_SIZE, MAX_DIM_SIZE);

            self.surface.configure(&self.device, &self.config);

            self.is_surface_configured = true;

            self.camera_controller.resize(
                &mut self.camera,
                winit::dpi::PhysicalSize {
                    width: w as f32,
                    height: h as f32,
                },
            );
        }
    }

    pub fn handle_key(
        &mut self,
        event_loop: &ActiveEventLoop,
        key_code: KeyCode,
        is_pressed: bool,
    ) {
        match key_code {
            KeyCode::Escape if is_pressed => event_loop.exit(),
            _ => {
                self.camera_controller.handle_key(key_code, is_pressed);
            }
        }
    }

    pub fn update(&mut self, dt: Duration) {
        self.camera_controller.update_camera(&mut self.camera, dt);
        let view_mat = self.camera.view_matrix().transpose();
        let proj_mat = self.camera.projection_matrix().transpose();
        self.queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[view_mat, proj_mat]),
        );
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        if !self.is_surface_configured {
            return Ok(());
        }

        let current_texture = self.surface.get_current_texture();
        let output = match current_texture {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => surface_texture,

            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Validation
            | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(());
            }

            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }

            wgpu::CurrentSurfaceTexture::Lost => {
                anyhow::bail!("Lost Device");
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render encoder"),
            });

        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Render pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 0.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            multiview_mask: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            depth_stencil_attachment: None,
        });

        render_pass.set_pipeline(&self.render_pipeline);
        render_pass.set_bind_group(0, &self.diffuse_bind_group, &[]);

        render_pass.set_bind_group(1, &self.camera_bind_group, &[]);

        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);

        render_pass.draw_indexed(0..self.indices_len, 0, 0..1);

        drop(render_pass);

        self.queue.submit([encoder.finish()]);
        self.queue.present(output);

        self.window.request_redraw();

        Ok(())
    }
}

impl StateHandler for StandardState {
    fn surface(&self) -> &wgpu::Surface<'static> {
        &self.surface
    }

    fn device(&self) -> &wgpu::Device {
        &self.device
    }

    fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    fn surface_config(&self) -> &wgpu::SurfaceConfiguration {
        &self.config
    }
}
