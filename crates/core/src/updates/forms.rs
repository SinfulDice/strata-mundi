//! Forms that follow their surroundings (stairs corners, wall and fence links, hinges), and where a block
//! laid by hand goes: the same rules for the server and the client's prediction.

use super::rules::{Cell, UpdateRules};
use crate::content::{
    Axis, BlockId, DoorState, FRONTS, Face, Facing, Form, FormKind, GateState, Half, HeadState,
    SignState, StairsState, TrapdoorState, WallState,
};
use crate::coords::BlockPos;
use crate::raycast::RayHit;
use crate::shape::UNIT;

/// How a block is being laid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Laying {
    /// Face of the block clicked.
    pub clicked: Face,
    /// Where on it, in sixteenths (`RayHit::at`).
    pub at: [u8; 3],
    /// Where the player looks (radians, 0 toward -Z).
    pub yaw: f32,
}

impl From<Face> for Laying {
    fn from(clicked: Face) -> Self {
        Self {
            clicked,
            at: [UNIT / 2; 3],
            yaw: 0.0,
        }
    }
}

impl Laying {
    pub fn new(hit: RayHit, yaw: f32) -> Self {
        Self {
            clicked: hit.face,
            at: hit.at,
            yaw,
        }
    }

    /// The click is in the upper half of the clicked block.
    fn is_high(self) -> bool {
        self.at[1] > UNIT / 2
    }

    fn half(self) -> Half {
        Half::laid(self.clicked, self.is_high())
    }

    /// The side the player looks toward.
    fn ahead(self) -> Face {
        Facing::front_toward_viewer(self.yaw).opposite()
    }

    /// The click is on the side `side` of the middle of the clicked block.
    fn is_toward(self, side: Face) -> bool {
        let middle = UNIT / 2;
        match side {
            Face::East => self.at[0] > middle,
            Face::West => self.at[0] < middle,
            Face::South => self.at[2] > middle,
            Face::North => self.at[2] < middle,
            Face::Up => self.at[1] > middle,
            Face::Down => self.at[1] < middle,
        }
    }

    /// Sides of walls to try, the clicked one first, then the one looked at.
    fn walls(self) -> impl Iterator<Item = Face> {
        let clicked = Some(self.clicked.opposite()).filter(|side| FRONTS.contains(side));
        clicked.into_iter().chain([self.ahead()]).chain(FRONTS)
    }

    /// On the floor first, unless a wall is clicked.
    fn standing_or_hung(self, standing: u8, hung: impl Fn(Face) -> u8) -> Vec<u8> {
        let walls = self.walls().map(hung);
        match FRONTS.contains(&self.clicked) {
            true => walls.chain([standing]).collect(),
            false => [standing].into_iter().chain(walls).collect(),
        }
    }

    /// States of a form just laid, before it joins its neighbours, best first: the first
    /// one something holds is taken.
    fn states(self, kind: FormKind, hinge_right: impl FnOnce(Face) -> bool) -> Vec<u8> {
        let (ahead, top) = (self.ahead(), self.half() == Half::Top);
        let side = |face: Face| FRONTS.iter().position(|&f| f == face).unwrap_or(0) as u8;
        match kind {
            FormKind::Slab => vec![self.half().code()],
            FormKind::Stairs => {
                let corner = crate::content::Corner::Straight;
                vec![
                    StairsState {
                        rise: ahead,
                        top,
                        corner,
                    }
                    .code(),
                ]
            }
            FormKind::Door => {
                let right = hinge_right(ahead);
                vec![
                    DoorState {
                        side: ahead.opposite(),
                        right,
                        open: false,
                        upper: false,
                    }
                    .code(),
                ]
            }
            FormKind::Trapdoor => {
                let side = self.walls().next().unwrap_or(ahead);
                vec![
                    TrapdoorState {
                        side,
                        top,
                        open: false,
                    }
                    .code(),
                ]
            }
            FormKind::Gate => vec![
                GateState {
                    side: ahead,
                    open: false,
                }
                .code(),
            ],
            FormKind::Ladder | FormKind::Shelf | FormKind::Painting(..) => {
                self.walls().map(side).collect()
            }
            FormKind::Chair => vec![side(ahead)],
            FormKind::Chain => vec![match self.clicked.axis() {
                Axis::Y => 0,
                Axis::X => 1,
                Axis::Z => 2,
            }],
            FormKind::Sign | FormKind::Banner => {
                let standing = SignState {
                    front: ahead.opposite(),
                    wall: false,
                };
                let hung = |wall: Face| SignState {
                    front: wall.opposite(),
                    wall: true,
                };
                self.standing_or_hung(standing.code(), |wall| hung(wall).code())
            }
            FormKind::Head => {
                let standing = HeadState::facing(self.yaw + std::f32::consts::PI);
                self.standing_or_hung(standing.code(), |wall| HeadState::Wall(wall).code())
            }
            FormKind::Wall
            | FormKind::Fence
            | FormKind::Table
            | FormKind::Carpet
            | FormKind::Pot => vec![0],
        }
    }
}

impl UpdateRules {
    /// The block a slab `laid` against `hit` completes: the clicked one, or the other half
    /// already in the cell in front, unless the slab takes the place of the clicked block
    /// (grass). Gives the cell and the double slab.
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
        if self.is_replaceable(block_at(hit.block)?) {
            return None;
        }
        let front = hit.block.neighbour(hit.face);
        half_in(front)
            .filter(|&half| half != Half::Double)
            .map(|_| (front, double))
    }

    /// `form` as laid by the player among its neighbours, if something holds it there.
    pub(super) fn laid_form(
        &self,
        form: Form,
        laying: Laying,
        neighbour: impl Fn(Face) -> Cell,
    ) -> Option<BlockId> {
        let hinge = |ahead| self.hinge_right(form, laying, ahead, &neighbour);
        for state in laying.states(form.kind, hinge) {
            let laid = Form { state, ..form };
            let wall = laid.painting().map(|painting| painting.wall);
            let hung = wall
                .is_none_or(|wall| self.cell_holds(neighbour(wall), wall.opposite()) == Some(true));
            if hung && self.is_supported(form.with(state), &neighbour)? {
                return Some(self.joined_form(Form { state, ..form }, neighbour));
            }
        }
        None
    }

    /// Which hand a new door's hinge goes to: the other hand than that of a door beside it
    /// (they open together, `DoorState::pairs_with`), else against a wall, else the side clicked.
    fn hinge_right(
        &self,
        form: Form,
        laying: Laying,
        ahead: Face,
        neighbour: &impl Fn(Face) -> Cell,
    ) -> bool {
        let base = DoorState {
            side: ahead.opposite(),
            right: false,
            open: false,
            upper: false,
        };
        let left = base.hinge();
        let right = left.opposite();
        let door = |side: Face| match neighbour(side) {
            Cell::Block(block) => self
                .form(block)
                .filter(|other| other.first == form.first)
                .and_then(Form::door)
                .filter(|other| !other.upper && other.side == base.side),
            _ => None,
        };
        let wall = |side: Face| self.cell_is_covered(neighbour(side), side.opposite());
        match (door(left), door(right)) {
            (Some(other), None) | (None, Some(other)) => return !other.right,
            _ => {}
        }
        match (wall(left), wall(right)) {
            (true, false) => false,
            (false, true) => true,
            _ => laying.is_toward(right),
        }
    }

    fn cell_is_covered(&self, cell: Cell, face: Face) -> bool {
        matches!(cell, Cell::Block(block) if self.covers(block, face))
    }

    /// The block `block` becomes among its neighbours, when that changes it.
    pub fn joined(&self, block: BlockId, neighbour: impl Fn(Face) -> Cell) -> Option<BlockId> {
        let Some(form) = self.form(block) else {
            return self.hardened(block, neighbour);
        };
        let joined = self.joined_form(form, neighbour);
        (joined != block).then_some(joined)
    }

    fn joined_form(&self, form: Form, neighbour: impl Fn(Face) -> Cell) -> BlockId {
        let state = match form.kind {
            FormKind::Stairs => StairsState::from_code(form.state)
                .joined(|side| match neighbour(side) {
                    Cell::Block(block) => self.form(block)?.stairs(),
                    _ => None,
                })
                .code(),
            FormKind::Wall => self
                .joined_wall(WallState::from_code(form.state), neighbour)
                .code(),
            FormKind::Fence => self.links(form.state, neighbour, |block, face| {
                self.links_fence(block, face)
            }),
            FormKind::Table => self.links(form.state, neighbour, |block, _| {
                self.is_kind(block, FormKind::Table)
            }),
            _ => form.state,
        };
        form.with(state)
    }

    /// The sides (bits in the order of `FRONTS`) whose neighbour is one `joins` accepts,
    /// given its touching face. An unloaded neighbour changes nothing: it tells once it
    /// is there.
    fn links(
        &self,
        before: u8,
        neighbour: impl Fn(Face) -> Cell,
        joins: impl Fn(BlockId, Face) -> bool,
    ) -> u8 {
        let mut links = 0;
        for (bit, side) in FRONTS.into_iter().enumerate() {
            let linked = match neighbour(side) {
                Cell::Unloaded => before & (1 << bit) != 0,
                Cell::Wall => false,
                Cell::Block(block) => joins(block, side.opposite()),
            };
            links |= u8::from(linked) << bit;
        }
        links
    }

    fn joined_wall(&self, wall: WallState, neighbour: impl Fn(Face) -> Cell) -> WallState {
        let links = self.links(wall.links, &neighbour, |block, face| {
            self.links_wall(block, face)
        });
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

    /// Whether a wall joins `block` through its side `face`: another wall, a gate's post,
    /// or a whole side.
    fn links_wall(&self, block: BlockId, face: Face) -> bool {
        self.is_kind(block, FormKind::Wall) || self.links_post(block, face)
    }

    fn links_fence(&self, block: BlockId, face: Face) -> bool {
        self.is_kind(block, FormKind::Fence) || self.links_post(block, face)
    }

    fn links_post(&self, block: BlockId, face: Face) -> bool {
        let gate = self.form(block).and_then(Form::gate);
        gate.is_some_and(|gate| gate.reaches(face)) || self.covers(block, face)
    }

    fn is_kind(&self, block: BlockId, kind: FormKind) -> bool {
        self.form(block).is_some_and(|form| form.kind == kind)
    }
}
