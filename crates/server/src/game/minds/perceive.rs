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
use strata_core::raycast::raycast;

/// Lines of sight in a tick, all creatures together; one around which light must be looked
/// for counts for several.
const PER_TICK: u32 = 48;
const LIGHT_COSTS: u32 = 4;
/// Ticks between two looks at the same one, seen or not.
const LOOKS_EVERY: u64 = 6;
/// Those it keeps in mind, and the neighbours it considers at once.
const KNOWN: usize = 6;
const CONSIDERED: usize = 8;

/// Side of the cells creatures are sorted in, in blocks.
const CELL: f64 = 16.0;

fn cell_of(at: DVec3) -> [i32; 2] {
    [at.x, at.z].map(|along| (along / CELL).floor() as i32)
}

/// What is left to look at in this tick.
pub(super) struct Rays {
    left: u32,
    /// The first who wanted more.
    pub refused: Option<Entity>,
    /// Where creatures are, once someone minds them.
    grid: Option<HashMap<[i32; 2], Vec<Entity>>>,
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
            self.is_there(known.entity) && (fresh || self.resents(mind, thoughts, known.entity))
        });
        self.listen(me, mind, thoughts, &mut known);
        for entity in self.around(me, mind, &known, rays) {
            let index = known.iter().position(|known| known.entity == entity);
            let before = index.and_then(|index| known.get(index)).copied();
            let due = before.is_none_or(|before| now >= before.looked + LOOKS_EVERY);
            let was_visible = before.is_some_and(|before| before.visible);
            let visible = match due {
                true => {
                    let look = (&mind.senses, entity, was_visible);
                    self.makes_out(me, look, (loader, rays))
                        .unwrap_or(was_visible)
                }
                false => was_visible,
            };
            let looked = if due {
                now
            } else {
                before.map_or(now, |b| b.looked)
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
            known.sort_by_key(|known| std::cmp::Reverse(known.perceived));
            known.truncate(KNOWN);
        }
        thoughts.known = known;
    }

    /// Who may be seen: those it knows of, the player, and the nearest creatures it minds.
    fn around(&self, me: &Me, mind: &Mind, known: &[Known], rays: &mut Rays) -> Vec<Entity> {
        let mut all: Vec<Entity> = known.iter().map(|known| known.entity).collect();
        if mind.notices_player() && self.is_there(self.player) && !all.contains(&self.player) {
            all.push(self.player);
        }
        if mind.notices_others() {
            let sight = mind.senses.sight;
            let grid = rays.grid.get_or_insert_with(|| self.creatures_by_cell());
            let ([west, north], [east, south]) = (
                cell_of(me.body.position - sight),
                cell_of(me.body.position + sight),
            );
            let mut others: Vec<(f64, Entity)> = (west..=east)
                .flat_map(|x| (north..=south).map(move |z| [x, z]))
                .filter_map(|cell| grid.get(&cell))
                .flatten()
                .filter(|&&entity| {
                    let kind = self.ecs.mobs.get(entity).map(|mob| mob.kind);
                    entity != me.entity && kind.is_some_and(|kind| mind.notices(kind))
                })
                .filter_map(|&entity| {
                    let away = me.away_from(self.ecs.bodies.get(entity)?.position);
                    let near = away <= sight && !all.contains(&entity);
                    near.then_some((away, entity))
                })
                .collect();
            others.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            all.extend(
                others
                    .into_iter()
                    .take(CONSIDERED)
                    .map(|(_, entity)| entity),
            );
        }
        all
    }

    fn creatures_by_cell(&self) -> HashMap<[i32; 2], Vec<Entity>> {
        let mut grid: HashMap<_, Vec<Entity>> = HashMap::new();
        for (entity, _) in self.ecs.mobs.iter() {
            if let Some(body) = self.ecs.bodies.get(entity) {
                grid.entry(cell_of(body.position)).or_default().push(entity);
            }
        }
        grid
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
            if me.away_from(noise.at) > noise.reach * mind.senses.hearing || !minded(noise.by) {
                continue;
            }
            let heard = Known {
                entity: noise.by,
                at: noise.at,
                moves: DVec3::ZERO,
                perceived: noise.tick,
                visible: false,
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
        if away > self.rules.perception.sight(senses, light, crouched) {
            return Some(false);
        }
        let clear = |to: DVec3| self.is_clear(loader, eyes, to);
        Some(clear(body.eyes()) || clear(middle))
    }

    /// Whether nothing hides one place from another.
    pub(super) fn is_clear(&self, loader: &ColumnLoader, from: DVec3, to: DVec3) -> bool {
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let line = to - from;
        raycast(from, line, line.length(), |pos| {
            let screen = (terrain.block_at(pos)).map(|block| self.rules.screen(block))?;
            (!screen.is_empty()).then_some(HitShape::Shape(screen))
        })
        .is_none()
    }
}
