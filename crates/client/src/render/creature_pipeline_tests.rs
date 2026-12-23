use super::*;
use crate::render::{Renderer, TextureFiltering};
use std::path::Path;
use strata_core::pack::PackSet;

/// A card that checks everything and draws nothing.
fn card(max_buffer_size: u64) -> Gpu {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::NOOP;
    descriptor.backend_options.noop.enable = true;
    let instance = wgpu::Instance::new(descriptor);
    let mut gpu = Gpu::new(instance, None).unwrap();
    let smaller = gpu.adapter.request_device(&wgpu::DeviceDescriptor {
        required_features: gpu.device.features(),
        required_limits: wgpu::Limits {
            max_buffer_size,
            ..gpu.device.limits()
        },
        ..Default::default()
    });
    (gpu.device, gpu.queue) = pollster::block_on(smaller).unwrap();
    gpu
}

const MEGABYTE: u64 = 1 << 20;

fn game() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

#[test]
fn what_the_card_refuses_leaves_the_creatures_as_they_were() {
    let mut content = game();
    let gpu = card(MEGABYTE);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let filtering = TextureFiltering::default();
    let renderer = gpu.guarded(|| Renderer::new(&gpu, format, &content.textures, filtering));
    let mut creatures = renderer.unwrap().creatures;
    creatures.load(&gpu, &content, 0).unwrap();
    let skins = creatures.frame.skins.clone();
    assert_eq!(skins.len(), content.skins.len() + 1);
    // More faces than the card holds.
    let cow = content.rigs.key(&"strata:cow".parse().unwrap()).unwrap();
    let cubes = &mut content.rigs.get_mut(cow).unwrap().cubes;
    let cube = cubes[0].clone();
    cubes.resize(2000, cube);
    assert!(creatures.load(&gpu, &content, 16).is_err());
    assert_eq!(creatures.frame.skins, skins);
    assert!(creatures.models.is_some());
}

#[test]
fn a_custom_skin_is_drawn_from_its_own_place() {
    let content = game();
    let gpu = card(MEGABYTE);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut creatures =
        Renderer::new(&gpu, format, &content.textures, TextureFiltering::default()).creatures;
    creatures.load(&gpu, &content, 0).unwrap();
    let skin = content.skins.get(SkinId::MISSING).unwrap();
    for _ in 0..2 {
        gpu.guarded(|| creatures.set_custom_skin(&gpu, skin))
            .unwrap();
        assert_eq!(creatures.frame.skins.len(), content.skins.len() + 1);
        let custom = creatures.frame.custom_skin.unwrap();
        assert_eq!(usize::from(custom.0), content.skins.len());
    }
}
