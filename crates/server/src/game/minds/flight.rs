//! Running from someone, or from what burns or drowns.

use super::{Game, Me};
use crate::ecs::{Aim, Known, MoveIntent, Peril, Plan, Thoughts, Travel};
use crate::game::terrain::WorldTerrain;
use crate::loader::ColumnLoader;
use glam::{DVec2, DVec3};
use std::collections::{HashMap, VecDeque};
use strata_core::content::{Breathes, Movement};
use strata_core::coords::BlockPos;
use strata_core::mind::{Brick, Mind, Who};
use strata_core::path::Grid;

/// How far around it a safe place is looked for, in blocks, and how often, in ticks.
const AROUND: i32 = 7;
const LEVELS: i32 = 4;
const LOOKS_EVERY: u64 = 20;
/// Ticks between two looks at the way out of what burns.
const WADES_EVERY: u64 = 4;
/// So near, it goes straight to a safe place.
const BRINK: f64 = 1.5;
const SIDES: [(i32, i32, i32); 4] = [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)];
/// Without one, it runs this far from where it is.
const ANYWHERE: f64 = 8.0;

/// Kin warned run from farther away, this long, in ticks.
const ALARM: u64 = 60;

impl Game {
    /// One that begins to run from who it fears warns its kin nearby, who may not have seen
    /// anything yet.
    pub(super) fn alarm(
        &mut self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        chosen: Option<usize>,
    ) {
        let begun = chosen.and_then(|index| mind.behaviors.get(index));
        let Some(Brick::Flee { whom, .. }) = begun.map(|(_, behavior)| &behavior.does) else {
            return;
        };
        let feared = (whom.contains(&Who::Fears))
            .then(|| self.nearest(me, mind, thoughts, &[Who::Fears]))
            .flatten();
        if let Some(&feared) = feared {
            self.call_kin(me, thoughts, feared, mind.rally);
            let near = |at: DVec3| me.away_from(at) <= mind.rally;
            for &kin in &thoughts.kin {
                let warned = self.ecs.bodies.get(kin).is_some_and(|b| near(b.position));
                if let Some(theirs) = self.ecs.thoughts.get_mut(kin).filter(|_| warned) {
                    theirs.alarmed_until = self.tick + ALARM;
                    theirs.asleep = None;
                }
            }
        }
    }

    pub(super) fn is_alarmed(&self, thoughts: &Thoughts) -> bool {
        self.tick < thoughts.alarmed_until
    }

    pub(super) fn flee(
        &mut self,
        me: &Me,
        known: Option<Known>,
        (distance, run): (f64, bool),
    ) -> bool {
        let Some(known) = known else {
            return true;
        };
        let aim = Aim::Away {
            from: known.at,
            distance,
        };
        self.mob_go(me.entity, aim, run);
        false
    }

    pub(super) fn escape(&mut self, me: &Me, plan: &mut Plan, loader: &ColumnLoader) -> bool {
        let Some(peril) = me.peril else {
            return true;
        };
        // Without its turn, it goes on as it was.
        let looks = self.tick >= plan.next && self.searches.refuge(me.entity);
        if looks {
            let way = self.refuge(me, peril, loader);
            plan.place = way.last().map(middle);
            // The search of ways does not cross what burns: it wades out by itself.
            if let (Peril::Burnt, Some(at)) = (peril, plan.place) {
                plan.next = self.tick + WADES_EVERY;
                return self.wade(me, &way, at);
            }
            plan.next = self.tick + LOOKS_EVERY;
        }
        if peril == Peril::Burnt && plan.place.is_some() {
            return false;
        }
        let on_its_way = matches!(
            self.mob_travel(me.entity),
            Travel::Searching | Travel::Going
        );
        match plan.place {
            // At the brink: right in, or right out.
            Some(at) if me.away_from(at) < BRINK => return self.wade(me, &[], at),
            Some(at) => self.mob_go(me.entity, Aim::Place { at, within: 0.4 }, true),
            // From where it now is, once it has got away from where it was.
            None if !on_its_way && looks => {
                self.mob_stop(me.entity);
                let aim = Aim::Away {
                    from: me.body.position,
                    distance: ANYWHERE,
                };
                self.mob_go(me.entity, aim, true);
            }
            None => {}
        }
        false
    }

    /// Straight to the next block of its way.
    fn wade(&mut self, me: &Me, way: &[BlockPos], end: DVec3) -> bool {
        let feet = me.body.position;
        let next = (way.iter().map(middle))
            .find(|at| (*at - feet).with_y(0.0).length() > 0.5)
            .unwrap_or(end);
        let flat = DVec2::new(next.x - feet.x, next.z - feet.z);
        self.mob_stop(me.entity);
        let moves = MoveIntent {
            heading: flat.normalize_or_zero(),
            run: true,
            rise: if end.y > feet.y { 1.0 } else { 0.0 },
            ..MoveIntent::default()
        };
        self.steer(me.entity, moves);
        false
    }

    /// The blocks to the nearest place without this peril that it can get to, spreading from its feet.
    fn refuge(&self, me: &Me, peril: Peril, loader: &ColumnLoader) -> Vec<BlockPos> {
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let Some(def) = self.mob_def(me.entity) else {
            return Vec::new();
        };
        let head = me.body.stature.height.ceil() as i32 - 1;
        let block = |pos: &BlockPos, up: i32| terrain.block(pos.x, pos.y + up, pos.z);
        let wet = |pos: &BlockPos, up: i32| block(pos, up).liquid > 0;
        let stands = |pos: &BlockPos| !block(pos, -1).shape.is_empty();
        let safe = |pos: &BlockPos| {
            let harmless = (0..=head).all(|up| !block(pos, up).harm);
            let dry = stands(pos) && !block(pos, -1).harm;
            let beside = || SIDES.iter().all(|&side| !block(&moved(pos, side), 0).harm);
            harmless
                && match peril {
                    Peril::Burnt => (dry || wet(pos, 0)) && beside(),
                    Peril::OnFire => wet(pos, 0),
                    Peril::Breathless if def.breathes == Breathes::Water => wet(pos, 0),
                    Peril::Breathless => dry && !wet(pos, head),
                }
        };
        let feet = me.body.position.floor().as_ivec3();
        let start = BlockPos::new(feet.x, feet.y, feet.z);
        let near = |pos: &BlockPos| {
            (pos.x - start.x).abs().max((pos.z - start.z).abs()) <= AROUND
                && (pos.y - start.y).abs() <= LEVELS
        };
        let (mut seen, mut queue) = (HashMap::from([(start, start)]), VecDeque::from([start]));
        while let Some(pos) = queue.pop_front() {
            if pos != start && safe(&pos) {
                let mut way = vec![pos];
                while let Some(&from) = way.last().and_then(|at| seen.get(at))
                    && from != start
                {
                    way.push(from);
                }
                way.reverse();
                return way;
            }
            let swims = wet(&pos, 0) || def.movement == Movement::Air;
            let falls = !swims && !stands(&pos);
            let climbs = !falls && block(&pos, head + 1).shape.is_empty();
            let sides = SIDES.iter().filter(|_| !falls || pos == start);
            let ways = (sides.clone().copied())
                .chain([(0, -1, 0)])
                .chain((climbs && swims).then_some((0, 1, 0)))
                .chain(sides.filter(|_| climbs).map(|&(x, _, z)| (x, 1, z)));
            for way in ways {
                let next = moved(&pos, way);
                let room = near(&next) && (0..=head).all(|up| block(&next, up).shape.is_empty());
                if room && !seen.contains_key(&next) {
                    seen.insert(next, pos);
                    queue.push_back(next);
                }
            }
        }
        Vec::new()
    }
}

/// Where feet stand in a block.
fn middle(pos: &BlockPos) -> DVec3 {
    let [x, y, z] = [pos.x, pos.y, pos.z].map(f64::from);
    DVec3::new(x + 0.5, y, z + 0.5)
}

fn moved(pos: &BlockPos, (x, y, z): (i32, i32, i32)) -> BlockPos {
    BlockPos::new(pos.x + x, pos.y + y, pos.z + z)
}
