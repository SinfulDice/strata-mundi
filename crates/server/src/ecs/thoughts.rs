//! What goes on in the mind of a creature (`game/minds/`). Nothing of it is saved: back from
//! a save, it looks around anew.

use super::Entity;
use crate::game::Bite;
use glam::DVec3;
use strata_core::mind::Channel;

#[derive(Debug, Clone, Default)]
pub struct Thoughts {
    pub moves: Option<Doing>,
    pub acts: Option<Doing>,
    /// By behaviour: not again before this tick.
    pub paused: Vec<u64>,
    pub known: Vec<Known>,
    pub offence: Option<Offence>,
    /// Who drew it on themselves, and until when: it attacks nobody else.
    pub provoked: Option<(Entity, u64)>,
    /// Nobody draws it on themselves again before this tick.
    pub unmoved_until: u64,
    /// Its kin ran from someone: it runs from farther away until then.
    pub alarmed_until: u64,
    /// Where it strolls around.
    pub home: Option<DVec3>,
    /// Tick of its last thought.
    pub last: u64,
    pub next_blow: u64,
    /// Its nearest kin, and the tick they are counted again.
    pub kin: Vec<Entity>,
    pub count_next: u64,
    /// The middle of its kin when it found no way to them, and until when it lets them be.
    pub cut_off: Option<(DVec3, u64)>,
    /// The share of its senses left while it sleeps.
    pub asleep: Option<f64>,
    /// Whether it is under the open sky, while that matters to it.
    pub exposed: Option<Sky>,
    pub search: Search,
    /// Things it could not get to, and until when it lets them be.
    pub beyond: Vec<(Entity, u64)>,
    /// Who scared it out of its wits (an effect).
    pub dreads: Option<Entity>,
    /// Sent somewhere by an order: it decides nothing until let go.
    pub ordered: bool,
}

/// What is above a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sky {
    pub cell: DVec3,
    pub tick: u64,
    pub open: bool,
}

/// Looking for a place under cover, while it does something else.
#[derive(Debug, Clone, Default)]
pub struct Search {
    /// Where it began, and how many places it looked at since.
    pub from: Option<DVec3>,
    pub count: usize,
    pub found: Option<DVec3>,
    /// A place it could not get to.
    pub avoid: Option<DVec3>,
    /// Nothing around: not again before this tick.
    pub next: u64,
}

/// A behaviour going on.
#[derive(Debug, Clone, Default)]
pub struct Doing {
    pub index: usize,
    pub since: u64,
    pub plan: Plan,
}

/// What it needs to remember of what it is doing.
#[derive(Debug, Clone, Default)]
pub struct Plan {
    pub whom: Option<Entity>,
    pub until: Option<u64>,
    pub place: Option<DVec3>,
    /// When it looks for another place, or elsewhere.
    pub next: u64,
    pub look: Option<[f32; 2]>,
    /// The blow or the shot under way: when it lands, and on whom.
    pub swing: Option<(u64, Entity)>,
    /// Until when it hunts straight on, its side of the quarry being out of reach.
    pub straight_until: u64,
    pub bite: Option<Bite>,
}

/// Someone it sees, or saw or heard lately.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Known {
    pub entity: Entity,
    /// Where they were when last perceived, and how fast.
    pub at: DVec3,
    pub moves: DVec3,
    pub perceived: u64,
    pub visible: bool,
    /// Known there by a noise, and not by its eyes.
    pub by_ear: bool,
    /// Tick it last looked whether something hides them.
    pub looked: u64,
}

/// A blow taken.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Offence {
    pub by: Entity,
    pub tick: u64,
}

/// Things out of reach it remembers.
const REMEMBERED: usize = 16;

impl Thoughts {
    /// It leaves this alone until then; what it has left alone the longest is forgotten.
    pub fn let_be(&mut self, thing: Entity, now: u64, until: u64) {
        (self.beyond).retain(|&(one, until)| one != thing && now < until);
        if self.beyond.len() >= REMEMBERED {
            self.beyond.remove(0);
        }
        self.beyond.push((thing, until));
    }

    pub fn doing(&mut self, channel: Channel) -> &mut Option<Doing> {
        match channel {
            Channel::Moves => &mut self.moves,
            Channel::Acts => &mut self.acts,
        }
    }

    /// Who it is drawn to for now.
    pub fn provoker(&self, now: u64) -> Option<Entity> {
        (self.provoked).and_then(|(by, until)| (now < until).then_some(by))
    }

    pub fn of(&self, entity: Entity) -> Option<&Known> {
        self.known.iter().find(|known| known.entity == entity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ecs::Entities;

    #[test]
    fn what_it_left_alone_the_longest_is_forgotten_first() {
        let mut entities = Entities::default();
        let things: Vec<Entity> = (0..=REMEMBERED).map(|_| entities.spawn()).collect();
        let mut thoughts = Thoughts::default();
        for (now, &thing) in (0..).zip(&things) {
            thoughts.let_be(thing, now, now + 600);
        }
        let left: Vec<Entity> = thoughts.beyond.iter().map(|&(one, _)| one).collect();
        assert_eq!(left, things[1..]);
        thoughts.let_be(things[3], 610, 1210);
        assert_eq!(thoughts.beyond.len(), 7, "those of before are over");
    }
}
