//! What a creature sees and hears, and for how long it remembers it. The lines of sight of
//! a tick are counted: who gets none keeps what it knew, and comes first at the next.

use super::{Game, Me, ticks};
use crate::ecs::{Entity, Known, Thoughts};
use crate::game::terrain::WorldTerrain;
use crate::loader::ColumnLoader;
use glam::DVec3;
use std::collections::HashMap;
use strata_core::content::HitShape;
use strata_core::mind::{Mind, Senses, in_cone};
use strata_core::physics::Body;
use strata_core::raycast::raycast;

/// Lines of sight in a tick, all creatures together; one around which light must be looked
/// for counts for several.
const PER_TICK: u32 = 48;
const LIGHT_COSTS: u32 = 12;
/// Ticks between two looks at the same one, seen or not.
const LOOKS_EVERY: u64 = 6;
/// Those it keeps in mind, and the neighbours it considers at once.
const KNOWN: usize = 6;
const CONSIDERED: usize = 8;

/// So near, nobody goes unseen, in blocks.
const TOUCH: f64 = 1.5;

/// Side of the cells creatures are sorted in, in blocks.
const CELL: f64 = 16.0;

/// Where creatures are, by cell.
pub(in crate::game) type MobGrid = HashMap<[i32; 2], Vec<Entity>>;

fn cell_of(at: DVec3) -> [i32; 2] {
    [at.x, at.z].map(|along| (along / CELL).floor() as i32)
}

pub(in crate::game) fn by_cell(all: impl Iterator<Item = (Entity, DVec3)>) -> MobGrid {
    let mut grid = MobGrid::new();
    for (entity, at) in all {
        grid.entry(cell_of(at)).or_default().push(entity);
    }
    grid
}

/// The creatures of the cells between two corners, and maybe some a little beyond.
pub(in crate::game) fn within(
    grid: &MobGrid,
    (min, max): (DVec3, DVec3),
) -> impl Iterator<Item = Entity> + '_ {
    let ([west, north], [east, south]) = (cell_of(min), cell_of(max));
    (west..=east)
        .flat_map(move |x| (north..=south).map(move |z| [x, z]))
        .filter_map(|cell| grid.get(&cell))
        .flatten()
        .copied()
}

/// What is left to look at in this tick.
pub(super) struct Rays {
    left: u32,
    /// The first who wanted more.
    pub refused: Option<Entity>,
    /// Where creatures are, once someone minds them.
    grid: Option<MobGrid>,
}

impl Default for Rays {
    fn default() -> Self {
        Self {
            left: PER_TICK,
            refused: None,
            grid: None,
        }
    }
}

impl Rays {
    pub(super) fn grid(&mut self, game: &Game) -> &MobGrid {
        (self.grid).get_or_insert_with(|| game.creatures_by_cell())
    }

    fn take(&mut self, entity: Entity) -> bool {
        if self.left == 0 {
            self.refused.get_or_insert(entity);
            return false;
        }
        self.left = self.left.saturating_sub(1);
        true
    }

    fn spend(&mut self, count: u32) {
        self.left = self.left.saturating_sub(count);
    }
}

impl Game {
    pub(super) fn perceive(
        &mut self,
        me: &Me,
        mind: &Mind,
        thoughts: &mut Thoughts,
        (loader, rays): (&ColumnLoader, &mut Rays),
    ) {
        let now = self.tick;
        let mut known = std::mem::take(&mut thoughts.known);
        known.retain(|known| {
            let fresh = now.saturating_sub(known.perceived) <= ticks(mind.senses.memory);
            self.is_there(known.entity)
                && (fresh
                    || self.resents(mind, thoughts, known.entity)
                    || thoughts.provoker(now) == Some(known.entity))
        });
        self.listen(me, mind, thoughts, &mut known);
        for entity in self.around(me, mind, (thoughts, &known), rays) {
            let index = known.iter().position(|known| known.entity == entity);
            let before = index.and_then(|index| known.get(index)).copied();
            let due = before.is_none_or(|before| now >= before.looked + LOOKS_EVERY);
            let was_visible = before.is_some_and(|before| before.visible);
            let (visible, looked) = match before.filter(|_| !due) {
                Some(before) => (was_visible, before.looked),
                None => {
                    let look = (&me.senses, entity, was_visible);
                    // No look left: it knows no more than before.
                    let Some(visible) = self.makes_out(me, look, (loader, rays)) else {
                        continue;
                    };
                    (visible, now)
                }
            };
            let seen = self.known_now(entity).filter(|_| visible);
            match (index.and_then(|index| known.get_mut(index)), seen) {
                (Some(known), Some(seen)) => *known = Known { looked, ..seen },
                (Some(known), None) => (known.visible, known.looked) = (false, looked),
                (None, Some(seen)) => known.push(seen),
                (None, None) => {}
            }
        }
        if known.len() > KNOWN {
            let rank = |known: &Known| {
                let matters = self.importance(me, mind, thoughts, known.entity);
                (matters, std::cmp::Reverse(known.perceived))
            };
            known.sort_by(|a, b| {
                let nearer = me.away_from(a.at).total_cmp(&me.away_from(b.at));
                (rank(a).cmp(&rank(b)).then(nearer)).then(a.entity.cmp(&b.entity))
            });
            known.truncate(KNOWN);
        }
        // It knows its owner's steps anywhere.
        if let Some(owner) = (self.owner_of(me.entity)).and_then(|owner| self.known_now(owner))
            && self.is_there(owner.entity)
            && !known
                .iter()
                .any(|known| known.entity == owner.entity && known.visible)
        {
            known.retain(|known| known.entity != owner.entity);
            known.push(owner);
        }
        thoughts.known = known;
    }

    /// Who may be seen: those it knows of, the player, and the creatures that matter most
    /// to it, the nearest first.
    fn around(
        &self,
        me: &Me,
        mind: &Mind,
        (thoughts, known): (&Thoughts, &[Known]),
        rays: &mut Rays,
    ) -> Vec<Entity> {
        let mut all: Vec<Entity> = known.iter().map(|known| known.entity).collect();
        if mind.notices_player() && self.is_there(self.player) && !all.contains(&self.player) {
            all.push(self.player);
        }
        if mind.notices_others() {
            let sight = me.senses.sight;
            let grid = rays.grid(self);
            let around = (me.body.position - sight, me.body.position + sight);
            let mut others: Vec<(u8, f64, Entity)> = within(grid, around)
                .filter(|&entity| {
                    let kind = self.ecs.mobs.get(entity).map(|mob| mob.kind);
                    entity != me.entity && kind.is_some_and(|kind| mind.notices(kind))
                })
                .filter_map(|entity| {
                    let away = me.away_from(self.ecs.bodies.get(entity)?.position);
                    let near = away <= sight && !all.contains(&entity);
                    near.then(|| (self.importance(me, mind, thoughts, entity), away, entity))
                })
                .collect();
            others.sort_by(|a, b| (a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))).then(a.2.cmp(&b.2)));
            all.extend(
                others
                    .into_iter()
                    .take(CONSIDERED)
                    .map(|(_, _, entity)| entity),
            );
        }
        all
    }

    pub(in crate::game) fn creatures_by_cell(&self) -> MobGrid {
        let place = |(entity, _)| Some((entity, self.ecs.bodies.get(entity)?.position));
        by_cell(self.ecs.mobs.iter().filter_map(place))
    }

    /// What was heard since its last thought, of those it minds.
    fn listen(&self, me: &Me, mind: &Mind, thoughts: &Thoughts, known: &mut Vec<Known>) {
        for noise in self.noises.since(thoughts.last) {
            let minded = |by: Entity| {
                by != me.entity
                    && self.is_there(by)
                    && (self.resents(mind, thoughts, by)
                        || match self.ecs.mobs.get(by) {
                            Some(mob) => mind.notices(mob.kind),
                            None => mind.notices_player(),
                        })
            };
            let followed = known
                .iter()
                .any(|known| known.entity == noise.by && known.visible);
            let reach = noise.reach * self.exposure(me.entity, noise.by, followed);
            if me.away_from(noise.at) > reach * me.senses.hearing || !minded(noise.by) {
                continue;
            }
            let heard = Known {
                entity: noise.by,
                at: noise.at,
                moves: DVec3::ZERO,
                perceived: noise.tick,
                visible: false,
                by_ear: true,
                looked: 0,
            };
            match known.iter_mut().find(|known| known.entity == noise.by) {
                Some(known) if known.visible => {}
                Some(known) => {
                    *known = Known {
                        looked: known.looked,
                        ..heard
                    }
                }
                None => known.push(heard),
            }
        }
    }

    /// Whether it sees `target`; `None` when no line of sight is left in this tick. One it
    /// already sees is followed by the eyes, whatever the cone.
    fn makes_out(
        &mut self,
        me: &Me,
        (senses, target, already): (&Senses, Entity, bool),
        (loader, rays): (&ColumnLoader, &mut Rays),
    ) -> Option<bool> {
        let body = self.ecs.bodies.get(target).copied()?;
        let eyes = me.body.eyes();
        let middle = body.position + DVec3::Y * (body.stature.height / 2.0);
        let away = eyes.distance(middle);
        if away > senses.sight || !already && !in_cone(middle - eyes, me.look, senses.cone) {
            return Some(false);
        }
        if !rays.take(me.entity) {
            return None;
        }
        let (light, searched) = self.light_on(target, loader);
        if searched {
            rays.spend(LIGHT_COSTS);
        }
        let crouched = (self.ecs.controls.get(target)).is_some_and(|control| control.sneaking);
        let sight = self.rules.perception.sight(senses, light, crouched);
        let noticed = self.noticed(target) * self.exposure(me.entity, target, already);
        if away > TOUCH && away > sight * noticed {
            return Some(false);
        }
        Some(self.shows(loader, eyes, &body))
    }

    /// The share of the usual distance from which someone is seen and heard.
    pub(super) fn noticed(&self, entity: Entity) -> f64 {
        self.mob_def(entity).map_or(1.0, |def| def.noticed)
    }

    /// Whether the head or the middle of a body shows from a place.
    pub(in crate::game) fn shows(&self, loader: &ColumnLoader, from: DVec3, body: &Body) -> bool {
        let middle = body.position + DVec3::Y * (body.stature.height / 2.0);
        self.is_clear(loader, from, body.eyes()) || self.is_clear(loader, from, middle)
    }

    /// Whether nothing hides one place from another.
    fn is_clear(&self, loader: &ColumnLoader, from: DVec3, to: DVec3) -> bool {
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let line = to - from;
        raycast(from, line, line.length(), |pos| {
            let screen = (terrain.block_at(pos)).map(|block| self.rules.screen(block))?;
            (!screen.is_empty()).then_some(HitShape::Shape(screen))
        })
        .is_none()
    }
}
