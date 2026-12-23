use super::forms::Laying;
use crate::content::{
    Attachment, BlockId, Content, Face, FireDef, Flammability, Fluid, FluidLevel, FluidState, Form,
    Orientation, RenderKind, Support,
};
use crate::structure::StructureRules;
use std::collections::BTreeMap;

/// What block updates need to know about each block, indexed by `BlockId`.
#[derive(Debug, Clone, Default)]
pub struct UpdateRules {
    traits: Vec<Traits>,
    fluids: BTreeMap<BlockId, Fluid>,
    structure: StructureRules,
}

#[derive(Debug, Clone, Copy, Default)]
struct Traits {
    solid: bool,
    /// Its sides are whole faces of solid, opaque matter (bits by `Face::index`).
    covered: u8,
    /// Sides something may stand on or lean against.
    holding: u8,
    form: Option<Form>,
    /// A block laid against it takes its place (grass).
    replaceable: bool,
    support: Option<Support>,
    orientation: Option<Orientation>,
    attachment: Option<Attachment>,
    /// A liquid may flow into it, sweeping it away (air, plants).
    open: bool,
    fluid: Option<FluidState>,
    flammability: Option<Flammability>,
    fire: Option<FireDef>,
    /// A liquid that puts fires out.
    douses: bool,
    /// What such a liquid sets it into.
    hardens: Option<BlockId>,
}

/// A block as seen by the simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// Its column is not loaded: whoever needs it waits.
    Unloaded,
    /// Beyond the world's border or height: behaves like a solid wall.
    Wall,
    Block(BlockId),
}

impl UpdateRules {
    pub fn new(content: &Content) -> Self {
        let traits = content
            .blocks
            .iter()
            .map(|(id, _, block)| Traits {
                solid: block.solid,
                covered: match block.solid
                    && block.render == RenderKind::Opaque
                    && !block.form.is_some_and(|form| form.kind.is_used())
                {
                    true => block.shape.covered(),
                    false => 0,
                },
                holding: Face::ALL
                    .into_iter()
                    .filter(|&face| block.solid && block.shape.holds(face))
                    .fold(0, |bits, face| bits | (1 << face.index())),
                form: block.form,
                replaceable: block.replaceable,
                support: block.support(),
                orientation: block.orientation,
                attachment: block.attachment,
                open: id == BlockId::AIR
                    || (!block.solid
                        && block.form.is_none()
                        && block.fluid.is_none()
                        && (block.replaceable || block.support().is_some())),
                fluid: block.fluid,
                flammability: block.flammability,
                fire: block.fire,
                hardens: block.hardens,
                douses: block.fluid.is_some_and(|state| {
                    content
                        .fluids
                        .get(&state.source)
                        .is_some_and(|fluid| fluid.puts_out_fire)
                }),
            })
            .collect();
        Self {
            traits,
            fluids: content.fluids.clone(),
            structure: StructureRules::new(content),
        }
    }

    fn traits(&self, block: BlockId) -> Traits {
        self.traits
            .get(usize::from(block.0))
            .copied()
            .unwrap_or_default()
    }

    pub fn structure(&self) -> &StructureRules {
        &self.structure
    }

    pub fn is_solid(&self, block: BlockId) -> bool {
        self.traits(block).solid
    }

    pub fn form(&self, block: BlockId) -> Option<Form> {
        self.traits(block).form
    }

    /// Whether the side `face` of `block` is whole, solid and opaque.
    pub(super) fn covers(&self, block: BlockId, face: Face) -> bool {
        self.traits(block).covered & (1 << face.index()) != 0
    }

    /// Whether something may stand on or lean against the side `face` of `block`.
    pub fn holds(&self, block: BlockId, face: Face) -> bool {
        self.traits(block).holding & (1 << face.index()) != 0
    }

    /// A thing standing on what is beneath it (a torch, a flower).
    pub(super) fn stands(&self, block: BlockId) -> bool {
        let support = self.traits(block).support;
        support.is_some_and(|support| support.side == Face::Down)
    }

    pub fn fluid_state(&self, block: BlockId) -> Option<FluidState> {
        self.traits(block).fluid
    }

    pub fn fluid(&self, source: BlockId) -> Option<&Fluid> {
        self.fluids.get(&source)
    }

    /// Whether `block` can stand where `neighbour` describes its surroundings: rooted
    /// plants need a solid block beneath, hanging ones a solid or identical block above,
    /// torches their wall. `None` when the support is not loaded.
    pub fn is_supported(&self, block: BlockId, neighbour: impl Fn(Face) -> Cell) -> Option<bool> {
        let Some(support) = self.traits(block).support else {
            return Some(true);
        };
        let cell = neighbour(support.side);
        let chained = support.chains && cell == Cell::Block(block);
        if chained || support.or.is_some_and(|other| cell == Cell::Block(other)) {
            return Some(true);
        }
        let held = self.cell_holds(cell, support.side.opposite());
        if !support.walls || held == Some(true) {
            return held;
        }
        let mut walls = Some(false);
        for side in [Face::North, Face::South, Face::East, Face::West] {
            match self.cell_holds(neighbour(side), side.opposite()) {
                Some(true) => return Some(true),
                None => walls = None,
                Some(false) => {}
            }
        }
        walls.and(held)
    }

    /// The variant set when `block` is placed against the `clicked` face of a block, if it
    /// can stand there: logs lie along the face's axis; torches lean on the clicked block,
    /// or else on the first other side able to hold them. `None` when nothing holds it or a
    /// support is not loaded.
    pub fn placed_variant(
        &self,
        block: BlockId,
        laying: impl Into<Laying>,
        neighbour: impl Fn(Face) -> Cell,
    ) -> Option<BlockId> {
        let laying = laying.into();
        let clicked = laying.clicked;
        let traits = self.traits(block);
        if let Some(form) = traits.form {
            return self.laid_form(form, laying, neighbour);
        }
        if let Some(attachment) = traits.attachment {
            for (_, variant) in attachment.candidates(clicked.opposite()) {
                if self.is_supported(variant, &neighbour)? {
                    return Some(variant);
                }
            }
            return None;
        }
        let variant = traits
            .orientation
            .map_or(block, |o| o.along(clicked.axis()));
        (self.is_supported(variant, neighbour)?).then_some(variant)
    }

    pub(super) fn is_replaceable(&self, block: BlockId) -> bool {
        self.traits(block).replaceable
    }

    pub(super) fn cell_is_solid(&self, cell: Cell) -> Option<bool> {
        match cell {
            Cell::Unloaded => None,
            Cell::Wall => Some(true),
            Cell::Block(block) => Some(self.is_solid(block)),
        }
    }

    /// `cell_is_solid`, for what leans on its side `face`.
    pub(super) fn cell_holds(&self, cell: Cell, face: Face) -> Option<bool> {
        match cell {
            Cell::Block(block) => Some(self.holds(block, face)),
            _ => self.cell_is_solid(cell),
        }
    }

    pub(super) fn is_open(&self, cell: Cell) -> bool {
        matches!(cell, Cell::Block(block) if self.traits(block).open)
    }

    /// The liquid in `cell`, if it is `source`'s.
    pub(super) fn level_of(&self, cell: Cell, source: BlockId) -> Option<FluidLevel> {
        match cell {
            Cell::Block(block) => self
                .fluid_state(block)
                .filter(|state| state.source == source)
                .map(|state| state.level),
            _ => None,
        }
    }

    pub fn fire(&self, block: BlockId) -> Option<FireDef> {
        self.traits(block).fire
    }

    pub(super) fn flammability(&self, cell: Cell) -> Option<Flammability> {
        match cell {
            Cell::Block(block) => self.traits(block).flammability,
            _ => None,
        }
    }

    pub(super) fn douses(&self, cell: Cell) -> bool {
        matches!(cell, Cell::Block(block) if self.traits(block).douses)
    }

    /// What the water beside `block` sets it into.
    pub(super) fn hardened(
        &self,
        block: BlockId,
        neighbour: impl Fn(Face) -> Cell,
    ) -> Option<BlockId> {
        let into = self.traits(block).hardens?;
        let wet = Face::ALL
            .into_iter()
            .any(|side| self.douses(neighbour(side)));
        wet.then_some(into)
    }

    /// What the liquid `block` takes the place of sets it into.
    pub(super) fn set_by(&self, block: BlockId, replaced: BlockId) -> Option<BlockId> {
        let into = self.traits(block).hardens?;
        self.douses(Cell::Block(replaced)).then_some(into)
    }

    pub(super) fn has_support_rule(&self, block: BlockId) -> bool {
        self.traits(block).support.is_some()
    }
}
