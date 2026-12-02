use super::attached::Attachment;
use super::fire::{FireDef, Flammability};
use super::fluid::{FluidDef, FluidState};
use super::hit_box::Support;
use super::particle::{BlockParticles, ParticleTriggersDef};
pub use super::placement::{LitDef, Placement};
use super::registry::{BlockId, TextureId};
use super::tint::BlockTint;
use super::tool::BlockTool;
use crate::id::Identifier;
use serde::Deserialize;

/// How a block is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum RenderKind {
    /// Not drawn at all (air).
    Invisible,
    /// Fully opaque cube: hides the faces of its neighbours.
    #[default]
    Opaque,
    /// Pixels are either opaque or fully transparent (leaves).
    Cutout,
    /// Blended, drawn after everything else (water, glass).
    Translucent,
    /// Two crossed diagonal planes with cutout texture, seen from both sides (plants).
    /// Hides nothing and is never hidden; its texture is the north face's.
    Cross,
}

/// Faces of a cube. North is -Z, east is +X.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Face {
    Up,
    Down,
    North,
    South,
    East,
    West,
}

impl RenderKind {
    pub fn is_visible(self) -> bool {
        self != Self::Invisible
    }
}

impl Face {
    pub const ALL: [Face; 6] = [
        Self::Up,
        Self::Down,
        Self::North,
        Self::South,
        Self::East,
        Self::West,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn opposite(self) -> Face {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::North => Self::South,
            Self::South => Self::North,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    pub const fn axis(self) -> Axis {
        match self {
            Self::Up | Self::Down => Axis::Y,
            Self::North | Self::South => Axis::Z,
            Self::East | Self::West => Axis::X,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    pub const ALL: [Axis; 3] = [Self::X, Self::Y, Self::Z];

    /// Face of the upright block that ends up on `face` once the block lies along `self`.
    pub const fn source_face(self, face: Face) -> Face {
        match (self, face) {
            (Self::X, Face::East) | (Self::Z, Face::South) => Face::Up,
            (Self::X, Face::West) | (Self::Z, Face::North) => Face::Down,
            (Self::X, Face::Up) => Face::West,
            (Self::X, Face::Down) => Face::East,
            (Self::Z, Face::Up) => Face::North,
            (Self::Z, Face::Down) => Face::South,
            _ => face,
        }
    }
}

/// Member of a family of turned blocks; `variants` are indexed by `Axis`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Orientation {
    pub axis: Axis,
    pub variants: [BlockId; 3],
}

impl Orientation {
    pub const fn along(&self, axis: Axis) -> BlockId {
        self.variants[axis as usize]
    }
}

/// Textures of each face, written in the shortest form that fits.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum BlockTextures {
    None,
    All(Identifier),
    /// Logs, cactus: `end` on top and bottom, `side` around.
    Column {
        end: Identifier,
        side: Identifier,
    },
    TopBottomSides {
        top: Identifier,
        bottom: Identifier,
        sides: Identifier,
    },
    Faces {
        up: Identifier,
        down: Identifier,
        north: Identifier,
        south: Identifier,
        east: Identifier,
        west: Identifier,
    },
}

impl BlockTextures {
    pub fn face(&self, face: Face) -> Option<&Identifier> {
        match self {
            Self::None => None,
            Self::All(id) => Some(id),
            Self::Column { end, side } => Some(match face {
                Face::Up | Face::Down => end,
                _ => side,
            }),
            Self::TopBottomSides { top, bottom, sides } => Some(match face {
                Face::Up => top,
                Face::Down => bottom,
                _ => sides,
            }),
            Self::Faces {
                up,
                down,
                north,
                south,
                east,
                west,
            } => Some(match face {
                Face::Up => up,
                Face::Down => down,
                Face::North => north,
                Face::South => south,
                Face::East => east,
                Face::West => west,
            }),
        }
    }
}

/// Longest overhang a pack may give: bounds the structural integrity search.
pub const MAX_OVERHANG: u8 = 16;

/// A block as written in `blocks/<name>.ron`. Every field but `textures` has a default.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Block", deny_unknown_fields)]
pub struct BlockDef {
    #[serde(default = "yes")]
    pub solid: bool,
    #[serde(default)]
    pub render: RenderKind,
    /// How much light the block stops, 0 (none) to 15 (all).
    #[serde(default = "full_opacity")]
    pub light_opacity: u8,
    /// Light the block gives off, 0 (none) to 15 (lava, glowstone).
    #[serde(default)]
    pub light_emission: u8,
    /// Time to mine, like Minecraft (seconds × 1.5 by hand); negative = unbreakable.
    #[serde(default = "one")]
    pub hardness: f32,
    /// The kind of tool that breaks it best, and whether it needs one to drop anything.
    #[serde(default)]
    pub tool: Option<BlockTool>,
    /// Loot table given when broken (`loot_tables/`); absent, the block's own item.
    #[serde(default)]
    pub loot: Option<Identifier>,
    pub textures: BlockTextures,
    /// Sound set (v0.2), e.g. `strata:stone`.
    #[serde(default)]
    pub sound: Option<Identifier>,
    /// Tab of the creative inventory.
    #[serde(default)]
    pub category: Option<Identifier>,
    /// Whether an item is created for this block.
    #[serde(default = "yes")]
    pub has_item: bool,
    /// Stack size of the block's item.
    #[serde(default = "default_stack")]
    pub max_stack: u16,
    /// Hide the face between two identical non-opaque blocks (water, glass); leaves keep it.
    #[serde(default = "yes")]
    pub cull_same: bool,
    #[serde(default)]
    pub placement: Placement,
    /// Placing a block while aiming at this one puts the new block in its place (plants).
    #[serde(default)]
    pub replaceable: bool,
    /// Needs a solid block beneath: pops off when it loses it (ground plants).
    #[serde(default)]
    pub rooted: bool,
    /// Needs a solid block or the same block above: drops when it loses it (vines).
    #[serde(default)]
    pub hanging: bool,
    /// Makes the block the source of a flowing liquid.
    #[serde(default)]
    pub fluid: Option<FluidDef>,
    /// Fraction of a sliding speed kept per tick on top of it (boats): 0.6 by default,
    /// ice 0.98.
    #[serde(default = "default_slipperiness")]
    pub slipperiness: f32,
    /// How fire next to it catches and burns it; not flammable when absent.
    #[serde(default)]
    pub flammability: Option<Flammability>,
    /// Makes the block a fire.
    #[serde(default)]
    pub fire: Option<FireDef>,
    /// Takes the colour of the biome (grass, leaves, water).
    #[serde(default)]
    pub tint: Option<BlockTint>,
    /// Particles it gives off (breaking, drips, bubbles).
    #[serde(default)]
    pub particles: ParticleTriggersDef,
    /// Makes it a container (chest, barrel), opened with a right click.
    #[serde(default)]
    pub container: Option<super::ContainerDef>,
    /// Makes it a work station (crafting table), opened with a right click.
    #[serde(default)]
    pub station: Option<super::StationDef>,
    /// Makes it a furnace: cooks with fuel, by recipes of the `cooking/` folder.
    #[serde(default)]
    pub furnace: Option<super::FurnaceDef>,
    /// What a tool kind used on it (right click) turns it into: a hoe tills dirt, a
    /// chisel carves stone bricks.
    #[serde(default)]
    pub worked: std::collections::BTreeMap<Identifier, super::WorkedDef>,
    /// Structural integrity: how many blocks it may reach out from a support (0: needs
    /// one right beneath, like sand). Absent, it never falls, and holds what leans on it
    /// only while it is held itself.
    #[serde(default)]
    pub overhang: Option<u8>,
    /// Structural integrity: holds anything at any distance and never moves (bedrock);
    /// a falling block stops above it.
    #[serde(default)]
    pub anchor: bool,
    /// Bodies inside it climb (up while moving or jumping, held while sneaking, sliding
    /// down slowly otherwise): ropes, ladders.
    #[serde(default)]
    pub climbable: bool,
    /// A rope or a folding ladder: placed, it unrolls down (or unfolds up); see `Unroll`.
    #[serde(default)]
    pub unrolls: Option<Unroll>,
    /// Slept in like a bed (at night, no danger near) without setting the respawn point:
    /// tents, sleeping bags.
    #[serde(default)]
    pub sleeping_spot: Option<SleepingSpot>,
    /// Its item lights around the player holding it (hand or off hand), 1 to 15: a
    /// lantern, a torch.
    #[serde(default)]
    pub held_light: Option<u8>,
}

/// A tent or a sleeping bag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SleepingSpot {
    /// Rolled up into the sleeper's inventory when the morning comes (a sleeping bag).
    #[serde(default)]
    pub pack_up: bool,
}

/// How a rope or a folding ladder lays itself out. Each length is held by the solid
/// block or the length it hangs from (or stands on), or by a solid wall beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unroll {
    /// Unfolds upward from where it is put (a ladder), instead of hanging down (a rope).
    #[serde(default)]
    pub upward: bool,
    /// `None`: one item per length, as far as the held stack goes, and breaking a length
    /// takes back the ones beyond it (a rope). `Some(n)`: one item unfolds up to `n`
    /// lengths, and breaking any of them folds the whole thing back into one item.
    #[serde(default)]
    pub length: Option<u16>,
}

impl Unroll {
    /// The side it grows toward.
    pub const fn toward(self) -> Face {
        if self.upward { Face::Up } else { Face::Down }
    }
}

fn default_slipperiness() -> f32 {
    crate::physics::DEFAULT_SLIPPERINESS as f32
}

fn default_stack() -> u16 {
    64
}

fn yes() -> bool {
    true
}

fn full_opacity() -> u8 {
    15
}

fn one() -> f32 {
    1.0
}

/// A loaded block, ready for meshing and simulation.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub solid: bool,
    pub render: RenderKind,
    pub light_opacity: u8,
    pub light_emission: u8,
    pub hardness: f32,
    pub tool: Option<BlockTool>,
    pub loot: Option<Identifier>,
    /// Texture layer of each face, indexed by `Face::index`.
    pub faces: [TextureId; 6],
    pub sound: Option<Identifier>,
    pub category: Option<Identifier>,
    pub has_item: bool,
    pub max_stack: u16,
    pub cull_same: bool,
    pub orientation: Option<Orientation>,
    pub attachment: Option<Attachment>,
    pub replaceable: bool,
    pub rooted: bool,
    pub hanging: bool,
    pub fluid: Option<FluidState>,
    pub slipperiness: f32,
    pub flammability: Option<Flammability>,
    pub fire: Option<FireDef>,
    pub tint: Option<BlockTint>,
    pub particles: BlockParticles,
    pub container: Option<super::ContainerDef>,
    pub station: Option<super::StationDef>,
    pub facing: Option<super::Facing>,
    pub furnace: Option<super::FurnaceDef>,
    /// By tool kind (see `worked_by`).
    pub worked: Vec<(Identifier, super::Worked)>,
    pub overhang: Option<u8>,
    pub anchor: bool,
    pub climbable: bool,
    pub unrolls: Option<Unroll>,
    pub sleeping_spot: Option<SleepingSpot>,
    pub held_light: Option<u8>,
}

impl Block {
    pub fn air() -> Self {
        Self {
            solid: false,
            render: RenderKind::Invisible,
            light_opacity: 0,
            light_emission: 0,
            hardness: 0.0,
            tool: None,
            loot: None,
            faces: [TextureId::MISSING; 6],
            sound: None,
            category: None,
            has_item: false,
            max_stack: 64,
            cull_same: true,
            orientation: None,
            attachment: None,
            replaceable: false,
            rooted: false,
            hanging: false,
            fluid: None,
            slipperiness: default_slipperiness(),
            flammability: None,
            fire: None,
            tint: None,
            particles: BlockParticles::default(),
            container: None,
            station: None,
            facing: None,
            furnace: None,
            worked: Vec::new(),
            overhang: None,
            anchor: false,
            climbable: false,
            unrolls: None,
            sleeping_spot: None,
            held_light: None,
        }
    }

    /// The block standing for its whole family (item, name): the upright variant, the
    /// floor one of a torch, or the source of a liquid.
    pub fn family(&self, id: BlockId) -> BlockId {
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
            return Some(Support::new(unroll.toward().opposite(), true).or_walls());
        }
        match (self.attachment, self.rooted, self.hanging) {
            (Some(a), _, _) => Some(Support::new(a.support, false)),
            (None, true, _) => Some(Support::new(Face::Down, false)),
            (None, false, true) => Some(Support::new(Face::Up, true)),
            (None, false, false) => None,
        }
    }

    pub fn texture(&self, face: Face) -> TextureId {
        self.faces[face.index()]
    }

    /// Neighbours of an opaque block do not need their shared face drawn.
    pub fn is_opaque(&self) -> bool {
        self.render == RenderKind::Opaque
    }
}
