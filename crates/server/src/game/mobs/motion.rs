//! The movement of creatures: what they want, turned into the inputs of the player's own
//! physics (`strata_core::physics::step_with`) at the speeds of their species.

use super::Detail;
use super::cling::{WALL_SPEED, cling};
use crate::ecs::{Ecs, Mob, MoveIntent};
use crate::rules::BlockRules;
use glam::DVec2;
use std::f32::consts::{PI, TAU};
use strata_core::companion_gear::CreatureStat;
use strata_core::content::{Climbs, MobDef, Movement};
use strata_core::physics::{
    Aabb, BUOYANT, Body, Gait, Mobility, MoveInput, MovementSettings, Stature, Terrain, WATERLINE,
    depth, free_body, held_back, is_under, jump_speed, on_climbable, step_with,
};
use strata_protocol::Posture;

/// Shorter wishes are standing still.
const STILL: f64 = 1e-3;
/// Squared change of place or speed under which nothing moves it any more.
const STEADY: f64 = 1e-12;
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
/// has not arrived) wait where they are; those at rest cost nothing until something moves
/// them, or until a block changes around them (`stirred`).
pub fn mob_movement(
    ecs: &mut Ecs,
    rules: &BlockRules,
    terrain: &impl Terrain,
    (loaded, stirred): (impl Fn(&Aabb) -> bool, impl Fn(&Aabb) -> bool),
) {
    for (entity, mob) in ecs.mobs.iter_mut() {
        let (Some(def), Some(body)) = (rules.mob(mob.kind), ecs.bodies.get_mut(entity)) else {
            mob.awake = false;
            continue;
        };
        mob.dormant &= mob.rest == Some((body.position, body.velocity));
        mob.awake = mob.dormant && mob.awake || loaded(&body.aabb());
        if !mob.awake {
            continue;
        }
        if mob.rider.is_some() {
            carry(mob, body, terrain);
            continue;
        }
        let intent = (ecs.intents.get(entity)).filter(|_| mob.detail != Detail::Asleep);
        let intent = intent.map_or_else(MoveIntent::default, sound);
        mob.dormant &= is_idle(&intent) && mob.growing.is_none() && !stirred(&body.aabb());
        if mob.dormant {
            doze(mob, body, &intent, def);
            continue;
        }
        mob.harmless = false;
        let before = (body.position, body.velocity);
        free_body(body, &|x, y, z| terrain.shape(x, y, z));
        if mob.age.is_multiple_of(GROWS_EVERY) {
            let species = rules.entity(mob.kind).and_then(|species| species.stature());
            grow(mob, body, species, terrain);
        }
        // On a wall, it faces the wall.
        if mob.posture != Posture::Climbing || !climbs_walls(def) {
            turn(mob, &intent, def);
        }
        let line = body.stature.eyes * WATERLINE;
        let line = if held_back(body.velocity, intent.heading) {
            0.0
        } else {
            line
        };
        let (input, gait) = drive(def, body, &intent, depth(body, terrain) - line);
        let pace = (ecs.effects.get(entity)).map_or(1.0, |e| e.speed(&rules.survival.effects));
        let gait = gait.faster((mob.tack.bonus.on(CreatureStat::Speed, 1.0) * pace).into());
        let settings = MovementSettings {
            can_fly: def.movement == Movement::Air,
            auto_jump: def.jump >= 1.0,
            mobility: Mobility {
                climb: (climbs_walls(def) && intent.jump).then_some(WALL_SPEED),
                ..Mobility::default()
            },
            ..MovementSettings::default()
        };
        step_with(body, &input, &settings, &gait, terrain);
        if let Some(most) = def.glides.filter(|_| !body.on_ground) {
            body.velocity.y = body.velocity.y.max(-most);
        }
        let swims = wet(body, SWIMS, terrain);
        let wall = match climbs_walls(def) && !swims {
            true => cling(body, &intent, def, terrain),
            false => None,
        };
        let cushioned = wall.is_some() || swims || body.flying || wet(body, 0.0, terrain);
        mob.fallen = (ecs.healths.get_mut(entity)).map_or(0.0, |health| {
            health.follow_fall(body.position.y, body.velocity.y, body.on_ground, cushioned)
        });
        mob.off_ground = if body.on_ground {
            0
        } else {
            mob.off_ground.saturating_add(1)
        };
        mob.posture = posture(mob, body, &intent, swims, terrain);
        if let Some(wall) = wall {
            mob.posture = Posture::Climbing;
            face(mob, yaw_of(wall), def);
        }
        let steady = body.position.distance_squared(before.0) < STEADY
            && body.velocity.distance_squared(before.1) < STEADY;
        mob.dormant = steady && !mob.is_shaken() && is_idle(&intent);
        mob.rest = mob.dormant.then_some((body.position, body.velocity));
    }
}

/// Ridden, it has already moved (`systems`).
fn carry(mob: &mut Mob, body: &Body, terrain: &impl Terrain) {
    (mob.dormant, mob.harmless, mob.rest) = (false, false, None);
    mob.off_ground = match body.on_ground {
        true => 0,
        false => mob.off_ground.saturating_add(1),
    };
    let swims = wet(body, SWIMS, terrain);
    mob.posture = posture(mob, body, &MoveIntent::default(), swims, terrain);
}

/// At rest: only its head and the way it sits may change.
fn doze(mob: &mut Mob, body: &Body, intent: &MoveIntent, def: &MobDef) {
    turn(mob, intent, def);
    if intent.rest == Some(Posture::Hanging) && body.flying {
        mob.posture = Posture::Hanging;
    } else if body.on_ground && mob.posture != Posture::Swimming {
        mob.posture = intent.rest.unwrap_or(Posture::Standing);
    }
}

fn is_idle(intent: &MoveIntent) -> bool {
    intent.heading.length() <= STILL && intent.rise == 0.0 && !intent.jump
}

impl Mob {
    /// What happened to it this tick is still to be counted.
    fn is_shaken(&self) -> bool {
        self.fallen > 0.0 || self.growing.is_some()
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

fn climbs_walls(def: &MobDef) -> bool {
    def.path.climbs == Climbs::Walls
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

fn face(mob: &mut Mob, yaw: f32, def: &MobDef) {
    let most = def.turn.to_radians();
    let aside = (yaw - mob.yaw + PI).rem_euclid(TAU) - PI;
    mob.yaw = (mob.yaw + aside.clamp(-most, most)).rem_euclid(TAU);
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
    if def.movement == Movement::Air && intent.run {
        gait.lift = gait.fly_fast;
    }
    if def.movement != Movement::Land {
        gait.lift *= f64::from(rise.abs());
    }
    let length = intent.heading.length();
    // Before a step, it takes its real jump.
    let hops = (def.hops)
        .filter(|_| length > STILL && !afloat && !held_back(body.velocity, intent.heading));
    if let Some(height) = hops.filter(|_| !intent.jump) {
        gait.jump = jump_speed(height, gait.gravity);
    }
    let input = MoveInput {
        wish: [0.0, if length > STILL { length as f32 } else { 0.0 }],
        yaw: yaw_of(intent.heading),
        jump: intent.jump || hops.is_some() || (steers && rise > 0.0),
        sneak: steers && rise < 0.0,
        sprint: intent.run,
        toggle_flight: def.movement == Movement::Air && !body.flying && rise > 0.0,
        ..MoveInput::default()
    };
    (input, gait)
}

/// Whether the body is in a liquid at this part of its height.
fn wet(body: &Body, part: f64, terrain: &impl Terrain) -> bool {
    let point = (body.position).with_y(body.position.y + body.stature.height * part + 0.01);
    is_under(point, terrain)
}

fn posture(
    mob: &Mob,
    body: &Body,
    intent: &MoveIntent,
    swims: bool,
    terrain: &impl Terrain,
) -> Posture {
    if body.flying && intent.rest == Some(Posture::Hanging) && is_idle(intent) {
        return Posture::Hanging;
    }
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
