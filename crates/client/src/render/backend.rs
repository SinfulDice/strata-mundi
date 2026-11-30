//! Which graphics API opens the device: Vulkan, and on Windows Direct3D 12 as a fallback.

use super::{Gpu, GpuError};
use crate::settings::GraphicsApi;
use std::sync::Arc;
use winit::window::Window;

/// The device and, given a window, its surface, from the same instance.
pub type Opened = (Gpu, Option<wgpu::Surface<'static>>);

impl Gpu {
    /// Tries each API in turn (`candidates`) until a device opens on a real graphics card;
    /// a device that only runs on the processor is kept in case nothing better opens.
    pub fn open(api: GraphicsApi, window: Option<Arc<Window>>) -> Result<Opened, GpuError> {
        let mut software = None;
        let mut failure = None;
        for backends in candidates(api, wgpu::Backends::from_env(), cfg!(windows)) {
            match try_open(backends, window.clone()) {
                Ok(opened) if !is_software(&opened.0) => return Ok(opened),
                Ok(opened) => {
                    tracing::info!(?backends, "graphics adapter runs on the processor");
                    software.get_or_insert(opened);
                }
                Err(error) => {
                    tracing::warn!(?backends, %error, "graphics API unusable");
                    failure = Some(error);
                }
            }
        }
        match (software, failure) {
            (Some(opened), _) => Ok(opened),
            (None, Some(error)) => Err(error),
            (None, None) => Err(GpuError::NoBackend),
        }
    }
}

/// APIs to try, in order: `WGPU_BACKEND` if set, otherwise the setting.
pub fn candidates(
    api: GraphicsApi,
    from_env: Option<wgpu::Backends>,
    windows: bool,
) -> Vec<wgpu::Backends> {
    if let Some(backends) = from_env.filter(|b| !b.is_empty()) {
        return vec![backends];
    }
    match api {
        GraphicsApi::Auto if windows => vec![wgpu::Backends::VULKAN, wgpu::Backends::DX12],
        GraphicsApi::Dx12 if windows => vec![wgpu::Backends::DX12],
        GraphicsApi::Auto | GraphicsApi::Vulkan | GraphicsApi::Dx12 => {
            vec![wgpu::Backends::VULKAN]
        }
    }
}

fn try_open(backends: wgpu::Backends, window: Option<Arc<Window>>) -> Result<Opened, GpuError> {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    descriptor.backends = backends;
    let instance = wgpu::Instance::new(descriptor);
    let surface = window
        .map(|window| instance.create_surface(window))
        .transpose()?;
    let gpu = Gpu::new(instance, surface.as_ref())?;
    Ok((gpu, surface))
}

fn is_software(gpu: &Gpu) -> bool {
    gpu.adapter.get_info().device_type == wgpu::DeviceType::Cpu
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::Backends;

    #[test]
    fn vulkan_first_and_direct3d_only_on_windows() {
        let auto = GraphicsApi::Auto;
        assert_eq!(
            candidates(auto, None, true),
            [Backends::VULKAN, Backends::DX12]
        );
        assert_eq!(candidates(auto, None, false), [Backends::VULKAN]);
        assert_eq!(candidates(GraphicsApi::Dx12, None, true), [Backends::DX12]);
        assert_eq!(
            candidates(GraphicsApi::Dx12, None, false),
            [Backends::VULKAN]
        );
        assert_eq!(
            candidates(GraphicsApi::Vulkan, None, true),
            [Backends::VULKAN]
        );
    }

    #[test]
    fn the_environment_wins() {
        let gl = Some(Backends::GL);
        assert_eq!(candidates(GraphicsApi::Dx12, gl, true), [Backends::GL]);
        let empty = Some(Backends::empty());
        assert_eq!(
            candidates(GraphicsApi::Vulkan, empty, true),
            [Backends::VULKAN]
        );
    }
}
