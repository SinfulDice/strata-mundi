//! When each brick makes sense, and what it does.

use super::{Game, Me};
use crate::ecs::{Doing, Known, Thoughts};
use crate::loader::ColumnLoader;
use strata_core::companion::Order;
use strata_core::mind::{Brick, Mind, Who};
use strata_protocol::Posture;

impl Game {
    /// Whether a brick has something to do now. Those going on are held a little longer
    /// (`goes_on`), so that a limit is not crossed back and forth.
    pub(super) fn makes_sense(
        &self,
        me: &Me,
        mind: &Mind,
        thoughts: &Thoughts,
        (brick, goes_on): (&Brick, bool),
        loader: &ColumnLoader,
    ) -> bool {
        let nearest = |whom: &[Who]| self.nearest(me, mind, thoughts, whom);
        let swings =
            || goes_on && (thoughts.acts.as_ref()).is_some_and(|doing| doing.plan.swing.is_some());
        match brick {
            Brick::Rest { .. } | Brick::Wander { .. } => true,
            Brick::Follow {
                whom, near, far, ..
            } => {
                let limit = if goes_on { *near } else { *far };
                nearest(whom).is_some_and(|known| me.way_from(known.at) > limit)
            }
            Brick::Flee { whom, distance, .. } => {
                let alarmed = goes_on || self.is_alarmed(thoughts);
                let limit = distance * if alarmed { 1.0 } else { 0.6 };
                nearest(whom).is_some_and(|known| me.away_from(known.at) < limit)
            }
            Brick::Escape => me.peril.is_some(),
            Brick::Hunt { whom, .. } => self.quarry(me, mind, thoughts, whom).is_some(),
            Brick::KeepAway {
                whom, least, most, ..
            } => {
                let quarry = self.quarry(me, mind, thoughts, whom);
                quarry.is_some_and(|known| {
                    let away = me.away_from(known.at);
                    // Behind a window, there is nothing to wait for.
                    let faces = || away < *least || self.nothing_stops(me, known.entity, loader);
                    known.visible && away < *most && faces()
                })
            }
            Brick::Swell {
                whom,
                within,
                beyond,
            } => {
                let limit = if goes_on { *beyond } else { *within };
                self.may_swell(me.entity)
                    && (self.quarry(me, mind, thoughts, whom))
                        .is_some_and(|known| known.visible && me.away_from(known.at) <= limit)
            }
            Brick::Gather { near, far, .. } => {
                let limit = if goes_on { *near } else { *far };
                (self.middle_of_kin(thoughts)).is_some_and(|middle| {
                    me.way_from(middle) > limit && !self.is_cut_off(thoughts, middle)
                })
            }
            Brick::Spread { apart } => goes_on || self.too_close(me, thoughts, *apart).is_some(),
            Brick::Surround(hunt) => self.quarry(me, mind, thoughts, &hunt.whom).is_some(),
            Brick::Sleep(sleep) => self.may_sleep(me, mind, thoughts, sleep),
            Brick::Roost(roost) => self.may_roost(me, mind, thoughts, roost),
            Brick::Swoop(swoop) => {
                goes_on
                    || (self.quarry(me, mind, thoughts, &swoop.whom))
                        .is_some_and(|known| self.may_swoop(me, known, swoop, loader))
            }
            Brick::Shelter { .. } => {
                thoughts.exposed.is_some_and(|sky| sky.open) && thoughts.search.found.is_some()
            }
            Brick::Eat { .. } => me.body.on_ground,
            Brick::Forage { range } => self.food_for(me, *range).is_some(),
            Brick::Court => self.rearing(me.entity).is_some_and(|r| r.mate.is_some()),
            Brick::Sit => self
                .rearing(me.entity)
                .is_some_and(|r| r.order == Order::Stay),
            Brick::Bless(bless) => {
                self.may_help(me) && !self.in_need(me, mind, thoughts, bless).is_empty()
            }
            Brick::Taunt(taunt) => !self.unprovoked(me, mind, thoughts, taunt).is_empty(),
            Brick::Fetch(fetch) => self.may_fetch(me, thoughts, fetch, goes_on),
            Brick::Strike(strike) => {
                swings()
                    || (self.quarry(me, mind, thoughts, &strike.whom))
                        .is_some_and(|known| self.can_hit(me, known, strike.reach))
            }
            Brick::Pounce(pounce) => {
                let leaps = goes_on
                    && (thoughts.acts.as_ref()).is_some_and(|doing| doing.plan.until.is_some());
                let ready = me.body.on_ground && self.tick >= thoughts.next_blow;
                let waits = self.is_tame(me.entity) && self.order_of(me.entity) == Order::Stay;
                leaps
                    || !waits
                        && (swings()
                            || ready
                                && (self.quarry(me, mind, thoughts, &pounce.whom))
                                    .is_some_and(|known| self.may_pounce(me, known, pounce)))
            }
            Brick::Shoot(shot) => {
                swings()
                    || (self.quarry(me, mind, thoughts, &shot.whom)).is_some_and(|known| {
                        let away = me.away_from(known.at);
                        known.visible && (shot.range.0..=shot.range.1).contains(&away)
                    })
            }
        }
    }

    /// One thought of a behaviour; whether it is over.
    pub(super) fn perform(
        &mut self,
        me: &Me,
        mind: &Mind,
        thoughts: &mut Thoughts,
        (brick, doing): (&Brick, &mut Doing),
        loader: &ColumnLoader,
    ) -> bool {
        let plan = &mut doing.plan;
        match brick {
            Brick::Rest {
                lasts,
                watches,
                within,
                aloft,
            } => {
                if !aloft {
                    self.come_down(me, loader);
                }
                let watched = self.nearest(me, mind, thoughts, watches);
                let watched =
                    watched.filter(|known| known.visible && me.away_from(known.at) <= *within);
                self.rest(me, plan, *lasts, watched.copied())
            }
            Brick::Wander { range, home, run } => {
                let home = (thoughts.home)
                    .filter(|place| me.away_from(*place) <= home * 2.0)
                    .map_or((me.body.position, *home), |place| (place, *home));
                thoughts.home = Some(home.0);
                let hides = thoughts.exposed.is_some_and(|sky| !sky.open);
                self.wander(me, plan, (*range, home, *run), (hides, loader))
            }
            Brick::Follow {
                whom, near, run, ..
            } => {
                let known = self.nearest(me, mind, thoughts, whom).copied();
                self.follow(me, known, (*near, *run))
            }
            Brick::Flee {
                whom,
                distance,
                run,
            } => {
                let known = self.nearest(me, mind, thoughts, whom).copied();
                self.flee(me, known, (*distance, *run))
            }
            Brick::Escape => self.escape(me, plan, loader),
            Brick::Hunt {
                whom,
                near,
                run,
                search,
            } => {
                let quarry = self.quarry(me, mind, thoughts, whom).copied();
                let over = self.hunt(me, plan, quarry, (*near, *run, *search));
                self.give_up_on(thoughts, quarry.filter(|_| over));
                over
            }
            Brick::KeepAway {
                whom,
                least,
                most,
                run,
            } => {
                let quarry = self.quarry(me, mind, thoughts, whom).copied();
                self.keep_away(me, plan, quarry, (*least, *most, *run))
            }
            Brick::Swell { whom, .. } => {
                let quarry = self.quarry(me, mind, thoughts, whom).copied();
                self.swell_at(me, plan, quarry, loader)
            }
            Brick::Gather { near, run, .. } => self.gather(me, thoughts, (*near, *run)),
            Brick::Spread { apart } => self.step_aside(me, thoughts, plan, *apart),
            Brick::Surround(hunt) => {
                let quarry = self.quarry(me, mind, thoughts, &hunt.whom).copied();
                let over = self.surround(me, thoughts, (plan, quarry), hunt);
                self.give_up_on(thoughts, quarry.filter(|_| over));
                over
            }
            Brick::Sleep(sleep) => self.sleep(me, thoughts, plan, sleep, loader),
            Brick::Roost(roost) => self.roost(me, thoughts, plan, roost, loader),
            Brick::Swoop(swoop) => {
                let quarry = self.quarry(me, mind, thoughts, &swoop.whom).copied();
                self.swoop(me, plan, quarry, swoop, loader)
            }
            Brick::Shelter { run, .. } => self.take_shelter(me, thoughts, *run),
            Brick::Eat { menu, lasts, .. } => self.graze(me, plan, (menu, *lasts), loader),
            Brick::Forage { range } => self.forage(me, plan, *range),
            Brick::Court => self.go_to_mate(me),
            Brick::Sit => {
                self.come_down(me, loader);
                self.lie(me.entity, Some(Posture::Sitting));
                false
            }
            Brick::Bless(bless) => self.bless(me, mind, thoughts, bless),
            Brick::Taunt(taunt) => self.taunt(me, mind, thoughts, taunt),
            Brick::Fetch(fetch) => self.fetch(me, thoughts, plan, fetch),
            Brick::Strike(strike) => {
                let quarry = self.quarry(me, mind, thoughts, &strike.whom).copied();
                self.strike_with(me, (thoughts, plan), quarry, strike, loader);
                false
            }
            Brick::Pounce(pounce) => {
                let quarry = self.quarry(me, mind, thoughts, &pounce.whom).copied();
                self.pounce(me, (thoughts, plan), quarry, pounce, loader)
            }
            Brick::Shoot(shot) => {
                let quarry = self.quarry(me, mind, thoughts, &shot.whom).copied();
                self.shoot_with(me, (thoughts, plan), quarry, shot, loader);
                false
            }
        }
    }

    /// Given up on: forgotten until perceived again.
    fn give_up_on(&self, thoughts: &mut Thoughts, quarry: Option<Known>) {
        if let Some(quarry) = quarry {
            (thoughts.known).retain(|known| known.entity != quarry.entity);
        }
    }
}
