use super::block_pipeline::SECTION_IMMEDIATE_SIZE;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum GpuError {
    #[cfg_attr(windows, error("no Vulkan or Direct3D 12 graphics adapter found: {0}"))]
    #[cfg_attr(not(windows), error("no Vulkan graphics adapter found: {0}"))]
    NoAdapter(#[from] wgpu::RequestAdapterError),
    #[error("could not open the graphics device: {0}")]
    NoDevice(#[from] wgpu::RequestDeviceError),
    #[error("no graphics API to try")]
    NoBackend,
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
    pub(super) fn new(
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

    /// Runs `make`, which creates things on the card: what it made, or why the card refused
    /// (not enough memory, sizes it does not take).
    pub fn guarded<T>(&self, make: impl FnOnce() -> T) -> Result<T, wgpu::Error> {
        let validation = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let memory = self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let made = make();
        let memory = pollster::block_on(memory.pop());
        let validation = pollster::block_on(validation.pop());
        match memory.or(validation) {
            Some(error) => Err(error),
            None => Ok(made),
        }
    }

    pub fn supports_timestamps(&self) -> bool {
        self.device
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
    }
}
