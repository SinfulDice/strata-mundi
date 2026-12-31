//! How creatures decide (`minds/`): a species lists behaviours made of named bricks, each
//! with a weight. At every thought the weights of those that make sense then are compared,
//! and the best one goes on until another is clearly better. What a creature perceives of
//! the world is in `senses`; the server carries the behaviours out.

mod aid;
mod blow;
mod brick;
mod choice;
mod load;
mod roost;
mod senses;

pub use aid::{Bless, Fetch, Taunt};
pub use blow::{Pounce, Shot, Strike, Swoop};
pub use brick::{Behavior, Brick, Channel, Condition, Seconds, Sleep, Surround, Who};
pub use choice::{Going, choose};
pub(crate) use load::{Kinds, check_names, load_minds, load_perception, mind_of};
pub use roost::Roost;
pub use senses::{Loudness, Noise, Perception, Senses, in_cone, look_angles};

use crate::content::EntityTypeId;
use crate::id::Identifier;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Whom a mind has feelings about.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum Being {
    Player,
    Species(Identifier),
    /// Every species whose mind is of this group.
    Group(Identifier),
}

/// `minds/<name>.ron`; several species may share one.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Mind", deny_unknown_fields)]
pub struct MindDef {
    #[serde(default)]
    pub groups: Vec<Identifier>,
    #[serde(default)]
    pub senses: Senses,
    /// Attacked on sight, by the behaviours that say so.
    #[serde(default)]
    pub enemies: Vec<Being>,
    /// Hunted for food.
    #[serde(default)]
    pub prey: Vec<Being>,
    #[serde(default)]
    pub fears: Vec<Being>,
    /// Seconds it remembers who struck it.
    #[serde(default = "grudge")]
    pub grudge: f32,
    /// Those of its species or groups within this many blocks resent a blow it takes as
    /// their own; 0 for none.
    #[serde(default)]
    pub rally: f64,
    /// Resents the blows of its own kin too.
    #[serde(default)]
    pub feuds: bool,
    /// Seconds it and its pack leave their prey alone once one of them caught some.
    #[serde(default)]
    pub sated: f32,
    pub behaviors: BTreeMap<String, Behavior>,
}

fn grudge() -> f32 {
    10.0
}

/// `mind_changes/<name>.ron`: what a pack changes in the minds of others.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "MindChange", deny_unknown_fields)]
pub struct MindChange {
    pub minds: Vec<Identifier>,
    /// Behaviours added, or put in place of those of the same name.
    #[serde(default)]
    pub set: BTreeMap<String, Behavior>,
    #[serde(default)]
    pub remove: Vec<String>,
}

/// What a creature feels about someone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Bonds {
    pub enemy: bool,
    pub prey: bool,
    pub fear: bool,
    pub kin: bool,
}

impl Bonds {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    fn join(&mut self, other: Self) {
        self.enemy |= other.enemy;
        self.prey |= other.prey;
        self.fear |= other.fear;
        self.kin |= other.kin;
    }
}

/// The mind of a species, ready for use.
#[derive(Debug, Clone, PartialEq)]
pub struct Mind {
    pub senses: Senses,
    pub grudge: f32,
    pub rally: f64,
    pub feuds: bool,
    pub sated: f32,
    /// In the order of their names.
    pub behaviors: Vec<(String, Behavior)>,
    pub player: Bonds,
    /// The species it minds, its kin included.
    pub others: BTreeMap<EntityTypeId, Bonds>,
}

impl Mind {
    /// Whether some behaviour is about `who`.
    fn is_about(&self, who: Who) -> bool {
        (self.behaviors.iter()).any(|(_, behavior)| behavior.does.whom().contains(&who))
    }

    /// Whether it fights for its owner.
    pub fn fights(&self) -> bool {
        (self.behaviors.iter()).any(|(_, behavior)| {
            let blow = (behavior.does.channel() == Channel::Acts)
                && !matches!(behavior.does, Brick::Bless(_) | Brick::Taunt(_));
            blow && behavior.does.whom().contains(&Who::Foe)
        })
    }

    /// Whether it looks for the player at all.
    pub fn notices_player(&self) -> bool {
        self.is_about(Who::Player)
            || self.is_about(Who::Feeder)
            || self.is_about(Who::Stranger)
            || self.is_about_bonds(&self.player)
    }

    /// Whether it looks for a creature of species `kind`.
    pub fn notices(&self, kind: EntityTypeId) -> bool {
        (self.others.get(&kind)).is_some_and(|bonds| self.is_about_bonds(bonds))
    }

    /// Whether other creatures matter to it, those that struck it aside.
    pub fn notices_others(&self) -> bool {
        self.others.values().any(|bonds| self.is_about_bonds(bonds))
    }

    /// Whether some behaviour is among its kin.
    pub fn is_social(&self) -> bool {
        let warns = self.rally > 0.0 && self.is_about(Who::Fears);
        warns || (self.behaviors.iter()).any(|(_, behavior)| behavior.does.is_social())
    }

    fn is_about_bonds(&self, bonds: &Bonds) -> bool {
        bonds.enemy && self.is_about(Who::Enemies)
            || bonds.prey && self.is_about(Who::Prey)
            || bonds.fear && self.is_about(Who::Fears)
            || bonds.kin && self.is_about(Who::Kin)
    }
}

#[cfg(test)]
mod tests;
