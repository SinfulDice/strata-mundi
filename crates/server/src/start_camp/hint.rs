//! What the camp's scribbled map marks: the ground above the nearest deposit of the
//! hint's ores, on dry land (a vein under the sea or a lake is left out).

use strata_core::camp::StartCamp;
use strata_core::coords::BlockPos;
use strata_worldgen::{Feature, Generator};

pub fn hint(generator: &Generator, camp: &StartCamp, from: BlockPos) -> Option<BlockPos> {
    let hint = camp.hint.as_ref()?;
    let r = hint.radius;
    let features = &generator.content().features;
    let sea_level = generator.content().terrain.sea_level;
    let veins = generator.deposits_near((from.x - r, from.z - r), (from.x + r, from.z + r));
    let distance = |pos: BlockPos| {
        let (dx, dz) = (i64::from(pos.x - from.x), i64::from(pos.z - from.z));
        dx * dx + dz * dz
    };
    let nearest = (veins.iter())
        .filter(|vein| match features.get(vein.feature) {
            Some(Feature::Deposit(deposit)) => hint.ores.contains(&deposit.ore),
            _ => false,
        })
        .map(|vein| vein.center)
        .filter(|&center| distance(center) <= i64::from(r) * i64::from(r))
        .filter(|center| generator.surface_height(center.x, center.z) >= sea_level)
        .min_by_key(|&center| (distance(center), center.x, center.z))?;
    let y = generator.surface_height(nearest.x, nearest.z) + 1;
    Some(BlockPos::new(nearest.x, y, nearest.z))
}
