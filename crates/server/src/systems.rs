//! Systems: functions run once per tick over the ECS storages.

mod steed;

use crate::ecs::{Ecs, Entity, PlayerControl};
use crate::rules::BlockRules;
use glam::DVec3;
use steed::Steed;
use strata_core::physics::{BoatControls, Body, MoveInput, Terrain, step, step_boat};
use strata_core::survival::Health;
use strata_core::updates::BlockChange;

/// Inputs a client may bank to catch up after a stall (one more is earned each tick).
const MAX_INPUT_BUDGET: u8 = 3;
/// Without input for this many ticks (half a second), the body moves on its own, so a
/// silent client cannot hover.
const IDLE_TICKS: u32 = 10;
/// Boats closer than this to their last sent position and yaw are not sent again.
const MOVE_EPSILON: f64 = 1e-4;
/// An empty boat this many ticks still (one second) stops being simulated.
pub const SLEEP_TICKS: u32 = 20;

/// Applies each player's queued inputs with the shared physics, at the pace of the clock,
/// and records the last input sequence applied; a click waiting for the input just applied
/// stops the tick's inputs there. A player sitting on a chair stays there (jumping or
/// sneaking asks to get up). A riding player's inputs steer their mount instead; a new sneak
/// press asks to get off, returned for the caller to settle.
pub fn player_movement(ecs: &mut Ecs, terrain: &impl Terrain) -> Vec<Entity> {
    let mut dismounts = Vec::new();
    for (entity, control) in ecs.controls.iter_mut() {
        let mount = ecs.mounts.get(entity).copied();
        let mut steed = Steed::of(mount, &ecs.mobs, &ecs.bodies);
        let Some(body) = ecs.bodies.get_mut(entity) else {
            continue;
        };
        let mut boat = mount.and_then(|mount| ecs.boats.get_mut(mount));
        control.input_budget = (control.input_budget + 1).min(MAX_INPUT_BUDGET);
        let mut applied = false;
        while control.input_budget > 0 {
            let Some((sequence, input)) = control.pending.pop_front() else {
                break;
            };
            let input = control.movement.obeyed(&input);
            let pressed_sneak = input.sneak && !control.sneaking;
            control.sneaking = input.sneak;
            if let Some(steed) = &mut steed {
                steed.step(&mut ecs.healths, &input, terrain);
            }
            let health = ecs.healths.get_mut(entity);
            if let Some(seat) = control.seat.as_mut() {
                // The body stays where `seats_tick` puts it.
                seat.leaving |= pressed_sneak || input.jump;
            } else if let Some(boat) = boat.as_deref_mut() {
                boat.controls = steering(&input);
                hold_fall(health);
            } else if steed.is_some() {
                hold_fall(health);
            } else {
                let before = *body;
                step(body, &input, &control.movement, terrain);
                track_effort(control, health, (&before, body), &input, terrain);
            }
            control.last_sequence = sequence;
            control.look = [input.yaw, input.pitch];
            control.input_budget -= 1;
            applied = true;
            // The click sent after this input runs this tick, before the next input.
            let click_waits = control
                .actions
                .front()
                .is_some_and(|click| click.after_input == Some(sequence));
            if click_waits {
                break;
            }
            if control.seat.is_some_and(|seat| seat.leaving) {
                break;
            }
            if mount.is_some() && pressed_sneak {
                dismounts.push(entity);
                break;
            }
        }
        control.idle_ticks = if applied { 0 } else { control.idle_ticks + 1 };
        if control.idle_ticks > IDLE_TICKS && control.seat.is_none() {
            match (boat, &mut steed) {
                (Some(boat), _) => boat.controls = BoatControls::default(),
                (None, Some(steed)) => {
                    let still = MoveInput {
                        yaw: control.look[0],
                        ..MoveInput::default()
                    };
                    steed.step(&mut ecs.healths, &still, terrain);
                }
                (None, None) => {
                    let before = *body;
                    let still = MoveInput::default();
                    step(body, &still, &control.movement, terrain);
                    let health = ecs.healths.get_mut(entity);
                    track_effort(control, health, (&before, body), &still, terrain);
                }
            }
        }
        if let Some(steed) = steed {
            steed.settle(entity, &mut ecs.mobs, &mut ecs.bodies);
        }
    }
    dismounts
}

/// Riding, the mount falls, not the rider.
fn hold_fall(health: Option<&mut Health>) {
    if let Some(health) = health {
        health.fall_peak = None;
    }
}

/// Counts the effort of one move for the needs (sprint, jumps, swimming, dashes) and
/// follows the fall going on: landing adds the blocks fallen to `PlayerControl::fallen`.
fn track_effort(
    control: &mut PlayerControl,
    health: Option<&mut Health>,
    (before, after): (&Body, &Body),
    input: &MoveInput,
    terrain: &impl Terrain,
) {
    let position = after.position;
    let (x, z) = (position.x.floor() as i32, position.z.floor() as i32);
    let wet = [0.1, 0.9].iter().any(|&dy| {
        terrain
            .liquid(x, (position.y + dy).floor() as i32, z)
            .is_some()
    });
    if let Some(health) = health {
        let cushioned = wet || after.flying;
        let fallen = health.follow_fall(position.y, after.velocity.y, after.on_ground, cushioned);
        control.fallen = control.fallen.max(fallen);
    }
    if after.flying {
        return;
    }
    let shift = after.position - before.position;
    let moved = shift.x.hypot(shift.z);
    let effort = &mut control.exertion;
    let sprinting = input.sprint
        && control.movement.can_sprint
        && !input.sneak
        && input.wish != [0.0; 2]
        && moved > 0.0;
    if wet {
        effort.swum += moved as f32;
    } else if sprinting {
        effort.sprinted += moved as f32;
        effort.sprint_ticks = effort.sprint_ticks.saturating_add(1);
    }
    let jumped = before.on_ground && !after.on_ground && after.velocity.y > 0.0 && input.jump;
    let air_jumped = after.abilities.air_jumps_used > before.abilities.air_jumps_used;
    match (jumped || air_jumped, sprinting) {
        (true, true) => effort.sprint_jumps = effort.sprint_jumps.saturating_add(1),
        (true, false) => effort.jumps = effort.jumps.saturating_add(1),
        _ => {}
    }
    if after.abilities.dash_left > before.abilities.dash_left {
        effort.dashes = effort.dashes.saturating_add(1);
    }
}

/// Forward/backward paddles, left/right turns.
fn steering(input: &MoveInput) -> BoatControls {
    BoatControls {
        forward: input.wish[1],
        turn: input.wish[0],
    }
}

/// Moves every awake boat one tick, then sits the riders in them. Returns the boats that
/// moved enough to be sent again.
pub fn boat_movement(ecs: &mut Ecs, rules: &BlockRules, terrain: &impl Terrain) -> Vec<Entity> {
    let mut moved = Vec::new();
    for (entity, boat) in ecs.boats.iter_mut() {
        let Some(kind) = rules.entity(boat.kind) else {
            continue;
        };
        let Some(handling) = kind.boat else {
            continue;
        };
        if boat.pilot.is_none() && boat.still_ticks >= SLEEP_TICKS {
            continue;
        }
        let before = boat.body.position;
        step_boat(&mut boat.body, boat.controls, &handling, kind.size, terrain);
        let still = boat.body.position.distance(before) < MOVE_EPSILON
            && boat.body.velocity.length() < MOVE_EPSILON;
        boat.still_ticks = match (still, boat.pilot) {
            (true, None) => boat.still_ticks + 1,
            _ => 0,
        };
        let (position, yaw) = boat.sent;
        let turned = f64::from((boat.body.yaw - yaw).abs());
        if boat.body.position.distance(position) > MOVE_EPSILON || turned > MOVE_EPSILON {
            boat.sent = (boat.body.position, boat.body.yaw);
            moved.push(entity);
        }
        if let Some(rider) = boat.pilot.and_then(|pilot| ecs.bodies.get_mut(pilot)) {
            rider.position = boat.body.position + DVec3::Y * handling.seat;
            rider.velocity = boat.body.velocity;
            rider.on_ground = false;
            rider.flying = false;
        }
    }
    moved
}

/// Wakes the sleeping boats next to a changed block: the water may have left, or the
/// ground under them.
pub fn wake_boats(ecs: &mut Ecs, rules: &BlockRules, changed: &[BlockChange]) {
    if changed.is_empty() {
        return;
    }
    for (_, boat) in ecs.boats.iter_mut() {
        if boat.still_ticks < SLEEP_TICKS {
            continue;
        }
        let Some(kind) = rules.entity(boat.kind) else {
            continue;
        };
        let reach = boat.body.aabb(kind.size);
        let (min, max) = (reach.min - DVec3::ONE, reach.max + DVec3::ONE);
        let near = changed.iter().any(|(pos, _)| {
            let cell = DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
            (cell + DVec3::ONE).cmpge(min).all() && cell.cmple(max).all()
        });
        if near {
            boat.still_ticks = 0;
        }
    }
}
