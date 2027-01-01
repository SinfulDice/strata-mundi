//! Whether a creature may appear somewhere, the cheap questions first.
//!
//! `Game::suits` is the one door every creature that appears goes through.

use super::{Budget, Game, LEVELS, TRIES, take};
use crate::game::terrain::WorldTerrain;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::BlockId;
use strata_core::coords::{BlockPos, WORLD_HEIGHT};
use strata_core::light::{MAX_LIGHT, glimpse};
use strata_core::mind::in_cone;
use strata_core::path::{Grid, PathBlock};
use strata_core::physics::{Aabb, Body, Terrain};
use strata_core::rng::Rng;
use strata_core::spawning::{Habitat, SpawnRule};

/// What the player may see without turning, in degrees: a wide screen, with some margin.
const VIEW: f64 = 150.0;

/// What a place is wanted for.
#[derive(Clone, Copy)]
pub(super) struct Want<'a> {
    pub rule: &'a SpawnRule,
    /// Nearest and farthest from the player.
    pub near: f64,
    pub far: f64,
    pub daylight: f32,
    /// The player must not see it appear.
    pub unseen: bool,
    /// Drawn for the group: under the share its category has at the place, it comes.
    pub luck: f32,
    /// Under a roof, or not; either if `None`.
    pub covered: Option<bool>,
    /// Between a floor and a ceiling someone built: not on a roof, nor in the grass around.
    pub in_room: bool,
    /// How many of the group may be across a roof from the player.
    pub across: u32,
    /// A right place in sight is waited for, and not another taken: the same draw must give
    /// the same herd.
    pub waits: bool,
}

/// Why a place is not right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum No {
    Never,
    /// It would be, once the player looks elsewhere or something is loaded.
    NotNow,
    /// It would, but lights and buildings keep the group away this time: this counts as the
    /// turn of the category. From a room, the land around is still tried, once, by a draw of
    /// its own; from anywhere else nothing is, for that would only move them.
    Refuge,
    /// Nobody knows: the budget ran out first.
    Spent,
}

/// What is looked at with, and how much is left of it.
pub(super) type Means<'a, 'b> = (&'a ColumnLoader, &'b mut Rng, &'b mut Budget);

impl Game {
    /// Where a group of the rule stands, the first of it going down from `cell` through
    /// `down` blocks. Too few of them, and none comes.
    pub(super) fn group_at(
        &self,
        want: &Want<'_>,
        (cell, down): (BlockPos, i32),
        room: u32,
        (loader, rng, budget): Means<'_, '_>,
    ) -> Result<Vec<DVec3>, No> {
        let def = &want.rule.def;
        let fewest = usize::from(def.group.0);
        if room < u32::from(def.group.0) {
            return Err(No::NotNow);
        }
        let first = self.spot_under(want, (cell, down), &[], (loader, budget))?;
        let mut places = vec![first];
        let mut short = false;
        // They all come on the same side of the roof.
        let covered = self.is_roofed(first, loader);
        let across = Some(covered) != self.population.roof.side();
        let room = room.min(if across { want.across } else { u32::MAX });
        let want = &Want {
            covered: want.covered.or((!want.waits).then_some(covered)),
            ..*want
        };
        let size = u32::from(rng.count(def.group)).min(room.max(1));
        let spread = f32::from(def.spread);
        'others: for _ in 1..size {
            for _ in 0..TRIES {
                let aside = DVec3::new(rng.signed().into(), 0.0, rng.signed().into());
                let near = (first + aside * f64::from(spread) * std::f64::consts::FRAC_1_SQRT_2)
                    .floor()
                    .as_ivec3();
                let from = BlockPos::new(near.x, near.y + LEVELS, near.z);
                let spot = self.spot_under(want, (from, 2 * LEVELS), &places, (loader, budget));
                match spot {
                    Ok(spot) => {
                        places.push(spot);
                        break;
                    }
                    Err(No::Never) => {}
                    Err(No::NotNow) if !want.waits => {}
                    // Elsewhere would do, but the same draw must give the same herd.
                    Err(no @ (No::NotNow | No::Refuge)) => return Err(no),
                    Err(No::Spent) => {
                        short = true;
                        break 'others;
                    }
                }
            }
        }
        match places.len() < fewest {
            true if short => Err(No::Spent),
            true => Err(No::Never),
            false => Ok(places),
        }
    }

    /// The first right place going down from `cell`, floor after floor: under the roof of a
    /// building or the ground, there may be a dark one.
    fn spot_under(
        &self,
        want: &Want<'_>,
        (cell, down): (BlockPos, i32),
        taken: &[DVec3],
        (loader, budget): (&ColumnLoader, &mut Budget),
    ) -> Result<DVec3, No> {
        if !take(&mut budget.spots) {
            return Err(No::Spent);
        }
        let (lowest, highest) = want.rule.def.heights;
        let from = cell.y.min(highest).min(WORLD_HEIGHT - 1);
        let to = (cell.y - down).max(lowest).max(1);
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let mut none = No::Never;
        for y in (to..=from).rev() {
            let at = BlockPos { y, ..cell };
            if self.holds(want.rule, at, &terrain) {
                match self.suits(want, at, taken, (loader, budget)) {
                    Err(No::Never) => {}
                    // In sight, but there may be a cave or a room below; water is all alike.
                    Err(No::NotNow) if !want.waits && want.rule.def.habitat == Habitat::Ground => {
                        none = No::NotNow;
                    }
                    other => return other,
                }
            }
        }
        Err(none)
    }

    /// Whether the ground, or the water, is of the kind it wants.
    fn holds(&self, rule: &SpawnRule, at: BlockPos, terrain: &WorldTerrain<'_>) -> bool {
        let here = terrain.block(at.x, at.y, at.z);
        if !here.shape.is_empty() || here.harm {
            return false;
        }
        match rule.def.habitat {
            Habitat::Water => here.liquid > 0,
            Habitat::Ground => {
                here.liquid == 0
                    && (terrain.block_at(BlockPos { y: at.y - 1, ..at }))
                        .is_some_and(|ground| self.bears(rule, ground))
            }
        }
    }

    fn bears(&self, rule: &SpawnRule, ground: BlockId) -> bool {
        if !self.rules.shape(ground).is_full() || self.rules.paths().get(ground).harm {
            return false;
        }
        match rule.def.on.is_empty() {
            true => self.rules.lights.opacity(ground) == MAX_LIGHT,
            false => rule.on.contains(&ground),
        }
    }

    /// The rest, once the ground is right: loaded, far enough, free, dark or lit enough, and
    /// out of sight.
    fn suits(
        &self,
        want: &Want<'_>,
        cell: BlockPos,
        taken: &[DVec3],
        (loader, budget): (&ColumnLoader, &mut Budget),
    ) -> Result<DVec3, No> {
        let at =
            DVec3::new(cell.x.into(), cell.y.into(), cell.z.into()) + DVec3::new(0.5, 0.0, 0.5);
        let species = self.rules.entity(want.rule.kind).ok_or(No::Never)?;
        let body = Body::of(species.stature().ok_or(No::Never)?, at);
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        if !self.in_world(at) || !want.rule.likes_height(cell.y) {
            return Err(No::Never);
        }
        if !terrain.loaded_around(&body.aabb()) {
            return Err(No::NotNow);
        }
        let player = self.player_body().ok_or(No::Never)?;
        let away = player.position.distance(at);
        if !(want.near..=want.far).contains(&away) || self.is_a_waking_place(at, want.near) {
            return Err(No::Never);
        }
        let space = body.aabb();
        let crowded = || {
            let other = |feet: &DVec3| Body::of(body.stature, *feet).aabb().overlaps(&space);
            let mob = |(entity, _)| {
                self.mob_box(entity)
                    .is_some_and(|other| other.overlaps(&space))
            };
            taken.iter().any(other) || self.ecs.mobs.iter().any(mob)
        };
        if !is_free(&space, want.rule.def.habitat, &terrain) || crowded() {
            return Err(No::Never);
        }
        if (want.covered).is_some_and(|wanted| self.is_roofed(at, loader) != wanted) {
            return Err(No::Never);
        }
        if want.in_room && !self.is_in_a_room(cell, loader)
            || want.rule.def.caves && !self.is_in_a_cave(cell, loader)
        {
            return Err(No::Never);
        }
        if want.rule.def.light != (0, MAX_LIGHT) {
            if !take(&mut budget.lights) {
                return Err(No::Spent);
            }
            // A cave is one by day too.
            let daylight = match want.rule.def.caves {
                true => 1.0,
                false => f64::from(want.daylight),
            };
            let light = glimpse(cell, &self.rules.lights, daylight, |pos| {
                terrain.block_at(pos)
            });
            if !want.rule.likes_light(light) {
                return Err(No::Never);
            }
        }
        // Last: only a place that would do is waited for, or refused by a home around.
        if want.unseen && self.is_watched(loader, &body) {
            return Err(No::NotNow);
        }
        if want.luck >= self.wild_share(want.rule.category, at) {
            return Err(No::Refuge);
        }
        Ok(at)
    }

    /// Too near where the player wakes in a new world, sleeps, or comes back to.
    fn is_a_waking_place(&self, at: DVec3, near: f64) -> bool {
        let here = (self.spawn_dimension.as_ref())
            .is_none_or(|dimension| self.dimension.as_ref() == Some(dimension));
        let camp = self.camp_tent_here().and(self.camp()).map(|camp| {
            let wake = camp.wake;
            DVec3::new(wake.x.into(), wake.y.into(), wake.z.into())
        });
        let bed = (self.bed()).map(|foot| DVec3::new(foot.x.into(), foot.y.into(), foot.z.into()));
        let places = here
            .then_some(self.spawn)
            .into_iter()
            .chain(camp)
            .chain(bed);
        places.into_iter().any(|wake| wake.distance(at) < near)
    }

    /// Whether the player sees a body, or could without turning their head much.
    pub(super) fn is_watched(&self, loader: &ColumnLoader, body: &Body) -> bool {
        let Some(player) = self.player_body() else {
            return false;
        };
        let eyes = player.eyes();
        let middle = body.position + DVec3::Y * (body.stature.height / 2.0);
        in_cone(middle - eyes, self.look(), VIEW) && self.shows(loader, eyes, body)
    }
}

/// Room for the whole box: no block, nothing that harms, and water or none as it lives.
pub(in crate::game) fn is_free(space: &Aabb, habitat: Habitat, terrain: &WorldTerrain<'_>) -> bool {
    if space.collides(&|x, y, z| terrain.shape(x, y, z)) {
        return false;
    }
    let (min, max) = (space.min.floor().as_ivec3(), space.max.ceil().as_ivec3());
    let right = |block: PathBlock| {
        !block.harm
            && match habitat {
                Habitat::Ground => block.liquid == 0,
                Habitat::Water => block.liquid > 0,
            }
    };
    (min.x..max.x)
        .all(|x| (min.y..max.y).all(|y| (min.z..max.z).all(|z| right(terrain.block(x, y, z)))))
}
