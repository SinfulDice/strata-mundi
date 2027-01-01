//! The heads laid in the world: no mesh has them, each is drawn as the articulated model
//! it is, with the creatures (one draw call for all those of a species).

use super::ClientWorld;
use crate::creatures::{CreatureFrame, CreatureView, Drawn, Layer};
use glam::{Affine3A, DVec3};
use std::collections::HashMap;
use strata_core::content::{Content, Face, HeadState, RigId};
use strata_core::coords::{BlockPos, ColumnPos};
use strata_core::heads::Head;
use strata_core::rig::Rig;

/// Where the heads of each column are, found the first time they may be seen.
#[derive(Debug, Default)]
pub(super) struct HeadPlaces {
    columns: HashMap<ColumnPos, Vec<BlockPos>>,
}

impl HeadPlaces {
    /// Its blocks changed, or are gone.
    pub fn forget(&mut self, column: ColumnPos) {
        self.columns.remove(&column);
    }

    pub fn clear(&mut self) {
        self.columns.clear();
    }
}

/// A head that may be drawn.
struct Seen<'a> {
    distance: f32,
    pos: BlockPos,
    at: DVec3,
    yaw: f32,
    model: (RigId, &'a Rig),
}

/// Where the middle of its base stands, and where it looks.
fn stand(head: &Head, rig: &Rig, pos: BlockPos, state: HeadState) -> (DVec3, f32) {
    let corner = DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
    let size = head.size.as_dvec3();
    let place = match state {
        // What hangs below its chin rests on the floor.
        HeadState::Floor(_) => DVec3::Y * f64::from(-rig.reach(false).bottom.min(0.0)),
        HeadState::Wall(side) => {
            let back = 0.5 - size.z / 2.0;
            let toward = match side {
                Face::North => DVec3::NEG_Z,
                Face::South => DVec3::Z,
                Face::East => DVec3::X,
                _ => DVec3::NEG_X,
            };
            toward * back + DVec3::Y * (1.0 - size.y) / 2.0
        }
    };
    (corner + DVec3::new(0.5, 0.0, 0.5) + place, state.yaw())
}

impl ClientWorld {
    /// Adds the `count` nearest heads in view, as far as creatures are seen, to an image
    /// whose creatures are gathered: these come first.
    pub fn show_heads(&mut self, view: &CreatureView<'_>, count: u32, frame: &mut CreatureFrame) {
        if count == 0 {
            return;
        }
        self.find_heads(view);
        let mut seen = self.heads_in_view(view);
        seen.sort_unstable_by(|a, b| {
            let cell = |seen: &Seen<'_>| (seen.pos.x, seen.pos.y, seen.pos.z);
            (a.distance.total_cmp(&b.distance)).then(cell(a).cmp(&cell(b)))
        });
        let mut pose: Vec<Affine3A> = Vec::new();
        for head in seen.iter().take(count as usize) {
            let (id, rig) = head.model;
            pose.clear();
            rig.rest_pose(&mut pose);
            let drawn = Drawn {
                rig: id,
                skin: rig.skin,
                over: &[],
                pose: &pose,
                position: view.camera.relative(head.at),
                yaw: head.yaw,
                scale: 1.0,
                light: self.light_at(head.pos),
                flash: 0.0,
            };
            if !frame.add_if_room(Layer::World, &drawn) {
                break;
            }
        }
        frame.batch();
    }

    /// Looks through the columns near enough not known yet.
    fn find_heads(&mut self, view: &CreatureView<'_>) {
        let reach = f64::from(view.distance) + 16.0;
        let camera = view.camera.position;
        let new = self.columns.iter().filter(|(pos, _)| {
            let off = |c: i32, eye: f64| (f64::from(c) * 16.0 + 8.0 - eye).abs() <= reach;
            off(pos.x, camera.x) && off(pos.z, camera.z) && !self.heads.columns.contains_key(pos)
        });
        let is_head = |block| head_at(view.content, block).is_some();
        let found: Vec<(ColumnPos, Vec<BlockPos>)> = new
            .map(|(&pos, column)| {
                let heads = column.find(is_head).into_iter().map(|(pos, _)| pos);
                (pos, heads.collect())
            })
            .collect();
        self.heads.columns.extend(found);
    }

    fn heads_in_view<'a>(&self, view: &CreatureView<'a>) -> Vec<Seen<'a>> {
        let culling = view.culling();
        let places = self.heads.columns.values().flatten();
        places
            .filter_map(|&pos| {
                let (head, state) = head_at(view.content, self.block_at(pos))?;
                let id = head.rig?;
                let rig = view.content.rigs.get(id)?;
                let (at, yaw) = stand(head, rig, pos, state);
                Some(Seen {
                    distance: culling.distance(at, rig.reach(false), 1.0)?,
                    pos,
                    at,
                    yaw,
                    model: (id, rig),
                })
            })
            .collect()
    }

    /// Other packs are in use: heads may be other blocks.
    pub fn forget_heads(&mut self) {
        self.heads.clear();
    }
}

fn head_at(content: &Content, block: strata_core::content::BlockId) -> Option<(&Head, HeadState)> {
    let form = content.blocks.get(block)?.form?;
    Some((content.heads.of_block(form.first)?, form.head()?))
}

#[cfg(test)]
#[path = "heads_tests.rs"]
mod tests;
