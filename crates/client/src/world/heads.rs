//! The heads laid in the world: no mesh has them, each is drawn as the articulated model
//! it is, with the creatures (one draw call for all those of a species).

use super::ClientWorld;
use crate::creatures::{CreatureFrame, CreatureView, Drawn, Layer};
use glam::{Affine3A, DVec3};
use std::collections::{HashMap, HashSet};
use strata_core::content::{BlockId, Content, Face, HeadState, RigId};
use strata_core::coords::{BlockPos, ColumnPos};
use strata_core::heads::Head;
use strata_core::rig::Rig;

/// Where the heads of each column are, found the first time they may be seen.
#[derive(Debug, Default)]
pub(super) struct HeadPlaces {
    columns: HashMap<ColumnPos, Vec<Laid>>,
    /// The blocks that are heads, learnt with the first columns.
    heads: HashSet<BlockId>,
}

/// One of them: where, how, and its model.
#[derive(Debug, Clone, Copy)]
struct Laid {
    pos: BlockPos,
    at: DVec3,
    yaw: f32,
    rig: RigId,
}

impl HeadPlaces {
    /// One of its blocks became another: nothing to look for again unless one is a head.
    pub fn changed(&mut self, column: ColumnPos, before: BlockId, after: BlockId) {
        if self.heads.contains(&before) || self.heads.contains(&after) {
            self.forget(column);
        }
    }

    /// It is another one, or gone.
    pub fn forget(&mut self, column: ColumnPos) {
        self.columns.remove(&column);
    }

    pub fn clear(&mut self) {
        self.columns.clear();
        self.heads.clear();
    }
}

/// A head that may be drawn.
struct Seen<'a> {
    distance: f32,
    laid: Laid,
    rig: &'a Rig,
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
            let cell = |seen: &Seen<'_>| (seen.laid.pos.x, seen.laid.pos.y, seen.laid.pos.z);
            (a.distance.total_cmp(&b.distance)).then(cell(a).cmp(&cell(b)))
        });
        let mut pose: Vec<Affine3A> = Vec::new();
        for head in seen.iter().take(count as usize) {
            let (laid, rig) = (head.laid, head.rig);
            pose.clear();
            rig.rest_pose(&mut pose);
            let drawn = Drawn {
                rig: laid.rig,
                skin: rig.skin,
                over: &[],
                pose: &pose,
                position: view.camera.relative(laid.at),
                yaw: laid.yaw,
                scale: 1.0,
                light: self.light_at(laid.pos),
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
        let new = (self.columns.iter())
            .filter(|(pos, _)| is_near(**pos, view) && !self.heads.columns.contains_key(pos));
        let is_head = |block| head_at(view.content, block).is_some();
        let found: Vec<(ColumnPos, Vec<Laid>)> = new
            .map(|(&pos, column)| {
                let heads = column.find(is_head).into_iter();
                let laid = heads.filter_map(|(pos, block)| laid(view.content, pos, block));
                (pos, laid.collect())
            })
            .collect();
        if !found.is_empty() && self.heads.heads.is_empty() {
            let blocks = view.content.blocks.iter().map(|(key, ..)| key);
            self.heads.heads = blocks.filter(|&block| is_head(block)).collect();
        }
        self.heads.columns.extend(found);
    }

    fn heads_in_view<'a>(&self, view: &CreatureView<'a>) -> Vec<Seen<'a>> {
        let culling = view.culling();
        let near = (self.heads.columns.iter()).filter(|(pos, _)| is_near(**pos, view));
        near.flat_map(|(_, heads)| heads)
            .filter_map(|&laid| {
                let rig = view.content.rigs.get(laid.rig)?;
                Some(Seen {
                    distance: culling.distance(laid.at, rig.reach(false), 1.0)?,
                    laid,
                    rig,
                })
            })
            .collect()
    }

    /// Other packs are in use: heads may be other blocks.
    pub fn forget_heads(&mut self) {
        self.heads.clear();
    }
}

fn is_near(column: ColumnPos, view: &CreatureView<'_>) -> bool {
    let reach = f64::from(view.distance) + 16.0;
    let camera = view.camera.position;
    let off = |c: i32, eye: f64| (f64::from(c) * 16.0 + 8.0 - eye).abs() <= reach;
    off(column.x, camera.x) && off(column.z, camera.z)
}

fn laid(content: &Content, pos: BlockPos, block: BlockId) -> Option<Laid> {
    let (head, state) = head_at(content, block)?;
    let rig = head.rig?;
    let (at, yaw) = stand(head, content.rigs.get(rig)?, pos, state);
    Some(Laid { pos, at, yaw, rig })
}

fn head_at(content: &Content, block: BlockId) -> Option<(&Head, HeadState)> {
    let form = content.blocks.get(block)?.form?;
    Some((content.heads.of_block(form.first)?, form.head()?))
}

#[cfg(test)]
#[path = "heads_tests.rs"]
mod tests;
