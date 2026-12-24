//! The movement of creatures: what they want, turned into the inputs of the player's own
//! physics (`strata_core::physics::step_with`) at the speeds of their species.

use crate::ecs::{Ecs, Mob, MoveIntent};
use crate::rules::BlockRules;
use glam::DVec2;
use std::f32::consts::{PI, TAU};
use strata_core::content::{MobDef, Movement};
use strata_core::physics::{
    Aabb, Body, Gait, MoveInput, MovementSettings, Stature, Terrain, free_body, on_climbable,
    step_with,
};
use strata_protocol::Posture;

/// Shorter wishes are standing still.
const STILL: f64 = 1e-3;
/// A floating creature keeps under water what is below this part of the height of its eyes,
/// and a little more: the push up grows with the depth, over this part of its height.
const WATERLINE: f64 = 0.8;
const BUOYANT: f64 = 0.2;
/// Slower than this towards where it goes, it is stopped.
const STOPPED: f64 = 0.1;
/// In a liquid deeper than this part of its height, it swims: well below `WATERLINE`,
/// so that floating is swimming.
const SWIMS: f64 = 0.15;
/// Off the ground for this many ticks, it no longer walks: steps and stairs do not count.
const AIRBORNE_AFTER: u8 = 3;
/// Ticks between two tries to grow.
const GROWS_EVERY: u32 = 8;
/// Standing, the body follows the head past this angle.
const NECK: f32 = 1.0;

/// Moves every creature one tick. Those `loaded` does not hold for (a column around them
/// has not arrived) wait where they are.
pub fn mob_movement(
    ecs: &mut Ecs,
    rules: &BlockRules,
    terrain: &impl Terrain,
    loaded: impl Fn(&Aabb) -> bool,
) {
    for (entity, mob) in ecs.mobs.iter_mut() {
        let (Some(def), Some(body)) = (rules.mob(mob.kind), ecs.bodies.get_mut(entity)) else {
            mob.awake = false;
            continue;
        };
        mob.awake = loaded(&body.aabb());
        if !mob.awake {
            continue;
        }
        let intent = (ecs.intents.get(entity)).map_or_else(MoveIntent::default, sound);
        free_body(body, &|x, y, z| terrain.shape(x, y, z));
        if mob.age.is_multiple_of(GROWS_EVERY) {
            let species = rules.entity(mob.kind).and_then(|species| species.stature());
            grow(mob, body, species, terrain);
        }
        turn(mob, &intent, def);
        let line = body.stature.eyes * WATERLINE;
        let line = if stopped(body, &intent) { 0.0 } else { line };
        let (input, gait) = drive(def, body, &intent, depth(body, terrain) - line);
        let settings = MovementSettings {
            can_fly: def.movement == Movement::Air,
            auto_jump: def.jump >= 1.0,
            ..MovementSettings::default()
        };
        step_with(body, &input, &settings, &gait, terrain);
        let swims = wet(body, SWIMS, terrain);
        let cushioned = swims || body.flying || wet(body, 0.0, terrain);
        mob.fallen = (ecs.healths.get_mut(entity)).map_or(0.0, |health| {
            health.follow_fall(body.position.y, body.velocity.y, body.on_ground, cushioned)
        });
        mob.off_ground = if body.on_ground {
            0
        } else {
            mob.off_ground.saturating_add(1)
        };
        mob.posture = posture(mob, body, &intent, swims, terrain);
    }
}

/// Takes the size it is to have, stepping away from the walls, once there is room.
fn grow(mob: &mut Mob, body: &mut Body, species: Option<Stature>, terrain: &impl Terrain) {
    let (Some(scale), Some(species)) = (mob.growing, species) else {
        return;
    };
    let solid = |x, y, z| terrain.shape(x, y, z);
    let mut grown = *body;
    grown.stature = species.scaled(f64::from(scale));
    if !grown.aabb().collides(&solid) || free_body(&mut grown, &solid) {
        *body = grown;
        mob.scale = scale;
        mob.growing = None;
    }
}

/// A mind gone wrong moves nothing.
fn sound(intent: &MoveIntent) -> MoveIntent {
    let look = |look: &[f32; 2]| look.iter().all(|angle| angle.is_finite());
    let sound = intent.heading.is_finite() && intent.rise.is_finite();
    if !sound || !intent.look.as_ref().is_none_or(look) {
        return MoveIntent::default();
    }
    MoveIntent {
        heading: intent.heading.clamp_length_max(1.0),
        rise: intent.rise.clamp(-1.0, 1.0),
        ..*intent
    }
}

fn yaw_of(heading: DVec2) -> f32 {
    heading.x.atan2(-heading.y) as f32
}

/// The body turns towards where it goes, or follows the head when that looks far aside.
fn turn(mob: &mut Mob, intent: &MoveIntent, def: &MobDef) {
    let aside = |to: f32| (to - mob.yaw + PI).rem_euclid(TAU) - PI;
    let wanted = if intent.heading.length() > STILL {
        aside(yaw_of(intent.heading))
    } else {
        let head = intent.look.map_or(0.0, |[yaw, _]| aside(yaw));
        head - head.clamp(-NECK, NECK)
    };
    let most = def.turn.to_radians();
    mob.yaw = (mob.yaw + wanted.clamp(-most, most)).rem_euclid(TAU);
}

/// The inputs a player would give for it, and the speeds of the species; `sunk` is how far
/// its waterline is under the surface.
fn drive(def: &MobDef, body: &Body, intent: &MoveIntent, sunk: f64) -> (MoveInput, Gait) {
    let mut gait = def.gait();
    let afloat = sunk > 0.0;
    if def.floats {
        gait.buoyancy = (sunk / (body.stature.height * BUOYANT)).clamp(0.0, 1.0);
    }
    let rise = match def.movement {
        // Out of the water at once.
        Movement::Air if afloat => 1.0,
        Movement::Land if afloat && def.floats => 1.0,
        _ => intent.rise,
    };
    let steers = match def.movement {
        Movement::Air => body.flying || rise > 0.0,
        Movement::Water => true,
        Movement::Land => afloat,
    };
    if def.movement != Movement::Land {
        gait.lift *= f64::from(rise.abs());
    }
    let length = intent.heading.length();
    let input = MoveInput {
        wish: [0.0, if length > STILL { length as f32 } else { 0.0 }],
        yaw: yaw_of(intent.heading),
        jump: intent.jump || (steers && rise > 0.0),
        sneak: steers && rise < 0.0,
        sprint: intent.run,
        toggle_flight: def.movement == Movement::Air && !body.flying && rise > 0.0,
        ..MoveInput::default()
    };
    (input, gait)
}

/// Held back by something, a bank perhaps: a swimmer rises to climb on it.
fn stopped(body: &Body, intent: &MoveIntent) -> bool {
    let velocity = DVec2::new(body.velocity.x, body.velocity.z);
    intent.heading.length() > STILL && velocity.dot(intent.heading.normalize()) < STOPPED
}

/// How far the surface of the liquid it stands in is above its feet.
fn depth(body: &Body, terrain: &impl Terrain) -> f64 {
    let feet = body.position;
    let cell = feet.floor().as_ivec3();
    let top = (feet.y + body.stature.height).floor() as i32 + 1;
    let mut surface = feet.y;
    for y in cell.y..=top {
        let Some(liquid) = terrain.liquid(cell.x, y, cell.z) else {
            break;
        };
        surface = f64::from(y) + liquid.surface;
    }
    (surface - feet.y).max(0.0)
}

/// Whether the body is in a liquid at this part of its height.
fn wet(body: &Body, part: f64, terrain: &impl Terrain) -> bool {
    let point = (body.position).with_y(body.position.y + body.stature.height * part + 0.01);
    let cell = point.floor().as_ivec3();
    (terrain.liquid(cell.x, cell.y, cell.z))
        .is_some_and(|liquid| point.y < f64::from(cell.y) + liquid.surface)
}

fn posture(
    mob: &Mob,
    body: &Body,
    intent: &MoveIntent,
    swims: bool,
    terrain: &impl Terrain,
) -> Posture {
    if body.on_ground {
        let resting = intent.heading.length() <= STILL && !swims;
        return (intent.rest.filter(|_| resting)).unwrap_or(Posture::Standing);
    }
    if body.flying {
        Posture::Airborne
    } else if swims {
        Posture::Swimming
    } else if on_climbable(body, terrain) {
        Posture::Climbing
    } else if mob.off_ground >= AIRBORNE_AFTER {
        Posture::Airborne
    } else {
        Posture::Standing
    }
}
