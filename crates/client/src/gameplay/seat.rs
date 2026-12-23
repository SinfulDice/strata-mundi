//! Sitting on a chair.

use super::Gameplay;
use crate::world::ClientWorld;
use strata_core::content::{Content, Face, Form, FormKind};
use strata_core::coords::BlockPos;

impl Gameplay {
    /// In a boat or on a chair, the server alone moves the player.
    pub(super) fn follow_seat(&mut self) {
        let held = self.is_riding() || self.seat.is_some();
        if let Some(player) = &mut self.player {
            player.riding = held;
        }
    }

    /// Just seated, the player looks where the chair does; they may then look around.
    pub(super) fn face_chair_front(&mut self) {
        let yaw = (self.seat).and_then(|at| chair_yaw(&self.info.content, &self.view.world, at));
        if let Some(yaw) = yaw {
            self.camera.yaw = yaw;
        }
    }
}

/// The yaw (radians, 0 toward -Z, east at a quarter turn) of who sits on the chair at
/// `at`, their back against its own.
fn chair_yaw(content: &Content, world: &ClientWorld, at: BlockPos) -> Option<f32> {
    let form = content.blocks.get(world.block_at(at))?.form?;
    let back = Some(form).filter(|form| form.kind == FormKind::Chair)?;
    Some(yaw_toward(Form::back(back)?.opposite()))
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
            let yaw = chair_yaw(&content, &world, BlockPos::new(3, 64, 3)).unwrap();
            // A front turned to the viewer is on the side behind their look.
            assert_eq!(Facing::front_toward_viewer(yaw), back);
            assert_eq!(chair_yaw(&content, &world, BlockPos::new(3, 65, 3)), None);
        }
    }
}
