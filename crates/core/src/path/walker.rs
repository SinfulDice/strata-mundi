use crate::content::{Breathes, Climbs, MobDef, Movement, PathDef};
use crate::physics::{Stature, WATERLINE};

/// Heights in a path are in sixteenths of a block, like the shapes.
pub(super) const UNIT: i32 = 16;

/// Who looks for its way: the size and the abilities of a creature.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Walker {
    pub width: f64,
    pub height: f64,
    pub movement: Movement,
    /// Cells across: it stands in the middle of so many.
    pub(super) cells: i32,
    /// Heights it climbs without and with a jump, and falls from.
    pub(super) step: i32,
    pub(super) jump: i32,
    pub(super) fall: i32,
    /// Its feet are this far under the water when it floats.
    pub(super) waterline: i32,
    pub(super) floats: bool,
    pub(super) deep: bool,
    pub(super) costs: PathDef,
}

impl Walker {
    /// `None` for who cannot move by itself.
    pub fn new(def: &MobDef, stature: Stature) -> Option<Self> {
        let speed = match def.movement {
            Movement::Land => def.walk,
            Movement::Water => def.swim,
            Movement::Air => def.fly,
        };
        let units = |blocks: f64| (blocks * f64::from(UNIT)).floor() as i32;
        // A jump of a whole block is made by the physics; higher ones need a little room.
        let jump = match units(def.jump) {
            jump if def.jump >= 1.0 => (jump - 1).max(UNIT),
            jump => jump - 1,
        };
        let breathes = def.floats || def.breathes != Breathes::Air;
        (speed > 0.0).then_some(Self {
            width: stature.width,
            height: stature.height,
            movement: def.movement,
            cells: (stature.width.ceil() as i32).max(1),
            step: units(def.step),
            jump: jump.max(units(def.step)),
            fall: units(f64::from(def.path.fall)),
            waterline: units(stature.eyes * WATERLINE).max(1),
            floats: def.floats,
            deep: def.path.deep_water && breathes,
            costs: def.path,
        })
    }

    pub fn goes_through_doors(&self) -> bool {
        self.costs.doors.is_some()
    }

    /// For whom a shut door is a way too, at this cost.
    pub fn through_doors(mut self, cost: f32) -> Self {
        self.costs.doors = Some(cost);
        self
    }

    /// Goes up and down as it likes.
    pub fn is_free(&self) -> bool {
        self.movement != Movement::Land
    }

    pub fn is_flyer(&self) -> bool {
        self.movement == Movement::Air
    }

    pub(super) fn climbs_walls(&self) -> bool {
        self.costs.climbs == Climbs::Walls
    }

    pub(super) fn climbs_ladders(&self) -> bool {
        self.costs.climbs != Climbs::Nothing
    }
}
