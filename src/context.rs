use core::{error::Error, fmt::Display};

use wgpu::*;

pub struct GraphicsContext {
    device: Device,
    queue: Queue,
    pub(crate) config: SurfaceConfiguration,
    surface: Surface<'static>,
    is_surface_configured: bool,

    depth_view: Option<TextureView>,
}

pub mod default_state_settings {
    use wgpu::*;

    pub fn get_default_adapter_options_with_surface<'a, 'b>(
        surface: &'a Surface<'b>,
    ) -> RequestAdapterOptions<'a, 'b> {
        RequestAdapterOptions {
            power_preference: PowerPreference::default(),
            force_fallback_adapter: false,
            apply_limit_buckets: true,
            compatible_surface: Some(surface),
        }
    }

    pub const DEFAULT_INSTANCE_OPTIONS: InstanceDescriptor = InstanceDescriptor {
        backends: Backends::all(),
        flags: InstanceFlags::all(),
        backend_options: BackendOptions::default(),
        memory_budget_thresholds: MemoryBudgetThresholds::default(),
        display: None,
    };
    pub const DEFAULT_REQUEST_ADAPTER_OPTIONS: RequestAdapterOptions = RequestAdapterOptions {
        power_preference: PowerPreference::default(),
        force_fallback_adapter: false,
        apply_limit_buckets: false,
        compatible_surface: None,
    };

    pub const DEFAULT_DEVICE_OPTIONS: DeviceDescriptor = DeviceDescriptor {
        label: None,
        required_features: Features::empty(),
        required_limits: Limits::defaults(),
        experimental_features: ExperimentalFeatures::disabled(),
        default_queue: QueueDescriptor { label: None },
        memory_hints: MemoryHints::Performance,
        trace: Trace::default(),
    };
}

pub struct GraphicContextOptions<'a, 'b> {
    instance_options: InstanceDescriptor,
    surface_config: SurfaceConfiguration,
    device_options: DeviceDescriptor<'a>,
    adapter_options: RequestAdapterOptions<'a, 'b>,
}

#[derive(Debug)]
pub enum GraphicContextError {
    RequestAdapterError(RequestAdapterError),
    RequestDeviceError(RequestDeviceError),
    CreateSurfaceError(CreateSurfaceError),
}
impl Display for GraphicContextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::CreateSurfaceError(err) => err.to_string(),
                Self::RequestDeviceError(err) => err.to_string(),
                Self::RequestAdapterError(err) => err.to_string(),
            }
        )
    }
}
impl Error for GraphicContextError {}

#[derive(Debug)]
pub enum RenderError {
    SurfaceLost,
    SurfaceIsNotConfigured,
}
impl Error for RenderError {}
impl Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                RenderError::SurfaceIsNotConfigured => "Surface is not configured",
                RenderError::SurfaceLost => "Surface context has lost",
            }
        )
    }
}

pub fn get_default_surface_configuration(
    surface: &Surface,
    adapter: &Adapter,
) -> SurfaceConfiguration {
    let surface_caps = surface.get_capabilities(adapter);
    let format = surface_caps
        .formats
        .iter()
        .find(|cap| cap.has_srgb_suffix())
        .copied()
        .unwrap_or(surface_caps.formats[0]);
    SurfaceConfiguration {
        width: 0,
        height: 0,
        usage: TextureUsages::RENDER_ATTACHMENT,
        format,
        color_space: SurfaceColorSpace::Auto,
        present_mode: surface_caps.present_modes[0],
        alpha_mode: surface_caps.alpha_modes[0],
        desired_maximum_frame_latency: 2,
        view_formats: Vec::new(),
    }
}

impl GraphicsContext {
    pub async fn new(
        surface_target: impl Into<SurfaceTarget<'static>>,
    ) -> Result<GraphicsContext, GraphicContextError> {
        use default_state_settings::*;

        let instance = Instance::new(DEFAULT_INSTANCE_OPTIONS);
        let surface = instance
            .create_surface(surface_target)
            .map_err(GraphicContextError::CreateSurfaceError)?;

        let adapter = instance
            .request_adapter(&get_default_adapter_options_with_surface(&surface))
            .await
            .map_err(GraphicContextError::RequestAdapterError)?;

        let (device, queue) = adapter
            .request_device(&DEFAULT_DEVICE_OPTIONS)
            .await
            .map_err(GraphicContextError::RequestDeviceError)?;

        let config = get_default_surface_configuration(&surface, &adapter);

        Ok(GraphicsContext {
            device,
            queue,
            config,
            surface,

            is_surface_configured: false,
            depth_view: None,
        })
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    pub fn queue(&self) -> &Queue {
        &self.queue
    }

    pub fn surface(&self) -> &Surface<'_> {
        &self.surface
    }

    pub async fn with_custom_settings<'a, 'b>(
        surface_target: impl Into<SurfaceTarget<'static>>,
        settings: GraphicContextOptions<'a, 'b>,
    ) -> Result<GraphicsContext, GraphicContextError> {
        let instance = Instance::new(settings.instance_options);

        let surface = instance
            .create_surface(surface_target)
            .map_err(GraphicContextError::CreateSurfaceError)?;

        let adapter = instance
            .request_adapter(&settings.adapter_options)
            .await
            .map_err(GraphicContextError::RequestAdapterError)?;

        let (device, queue) = adapter
            .request_device(&settings.device_options)
            .await
            .map_err(GraphicContextError::RequestDeviceError)?;

        let config = settings.surface_config;

        Ok(GraphicsContext {
            device,
            queue,
            config,
            surface,
            is_surface_configured: false,

            depth_view: None,
        })
    }

    pub fn resize(&mut self, dim: (u32, u32)) {
        if dim.0 == 0 || dim.1 == 0 {
            self.is_surface_configured = false;
            return;
        }

        self.config.height = dim.1;
        self.config.width = dim.0;
        self.surface.configure(&self.device, &self.config);

        let depth_texture = self.device.create_texture(&TextureDescriptor {
            label: Some("depth texture"),
            size: Extent3d {
                width: dim.0,
                height: dim.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Depth32Float,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.depth_view = Some(depth_texture.create_view(&TextureViewDescriptor::default()));

        self.is_surface_configured = true;
    }

    pub fn aquire_frame(&self) -> Result<Option<Frame>, RenderError> {
        let encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor { label: None });

        let Some(depth_view) = self.depth_view.clone() else {
            return Ok(None);
        };

        let output = match self.get_next_output()? {
            Some(st) => st,
            None => return Ok(None),
        };

        let view = output
            .texture
            .create_view(&TextureViewDescriptor::default());

        Ok(Some(Frame {
            encoder,
            depth_view,
            output,
            view,
        }))
    }

    fn get_next_output(&self) -> Result<Option<SurfaceTexture>, RenderError> {
        match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(surface_texture) => Ok(Some(surface_texture)),
            CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                Ok(None)
            }
            CurrentSurfaceTexture::Suboptimal(surface_texture) => {
                self.surface.configure(&self.device, &self.config);
                Ok(Some(surface_texture))
            }
            CurrentSurfaceTexture::Validation
            | CurrentSurfaceTexture::Timeout
            | CurrentSurfaceTexture::Occluded => Ok(None),
            CurrentSurfaceTexture::Lost => Err(RenderError::SurfaceLost),
        }
    }

    pub fn submit_frame(&self, frame: Frame) -> Result<(), RenderError> {
        if !self.is_surface_configured {
            return Ok(());
        }

        let (render_command, output_target) = frame.finish();

        self.queue.submit([render_command]);
        self.queue.present(output_target);
        Ok(())
    }
}

pub struct Frame {
    encoder: CommandEncoder,
    output: SurfaceTexture,
    view: TextureView,
    depth_view: TextureView,
}

impl Frame {
    pub fn begin_render_pass(&mut self, clear_color: Color) -> RenderPass<'_> {
        self.encoder.begin_render_pass(&RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(RenderPassColorAttachment {
                view: &self.view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(clear_color),
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(Operations {
                    load: LoadOp::Clear(1.0),
                    store: StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }

    pub fn finish(self) -> (CommandBuffer, SurfaceTexture) {
        (self.encoder.finish(), self.output)
    }
}
