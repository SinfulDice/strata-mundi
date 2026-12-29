//! Bodies that overlap push each other gently aside. The cost is bounded: they are sorted
//! along x, and each one looks at a limited number of neighbours.

use super::Game;
use crate::ecs::Entity;
use glam::DVec2;
use strata_core::physics::Aabb;

/// Neighbours along x a body is compared to, and how many of them push it.
const SCANNED: usize = 48;
const PUSHED_BY: u8 = 8;
/// Speed given per block of overlap, and at most, in blocks per second.
const PUSH: f64 = 4.0;
const STRONGEST: f64 = 1.0;
/// Share taken by the player and their mount: the client foresees their moves, not these.
const FORESEEN: f64 = 0.5;

/// A body in the crowd.
struct Member {
    entity: Entity,
    space: Aabb,
    /// Share of the pushes it takes.
    yields: f64,
    push: DVec2,
    contacts: u8,
}

impl Game {
    pub(in crate::game) fn part_crowds(&mut self) {
        let mut crowd: Vec<Member> = (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.awake)
            .filter_map(|(entity, mob)| {
                let resistance = self.rules.mob(mob.kind)?.knockback_resistance;
                let yields = 1.0 - resistance;
                let ridden = mob.rider.is_some();
                self.member(entity, if ridden { yields.min(FORESEEN) } else { yields })
            })
            .collect();
        if crowd.is_empty() {
            return;
        }
        crowd.extend(self.pushable_player());
        crowd.sort_by(|a, b| {
            let order = a.space.min.x.total_cmp(&b.space.min.x);
            order.then_with(|| a.entity.cmp(&b.entity))
        });
        for index in 0..crowd.len() {
            push_apart(&mut crowd, index);
        }
        for member in crowd.iter().filter(|member| member.contacts > 0) {
            // A whole herd moves the player, or their mount, no more than one creature.
            let mount = self.ecs.mounts.get(self.player);
            let foreseen = member.entity == self.player || mount == Some(&member.entity);
            let push = match foreseen {
                true => member.push.clamp_length_max(STRONGEST),
                false => member.push,
            };
            if let Some(body) = self.ecs.bodies.get_mut(member.entity) {
                body.velocity.x += push.x * member.yields;
                body.velocity.z += push.y * member.yields;
            }
        }
    }

    fn member(&self, entity: Entity, yields: f64) -> Option<Member> {
        Some(Member {
            entity,
            space: self.ecs.bodies.get(entity)?.aabb(),
            yields,
            push: DVec2::ZERO,
            contacts: 0,
        })
    }

    /// The player on their feet: neither flying, sitting, riding, in bed nor dead.
    fn pushable_player(&self) -> Option<Member> {
        let control = self.ecs.controls.get(self.player)?;
        let standing = self.player_alive()
            && control.sleeping.is_none()
            && control.seat.is_none()
            && !self.is_riding()
            && self.player_body().is_some_and(|body| !body.flying);
        standing
            .then(|| self.member(self.player, FORESEEN))
            .flatten()
    }
}

fn push_apart(crowd: &mut [Member], index: usize) {
    let (before, after) = crowd.split_at_mut(index + 1);
    let Some(one) = before.last_mut() else {
        return;
    };
    for other in after.iter_mut().take(SCANNED) {
        if other.space.min.x >= one.space.max.x || one.contacts >= PUSHED_BY {
            break;
        }
        if other.contacts >= PUSHED_BY || !one.space.overlaps(&other.space) {
            continue;
        }
        let push = push_between(one, other);
        one.push -= push;
        other.push += push;
        one.contacts += 1;
        other.contacts += 1;
    }
}

/// What moves `other` away from `one`.
fn push_between(one: &Member, other: &Member) -> DVec2 {
    let flat = |aabb: &Aabb| (aabb.min + aabb.max) / 2.0;
    let (from, to) = (flat(&one.space), flat(&other.space));
    let apart = DVec2::new(to.x - from.x, to.z - from.z);
    // One in the other: each pair has its own way out.
    let angle = (one.entity.index() * 7 + other.entity.index()) as f64;
    let way = (apart.try_normalize()).unwrap_or(DVec2::new(angle.cos(), angle.sin()));
    let depth = |axis: usize| {
        one.space.max[axis].min(other.space.max[axis])
            - one.space.min[axis].max(other.space.min[axis])
    };
    way * (depth(0).min(depth(2)) * PUSH).min(STRONGEST)
}
