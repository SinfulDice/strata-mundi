//! The patterns of the banners hung in the world: one painted rectangle per layer, just
//! in front of the cloth, kept with the writing of the signs (`SignInk`).

use crate::models::{ModelVertex, tint_of};
use glam::{DVec3, Vec3};
use strata_core::banner::{BannerLayers, MAX_BANNER_LAYERS};
use strata_core::content::{Content, Face, Paint};
use strata_core::light::{MAX_LIGHT, PackedLight};

/// Half the side of the cloth, in blocks.
const HALF: f32 = 7.0 / 16.0;
/// The part of a pattern's texture the cloth shows, as the block's own front.
const LEFT: f32 = 1.0 / 16.0;
const RIGHT: f32 = 15.0 / 16.0;
const BOTTOM: f32 = 14.0 / 16.0;
/// All the layers together stay within this much of the cloth, in blocks.
const THICKNESS: f32 = 1.0 / 32.0;

/// A banner whose patterns are seen.
#[derive(Debug, Clone, PartialEq)]
pub struct HungBanner {
    /// Texture and colour of each layer, the lowest first.
    pub layers: Vec<(u32, [u8; 4])>,
    pub centre: DVec3,
    pub front: Face,
    pub light: PackedLight,
}

/// What is drawn for `layers`; those the packs do not know are left out.
pub fn painted_layers(content: &Content, layers: &BannerLayers) -> Vec<(u32, [u8; 4])> {
    (layers.0.iter().take(MAX_BANNER_LAYERS))
        .filter_map(|layer| {
            let pattern = content.banners.position(&layer.pattern)?;
            let texture = content.banners.patterns().get(pattern)?.texture;
            let dye = content.dyes.get(&layer.dye)?;
            Some((u32::from(texture.0), tint_of(Paint::of(dye.color))))
        })
        .collect()
}

pub fn place(banner: &HungBanner, anchor: DVec3, out: &mut Vec<ModelVertex>) {
    let (x, _, z) = banner.front.offset();
    let front = Vec3::new(x as f32, 0.0, z as f32);
    let right = Vec3::new(front.z, 0.0, -front.x);
    let origin = (banner.centre - anchor).as_vec3();
    let max = f32::from(MAX_LIGHT);
    let light = [banner.light.sky(), banner.light.block()].map(|level| f32::from(level) / max);
    for (index, &(layer, tint)) in banner.layers.iter().enumerate() {
        let lift = THICKNESS * (index + 1) as f32 / MAX_BANNER_LAYERS as f32;
        let corner = |side: f32, up: f32, uv: [f32; 2]| ModelVertex {
            position: (origin + front * lift + right * side + Vec3::Y * up).to_array(),
            uv,
            layer,
            shade: shade(banner.front),
            light,
            tint,
        };
        let [a, b, c, d] = [
            corner(-HALF, -HALF, [LEFT, BOTTOM]),
            corner(HALF, -HALF, [RIGHT, BOTTOM]),
            corner(HALF, HALF, [RIGHT, 0.0]),
            corner(-HALF, HALF, [LEFT, 0.0]),
        ];
        out.extend([a, b, c, a, c, d]);
    }
}

/// As the cloth behind, drawn with the blocks.
fn shade(front: Face) -> f32 {
    match front {
        Face::East | Face::West => 0.6,
        _ => 0.8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_layer_lies_over_the_one_before() {
        let banner = HungBanner {
            layers: vec![(3, [1; 4]), (4, [2; 4])],
            centre: DVec3::new(100.5, 64.5, -20.5),
            front: Face::South,
            light: PackedLight::new(15, 0),
        };
        let mut vertices = Vec::new();
        place(&banner, banner.centre, &mut vertices);
        assert_eq!(vertices.len(), 12);
        assert!(vertices[0].position[2] < vertices[6].position[2]);
        assert!(vertices.iter().all(|v| v.position[2] <= THICKNESS));
        assert_eq!((vertices[0].layer, vertices[6].layer), (3, 4));
        // Seen from the south, the left of the cloth is to the west.
        assert!(vertices[0].position[0] < 0.0 && vertices[0].uv[0] < 0.5);
    }
}
