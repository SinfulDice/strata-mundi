//! Forms that follow their surroundings (stairs corners, wall links), and where a block
//! laid by hand goes: the same rules for the server and the client's prediction.

use super::rules::{Cell, UpdateRules};
use crate::content::{BlockId, FRONTS, Face, Facing, Form, FormKind, Half, StairsState, WallState};
use crate::coords::BlockPos;
use crate::raycast::RayHit;
use crate::shape::UNIT;

/// How a block is being laid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Laying {
    /// Face of the block clicked.
    pub clicked: Face,
    /// The click is in the upper half of the clicked block.
    pub upper: bool,
    /// Where the player looks (radians, 0 toward -Z).
    pub yaw: f32,
}

impl From<Face> for Laying {
    fn from(clicked: Face) -> Self {
        Self {
            clicked,
            upper: false,
            yaw: 0.0,
        }
    }
}

impl Laying {
    pub fn new(hit: RayHit, yaw: f32) -> Self {
        Self {
            clicked: hit.face,
            upper: hit.at[1] > UNIT / 2,
            yaw,
        }
    }

    /// State of a form just laid, before it joins its neighbours.
    fn state(self, kind: FormKind) -> u8 {
        let half = Half::laid(self.clicked, self.upper);
        match kind {
            FormKind::Slab => half.code(),
            FormKind::Stairs => StairsState {
                rise: Facing::front_toward_viewer(self.yaw).opposite(),
                top: half == Half::Top,
                corner: crate::content::Corner::Straight,
            }
            .code(),
            FormKind::Wall => 0,
        }
    }
}

impl UpdateRules {
    /// The block a slab `laid` against `hit` completes: the clicked one, or the other half
    /// already in the cell in front. Gives the cell and the double slab.
    pub fn completed_slab(
        &self,
        laid: BlockId,
        hit: RayHit,
        block_at: impl Fn(BlockPos) -> Option<BlockId>,
    ) -> Option<(BlockPos, BlockId)> {
        let form = self.form(laid).filter(|form| form.kind == FormKind::Slab)?;
        let half_in = |pos: BlockPos| {
            let there = self.form(block_at(pos)?)?;
            (there.first == form.first).then(|| there.slab()).flatten()
        };
        let double = form.with(Half::Double.code());
        if half_in(hit.block).is_some_and(|half| half.completed_from(hit.face)) {
            return Some((hit.block, double));
        }
        let front = hit.block.neighbour(hit.face);
        half_in(front)
            .filter(|&half| half != Half::Double)
            .map(|_| (front, double))
    }

    /// `form` as laid by the player among its neighbours.
    pub(super) fn laid_form(
        &self,
        form: Form,
        laying: Laying,
        neighbour: impl Fn(Face) -> Cell,
    ) -> BlockId {
        let laid = Form {
            state: laying.state(form.kind),
            ..form
        };
        self.joined_form(laid, neighbour)
    }

    /// The block `block` becomes among its neighbours, when that changes it.
    pub fn joined(&self, block: BlockId, neighbour: impl Fn(Face) -> Cell) -> Option<BlockId> {
        let form = self.form(block)?;
        let joined = self.joined_form(form, neighbour);
        (joined != block).then_some(joined)
    }

    fn joined_form(&self, form: Form, neighbour: impl Fn(Face) -> Cell) -> BlockId {
        let state = match form.kind {
            FormKind::Slab => form.state,
            FormKind::Stairs => StairsState::from_code(form.state)
                .joined(|side| match neighbour(side) {
                    Cell::Block(block) => self.form(block)?.stairs(),
                    _ => None,
                })
                .code(),
            FormKind::Wall => self
                .joined_wall(WallState::from_code(form.state), neighbour)
                .code(),
        };
        form.with(state)
    }

    /// An unloaded neighbour changes nothing: it tells once it is there.
    fn joined_wall(&self, wall: WallState, neighbour: impl Fn(Face) -> Cell) -> WallState {
        let mut links = 0;
        for (bit, side) in FRONTS.into_iter().enumerate() {
            let linked = match neighbour(side) {
                Cell::Unloaded => wall.links & (1 << bit) != 0,
                Cell::Wall => false,
                Cell::Block(block) => self.links_wall(block, side.opposite()),
            };
            links |= u8::from(linked) << bit;
        }
        let (post, raised) = match neighbour(Face::Up) {
            Cell::Unloaded => (wall.post, wall.raised),
            Cell::Wall => (false, false),
            Cell::Block(above) => match self.form(above).and_then(Form::wall) {
                Some(above) => (above.post, true),
                None => (self.stands(above), self.covers(above, Face::Down)),
            },
        };
        WallState::new(links, post, raised)
    }

    /// Whether a wall joins `block` through its side `face`: another wall, or a whole side.
    fn links_wall(&self, block: BlockId, face: Face) -> bool {
        let wall = self
            .form(block)
            .is_some_and(|form| form.kind == FormKind::Wall);
        wall || self.covers(block, face)
    }
}
