//! What a loaded block answers: its family, support, pictures, and what it does to bodies.

use super::block::{Block, RenderKind};
use super::form::Form;
use super::hit_box::Support;
use super::registry::{BlockId, TextureId};
use super::{Axis, Content, Face, UnrollPart, surface_sixteenths};
use crate::physics::{Climb, LiquidCell};
use crate::shape::Shape;

impl Content {
    /// What each block (by `BlockId`) stops bodies with.
    pub fn barriers(&self) -> Vec<Shape> {
        self.blocks
            .iter()
            .map(|(_, _, block)| block.barrier())
            .collect()
    }

    /// What each block hides from the eyes behind it: doors shut, tinted glass and leaves
    /// too, neither clear glass nor what bodies go through.
    pub fn screens(&self) -> Vec<Shape> {
        (self.blocks.iter())
            .map(|(_, _, block)| match block.see_through {
                true => Shape::Empty,
                false => block.barrier(),
            })
            .collect()
    }

    /// How each block (by `BlockId`) is climbed (ropes, ladders).
    pub fn climbs(&self) -> Vec<Option<Climb>> {
        self.blocks
            .iter()
            .map(|(_, _, block)| block.climb())
            .collect()
    }

    /// The liquid of each block (by `BlockId`), for swimming.
    pub fn liquids(&self) -> Vec<Option<LiquidCell>> {
        self.blocks
            .iter()
            .map(|(_, _, block)| {
                let state = block.fluid?;
                let fluid = self.fluids.get(&state.source)?;
                Some(LiquidCell {
                    motion: fluid.motion,
                    surface: f64::from(surface_sixteenths(state.level)) / 16.0,
                })
            })
            .collect()
    }
}

impl Block {
    /// The block standing for its whole family (item, name): the upright variant, the
    /// floor one of a torch, or the source of a liquid.
    pub fn family(&self, id: BlockId) -> BlockId {
        if let Some(form) = self.form {
            return form.first;
        }
        match (self.orientation, self.attachment, self.fluid) {
            (Some(o), _, _) => o.along(Axis::Y),
            (_, Some(a), _) => a.family().unwrap_or(id),
            (_, _, Some(fluid)) => fluid.source,
            _ => self.facing.map_or(id, |f| f.family()),
        }
    }

    /// Side of the neighbour that must stay solid under it, and whether the same block may
    /// stand in for it (vines hang from vines).
    pub fn support(&self) -> Option<Support> {
        if let Some(unroll) = self.unrolls {
            let side = unroll.toward().opposite();
            return Some(match unroll.part {
                UnrollPart::Foot => Support::new(side, true).or_walls(),
                UnrollPart::Rest => Support::new(side, true).or(unroll.foot),
            });
        }
        if let Some(form) = self.form {
            return form.support();
        }
        match (self.attachment, self.rooted, self.hanging) {
            (Some(a), _, _) => Some(Support::new(a.support, false)),
            (None, true, _) => Some(Support::new(Face::Down, false)),
            (None, false, true) => Some(Support::new(Face::Up, true)),
            (None, false, false) => None,
        }
    }

    /// The picture of its item when it is drawn flat: its own, or that of a plant.
    pub fn flat_icon(&self) -> Option<TextureId> {
        (self.icon)
            .or_else(|| (self.render == RenderKind::Cross).then(|| self.texture(Face::North)))
    }

    /// The shape of its item, on icons and on the ground.
    pub fn item_shape(&self) -> Shape {
        self.form.map_or(self.shape, |form| form.item_shape())
    }

    /// How bodies inside it climb.
    pub fn climb(&self) -> Option<Climb> {
        let trapdoor = self.form.and_then(Form::trapdoor);
        if let Some(open) = trapdoor.filter(|trapdoor| trapdoor.open) {
            return Some(Climb::AboveLadder(open.side));
        }
        let side = self.form.and_then(Form::back);
        (self.climbable).then(|| side.map_or(Climb::Rope, Climb::Side))
    }

    /// What it stops bodies with.
    pub fn barrier(&self) -> Shape {
        if self.solid { self.shape } else { Shape::Empty }
    }

    pub fn texture(&self, face: Face) -> TextureId {
        self.faces[face.index()]
    }

    /// Neighbours of an opaque block do not need their shared face drawn.
    pub fn is_opaque(&self) -> bool {
        self.render == RenderKind::Opaque && self.shape.is_full()
    }
}
