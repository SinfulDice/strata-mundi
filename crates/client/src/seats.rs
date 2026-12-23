//! Who sits on a chair: where their feet are, and where they face.

use crate::world::ClientWorld;
use glam::DVec3;
use strata_core::content::{CHAIR_SEAT, Content, Face, Form, FormKind};
use strata_core::coords::BlockPos;
use strata_core::rig::AttachPoint;

/// The model's feet and yaw (radians, 0 toward -Z, east at a quarter turn) of who sits on
/// the chair at `at`: the seat of the model on that of the chair, their back against its
/// own.
pub fn chair_seat(content: &Content, world: &ClientWorld, at: BlockPos) -> Option<(DVec3, f32)> {
    let form = content.blocks.get(world.block_at(at))?.form?;
    let back = Some(form).filter(|form| form.kind == FormKind::Chair)?;
    let yaw = yaw_toward(Form::back(back)?.opposite());
    let rig = crate::avatar::body_rig(content);
    let sits = rig.and_then(|rig| rig.attachment(AttachPoint::Seat));
    let height = CHAIR_SEAT - sits.map_or(CHAIR_SEAT, |sits| f64::from(sits.local.translation.y));
    let corner = DVec3::new(at.x.into(), at.y.into(), at.z.into());
    Some((corner + DVec3::new(0.5, height, 0.5), yaw))
}

fn yaw_toward(side: Face) -> f32 {
    let (x, _, z) = side.offset();
    (x as f32).atan2(-z as f32)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::path::Path;
    use strata_core::chunk::{BiomeId, BiomeMap, Column};
    use strata_core::content::{FRONTS, Facing};
    use strata_core::coords::ColumnPos;
    use strata_core::pack::PackSet;

    #[test]
    fn the_player_turns_their_back_to_that_of_the_chair() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        let (content, _) = Content::load(&packs, &PackSet::default());
        let chair = content.blocks.key(&"strata:oak_chair".parse().unwrap());
        let form = content.blocks.get(chair.unwrap()).unwrap().form.unwrap();
        for (code, back) in FRONTS.into_iter().enumerate() {
            let mut column = Column::empty(ColumnPos { x: 0, z: 0 });
            column.set(3, 64, 3, form.with(code as u8));
            let mut world = ClientWorld::default();
            world.insert(column, BiomeMap::uniform(BiomeId(0)));
            let (feet, yaw) = chair_seat(&content, &world, BlockPos::new(3, 64, 3)).unwrap();
            assert!((64.0..64.2).contains(&feet.y), "{feet}");
            // A front turned to the viewer is on the side behind their look.
            assert_eq!(Facing::front_toward_viewer(yaw), back);
            assert_eq!(chair_seat(&content, &world, BlockPos::new(3, 65, 3)), None);
            let eyes = feet.y + strata_core::physics::EYE_HEIGHT;
            let told = 64.0 + strata_core::content::SITTING_EYES;
            assert!((eyes - told).abs() < 0.01, "{eyes} drawn, {told} seen from");
        }
    }
}
