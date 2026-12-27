use std::{fmt::Display, sync::Arc};

use wgpu::*;
use winit::{dpi::PhysicalSize, window::Window};

pub struct State {
    pub(crate) config: SurfaceConfiguration,
    pub(crate) device: Device,
    pub(crate) queue: Queue,
    pub(crate) surface: Surface<'static>,
    pub(crate) is_surface_configured: bool,

    pub window: Arc<Window>,
}

pub mod default_state_settings {
    use wgpu::*;

    pub const DEFAULT_INSTANCE_OPTIONS: InstanceDescriptor = InstanceDescriptor {
        backends: Backends::all(),
        flags: InstanceFlags::empty(),
        backend_options: BackendOptions::default(),
        memory_budget_thresholds: MemoryBudgetThresholds::default(),
        display: None,
    };
    pub const DEFAULT_REQUEST_ADAPTER_OPTIONS: RequestAdapterOptions = RequestAdapterOptions {
        power_preference: PowerPreference::HighPerformance,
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

pub struct StateSettings<'a, 'b> {
    instance_options: InstanceDescriptor,
    surface_config: SurfaceConfiguration,
    device_options: DeviceDescriptor<'a>,
    adapter_options: RequestAdapterOptions<'a, 'b>,
}

#[derive(Debug)]
pub enum StateCreationError {
    RequestAdapterError(RequestAdapterError),
    RequestDeviceError(RequestDeviceError),
    CreateSurfaceError(CreateSurfaceError),
}
impl Display for StateCreationError {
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
impl core::error::Error for StateCreationError {}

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

impl State {
    pub async fn new(window: Arc<Window>) -> Result<State, StateCreationError> {
        use default_state_settings::*;

        let instance = Instance::new(DEFAULT_INSTANCE_OPTIONS);

        let adapter = instance
            .request_adapter(&DEFAULT_REQUEST_ADAPTER_OPTIONS)
            .await
            .map_err(StateCreationError::RequestAdapterError)?;

        let (device, queue) = adapter
            .request_device(&DEFAULT_DEVICE_OPTIONS)
            .await
            .map_err(StateCreationError::RequestDeviceError)?;

        let surface = instance
            .create_surface(window.clone())
            .map_err(StateCreationError::CreateSurfaceError)?;

        let config = get_default_surface_configuration(&surface, &adapter);

        Ok(State {
            device,
            queue,
            config,
            surface,

            is_surface_configured: false,

            window,
        })
    }

    pub async fn with_custom_settings<'a, 'b>(
        window: Arc<Window>,
        settings: StateSettings<'a, 'b>,
    ) -> Result<State, StateCreationError> {
        let instance = Instance::new(settings.instance_options);

        let adapter = instance
            .request_adapter(&settings.adapter_options)
            .await
            .map_err(StateCreationError::RequestAdapterError)?;

        let (device, queue) = adapter
            .request_device(&settings.device_options)
            .await
            .map_err(StateCreationError::RequestDeviceError)?;

        let surface = instance
            .create_surface(window.clone())
            .map_err(StateCreationError::CreateSurfaceError)?;
        let config = settings.surface_config;

        Ok(State {
            device,
            queue,
            config,
            surface,
            is_surface_configured: false,
            window,
        })
    }

    pub fn resize(&mut self, dim: PhysicalSize<u32>) {
        self.config.height = dim.height;
        self.config.width = dim.width;
        self.surface.configure(&self.device, &self.config);
        self.is_surface_configured = true;
    }
}
