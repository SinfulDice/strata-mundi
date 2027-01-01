//! What the client knows of the creatures: those in range, and only what changes.

use super::Game;
use super::keeping::column_of;
use crate::ecs::{Entity, Mob, Shown};
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::coords::SECTION_SIZE;
use strata_core::physics::Body;
use strata_protocol::{EntityState, Looks, ServerMessage};

/// Farthest a creature is told about, in blocks (the most `creature_distance` shows).
const RANGE: f64 = 160.0;
/// It goes this much farther before it is forgotten: walking along the limit does not
/// make it come and go.
const MARGIN: f64 = 8.0;
/// Smaller moves (blocks) and turns (radians) wait to add up.
const MOVED: f64 = 1e-3;
const TURNED: f32 = 0.01;

impl Game {
    pub(super) fn report_mobs(&mut self, loader: &ColumnLoader) {
        let Some(viewer) = self.player_body().map(|body| body.position) else {
            return;
        };
        let range = RANGE.min(f64::from(self.view_distance) * f64::from(SECTION_SIZE));
        let messages = &mut self.messages;
        for (entity, mob) in self.ecs.mobs.iter_mut() {
            let Some(body) = self.ecs.bodies.get(entity) else {
                continue;
            };
            let away = (body.position - viewer).with_y(0.0).length();
            let look = (self.ecs.intents.get(entity)).and_then(|intent| intent.look);
            let look = look.filter(|look| look.iter().all(|angle| angle.is_finite()));
            match mob.shown {
                // Never before the ground it stands on.
                None if away <= range && loader.is_sent(column_of(body.position)) => {
                    mob.shown = Some(introduce(messages, entity, mob, body))
                }
                Some(_) if away > range + MARGIN => forget(messages, entity, mob),
                _ => {}
            }
            if mob.shown.is_some() {
                update(messages, entity, mob, (body, look));
            }
        }
    }

    /// Whatever takes it away, its leash and its harness are not lost.
    pub(crate) fn remove_mob(&mut self, entity: Entity) {
        self.throw_rider(entity);
        self.drop_leash(entity);
        self.drop_tack(entity);
        if let Some(mob) = self.ecs.mobs.get_mut(entity)
            && mob.shown.is_some()
        {
            forget(&mut self.messages, entity, mob);
        }
        self.ecs.despawn(entity);
    }
}

fn introduce(messages: &mut Vec<ServerMessage>, entity: Entity, mob: &Mob, body: &Body) -> Shown {
    messages.push(ServerMessage::EntitySpawned(EntityState {
        posture: mob.posture,
        scale: apparent_scale(mob),
        looks: looks_of(mob),
        ..EntityState::new(entity.net(), mob.kind, body.position.to_array(), mob.yaw)
    }));
    Shown {
        position: body.position,
        yaw: mob.yaw,
        look: None,
        posture: mob.posture,
        scale: apparent_scale(mob),
        looks: looks_of(mob),
    }
}

fn apparent_scale(mob: &Mob) -> f32 {
    mob.scale * (1.0 + mob.fuse.grown)
}

fn looks_of(mob: &Mob) -> Looks {
    Looks {
        young: mob.rearing.is_young(),
        coat: mob.rearing.coat.filter(|_| !mob.rearing.shorn),
        hungry: mob.rearing.takes_meals,
        tame: mob.rearing.tame,
        leash: mob.tether.map(|tether| tether.view()),
        hide: mob.rearing.hide,
        harness: mob.tack.looks(),
        helmet: mob.helmet,
        brighter: mob.tack.brighter,
        at_home: mob.at_home,
        effects: mob.bears,
    }
}

fn forget(messages: &mut Vec<ServerMessage>, entity: Entity, mob: &mut Mob) {
    mob.shown = None;
    messages.push(ServerMessage::EntityRemoved(entity.net()));
}

fn update(
    messages: &mut Vec<ServerMessage>,
    entity: Entity,
    mob: &mut Mob,
    (body, look): (&Body, Option<[f32; 2]>),
) {
    let (id, yaw) = (entity.net(), mob.yaw);
    let (posture, scale) = (mob.posture, apparent_scale(mob));
    let appears = looks_of(mob);
    let Some(shown) = &mut mob.shown else {
        return;
    };
    let moved = |from: DVec3| from.distance_squared(body.position) > MOVED * MOVED;
    let turned = |from: f32, to: f32| (to - from).abs() > TURNED;
    if moved(shown.position) || turned(shown.yaw, yaw) {
        (shown.position, shown.yaw) = (body.position, yaw);
        messages.push(ServerMessage::EntityMoved {
            id,
            position: body.position.to_array(),
            yaw,
        });
    }
    // Once it looked aside, looking ahead again has to be told.
    let looks = look.or(shown.look.map(|_| [yaw, 0.0]));
    if let Some([yaw, pitch]) = looks
        && (shown.look).is_none_or(|[y, p]| turned(y, yaw) || turned(p, pitch))
    {
        shown.look = Some([yaw, pitch]);
        messages.push(ServerMessage::EntityLooked { id, yaw, pitch });
    }
    if (shown.posture, shown.scale) != (posture, scale) {
        (shown.posture, shown.scale) = (posture, scale);
        messages.push(ServerMessage::EntityPosed { id, posture, scale });
    }
    if shown.looks != appears {
        shown.looks = appears;
        messages.push(ServerMessage::EntityLooks { id, looks: appears });
    }
}
