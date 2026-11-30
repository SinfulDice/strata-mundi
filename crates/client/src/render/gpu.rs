use super::block_pipeline::SECTION_IMMEDIATE_SIZE;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GpuError {
    #[error("no Vulkan or Direct3D 12 graphics adapter found: {0}")]
    NoAdapter(#[from] wgpu::RequestAdapterError),
    #[error("could not open the graphics device: {0}")]
    NoDevice(#[from] wgpu::RequestDeviceError),
    #[error("could not create the window surface: {0}")]
    Surface(#[from] wgpu::CreateSurfaceError),
}

/// The graphics device shared by every window and off-screen target.
pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

impl Gpu {
    /// Vulkan everywhere it works; on Windows without a Vulkan driver, Direct3D 12.
    pub fn create_instance() -> wgpu::Instance {
        let vulkan = instance(wgpu::Backends::VULKAN);
        if cfg!(windows) && !has_adapter(&vulkan) {
            tracing::warn!("no Vulkan adapter: falling back to Direct3D 12");
            return instance(wgpu::Backends::DX12);
        }
        vulkan
    }

    pub fn new(
        instance: wgpu::Instance,
        compatible_surface: Option<&wgpu::Surface<'_>>,
    ) -> Result<Self, GpuError> {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface,
            apply_limit_buckets: false,
        }))?;
        let info = adapter.get_info();
        tracing::info!(name = %info.name, driver = %info.driver, kind = ?info.device_type, "graphics adapter");
        let optional_features = wgpu::Features::TIMESTAMP_QUERY;
        let (device, queue) = pollster::block_on(
            adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("strata device"),
                required_features: wgpu::Features::IMMEDIATES
                    | (adapter.features() & optional_features),
                // Every Vulkan device has at least 256 layers; packs may use more where possible.
                required_limits: wgpu::Limits {
                    max_immediate_size: SECTION_IMMEDIATE_SIZE,
                    max_texture_array_layers: adapter.limits().max_texture_array_layers,
                    ..Default::default()
                }
                .using_resolution(adapter.limits()),
                ..Default::default()
            }),
        )?;
        Ok(Self {
            instance,
            adapter,
            device,
            queue,
        })
    }

    pub fn supports_timestamps(&self) -> bool {
        self.device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
    }
}

fn instance(backends: wgpu::Backends) -> wgpu::Instance {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    descriptor.backends = backends;
    wgpu::Instance::new(descriptor)
}

fn has_adapter(instance: &wgpu::Instance) -> bool {
    !pollster::block_on(instance.enumerate_adapters(wgpu::Backends::VULKAN)).is_empty()
}
