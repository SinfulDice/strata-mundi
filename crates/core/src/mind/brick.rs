//! The bricks behaviours are made of. Distances in blocks, times in seconds.

use super::aid::{Bless, Fetch, Taunt};
use crate::companion::Order;
use crate::content::BlockId;
use crate::id::Identifier;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Seconds, at least and at most: drawn each time.
pub type Seconds = (f32, f32);

const MAX_DISTANCE: f64 = 64.0;
/// A shelter is looked for no farther.
pub(super) const MAX_SEARCH: f64 = 32.0;
pub(super) const MAX_SECONDS: f32 = 600.0;
const MAX_DAMAGE: f32 = 10_000.0;

/// Who a behaviour is about, among those it knows of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Who {
    Player,
    Enemies,
    Prey,
    Fears,
    /// Who struck it lately.
    Offender,
    /// Its own species and groups.
    Kin,
    /// A player with something it eats in hand.
    Feeder,
    /// A player who has nothing it eats in hand.
    Stranger,
    /// Who tamed it; it always knows where they are.
    Owner,
    /// Who fights its owner.
    Foe,
}

/// A behaviour as a mind lists it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Behavior", deny_unknown_fields)]
pub struct Behavior {
    pub does: Brick,
    /// 0 to 100: the heaviest that makes sense wins.
    pub weight: f32,
    /// All of them must hold.
    #[serde(default)]
    pub when: Vec<Condition>,
    /// Once over, not again before this long.
    #[serde(default)]
    pub pause: Seconds,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Condition {
    Day,
    Night,
    /// Share of its full health.
    HealthBelow(f32),
    HealthAbove(f32),
    /// Someone struck it, or one of its own, lately.
    Struck,
    /// Not grown up yet.
    Young,
    /// It has caught nothing for as long as its mind says (`sated`).
    Hungry,
    /// It has an owner.
    Tame,
    Wild,
    /// It has an owner who gave it this order.
    Told(Order),
}

/// A blow.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strike {
    pub whom: Vec<Who>,
    pub damage: f32,
    /// Between the two bodies.
    pub reach: f64,
    /// From a blow to the next.
    pub every: f32,
    /// From the start of the move to the blow: time to step aside.
    #[serde(default)]
    pub windup: f32,
    /// Share of the push of a player's full blow.
    #[serde(default = "one")]
    pub knockback: f32,
}

/// Going after someone among one's own, from every side.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Surround {
    pub whom: Vec<Who>,
    /// How far around them it goes to its own side, before it closes in.
    pub radius: f64,
    /// Closer, it stops.
    #[serde(default = "beside")]
    pub near: f64,
    #[serde(default = "yes")]
    pub run: bool,
    /// Seconds it looks around where it lost them.
    pub search: f32,
    /// Its kin within this many blocks are told where they are.
    #[serde(default)]
    pub call: f64,
}

/// Lying down, its senses dulled.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sleep {
    /// Those within `within` who keep it awake, or wake it once seen or heard.
    #[serde(default)]
    pub wary: Vec<Who>,
    #[serde(default = "near")]
    pub within: f64,
    /// Share of its sight and hearing left.
    #[serde(default = "dulled")]
    pub senses: f64,
    /// It does not sleep in more light than this (0 to 15).
    #[serde(default)]
    pub light: Option<f64>,
}

/// Something thrown.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    pub whom: Vec<Who>,
    /// An entity with a `projectile`.
    pub projectile: Identifier,
    pub damage: f32,
    /// Blocks per second.
    pub speed: f64,
    /// How far off it may go, in degrees.
    #[serde(default)]
    pub spread: f32,
    pub range: (f64, f64),
    pub every: f32,
    #[serde(default)]
    pub windup: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Brick {
    /// Stands and looks around, or at `watches` when they are near.
    Rest {
        lasts: Seconds,
        #[serde(default)]
        watches: Vec<Who>,
        #[serde(default = "near")]
        within: f64,
    },
    /// Goes somewhere at most `range` away, and stays around its home.
    Wander {
        range: f64,
        home: f64,
        #[serde(default)]
        run: bool,
    },
    /// Comes `near` who is farther than `far`.
    Follow {
        whom: Vec<Who>,
        near: f64,
        far: f64,
        #[serde(default)]
        run: bool,
    },
    /// Keeps `distance` away.
    Flee {
        whom: Vec<Who>,
        distance: f64,
        #[serde(default = "yes")]
        run: bool,
    },
    /// Leaves what burns or drowns it.
    Escape,
    /// Goes to who it sees or hears, then to where it last did, and looks around there for
    /// `search`.
    Hunt {
        whom: Vec<Who>,
        /// Closer, it stops.
        #[serde(default = "beside")]
        near: f64,
        #[serde(default = "yes")]
        run: bool,
        search: f32,
    },
    /// Stays between `least` and `most` away from who it sees.
    KeepAway {
        whom: Vec<Who>,
        least: f64,
        most: f64,
        #[serde(default = "yes")]
        run: bool,
    },
    /// Comes back `near` the middle of its kin once farther than `far` from it.
    Gather {
        near: f64,
        far: f64,
        #[serde(default)]
        run: bool,
    },
    /// Steps aside from one of its kin closer than `apart`.
    Spread {
        apart: f64,
    },
    Surround(Surround),
    Sleep(Sleep),
    /// Under the open sky, goes to the nearest place under a roof or a tree, at most
    /// `range` away; as long as its conditions hold, it then strolls under cover only.
    Shelter {
        range: f64,
        #[serde(default)]
        run: bool,
    },
    /// Eats one of these blocks beside it, which becomes another.
    Eat {
        blocks: BTreeMap<Identifier, Identifier>,
        /// Seconds.
        lasts: f32,
        /// `blocks`, once every block is known.
        #[serde(skip)]
        menu: BTreeMap<BlockId, BlockId>,
    },
    /// Goes to something it eats lying within `range`, if a meal is of any use to it.
    Forage {
        range: f64,
    },
    /// Fed, it goes to its mate and stays there until a young is born.
    Court,
    /// Stays seated where its owner told it to.
    Sit,
    Strike(Strike),
    Shoot(Shot),
    Bless(Bless),
    Taunt(Taunt),
    Fetch(Fetch),
}

fn one() -> f32 {
    1.0
}

fn yes() -> bool {
    true
}

fn near() -> f64 {
    6.0
}

fn dulled() -> f64 {
    0.3
}

fn beside() -> f64 {
    0.9
}

/// A creature does one thing of each at a time: it strikes while it walks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Moves,
    Acts,
}

impl Channel {
    pub const ALL: [Self; 2] = [Self::Moves, Self::Acts];
}

impl Brick {
    pub fn channel(&self) -> Channel {
        match self {
            Self::Strike(_) | Self::Shoot(_) | Self::Bless(_) | Self::Taunt(_) => Channel::Acts,
            _ => Channel::Moves,
        }
    }

    pub fn whom(&self) -> &[Who] {
        match self {
            Self::Rest { watches: whom, .. }
            | Self::Follow { whom, .. }
            | Self::Flee { whom, .. }
            | Self::Hunt { whom, .. }
            | Self::KeepAway { whom, .. }
            | Self::Surround(Surround { whom, .. })
            | Self::Sleep(Sleep { wary: whom, .. })
            | Self::Strike(Strike { whom, .. })
            | Self::Shoot(Shot { whom, .. })
            | Self::Bless(Bless { whom, .. })
            | Self::Taunt(Taunt { whom, .. }) => whom,
            _ => &[],
        }
    }

    /// Whether it needs to know where its kin are.
    pub fn is_social(&self) -> bool {
        matches!(
            self,
            Self::Gather { .. } | Self::Spread { .. } | Self::Surround(_)
        )
    }

    fn mistake(&self) -> Option<&'static str> {
        let blocks = |value: f64| (0.0..=MAX_DISTANCE).contains(&value);
        let some = |value: f64| value >= 1.0 && blocks(value);
        let lasting = |value: f32| (0.0..=MAX_SECONDS).contains(&value);
        let every = |value: f32| value >= 0.1 && lasting(value);
        let harm = |value: f32| (0.0..=MAX_DAMAGE).contains(&value);
        let nobody = match self {
            Self::Follow { whom, .. }
            | Self::Flee { whom, .. }
            | Self::Hunt { whom, .. }
            | Self::KeepAway { whom, .. }
            | Self::Surround(Surround { whom, .. })
            | Self::Strike(Strike { whom, .. })
            | Self::Shoot(Shot { whom, .. })
            | Self::Bless(Bless { whom, .. })
            | Self::Taunt(Taunt { whom, .. }) => whom.is_empty(),
            _ => false,
        };
        let right = match self {
            Self::Rest { lasts, within, .. } => is_span(lasts) && blocks(*within),
            Self::Wander { range, home, .. } => some(*range) && some(*home),
            Self::Forage { range } => some(*range) && *range <= MAX_SEARCH,
            Self::Follow { near, far, .. } => blocks(*near) && blocks(*far) && near < far,
            Self::Flee { distance, .. } => some(*distance),
            Self::Escape | Self::Court | Self::Sit => true,
            Self::Hunt { near, search, .. } => blocks(*near) && lasting(*search),
            Self::KeepAway { least, most, .. } => blocks(*least) && some(*most) && least < most,
            Self::Gather { near, far, .. } => some(*near) && blocks(*far) && near < far,
            Self::Spread { apart } => some(*apart),
            Self::Surround(hunt) => {
                some(hunt.radius) && blocks(hunt.near) && lasting(hunt.search) && blocks(hunt.call)
            }
            Self::Sleep(sleep) => {
                blocks(sleep.within)
                    && (0.0..=1.0).contains(&sleep.senses)
                    && (sleep.light).is_none_or(|light| (0.0..=15.0).contains(&light))
            }
            Self::Bless(bless) => bless.is_right(),
            Self::Taunt(taunt) => taunt.is_right(),
            Self::Fetch(fetch) => fetch.is_right(),
            Self::Shelter { range, .. } => some(*range) && *range <= MAX_SEARCH,
            Self::Eat { blocks, lasts, .. } => !blocks.is_empty() && lasting(*lasts),
            Self::Strike(strike) => {
                harm(strike.damage)
                    && blocks(strike.reach)
                    && every(strike.every)
                    && (0.0..=strike.every).contains(&strike.windup)
                    && (0.0..=10.0).contains(&strike.knockback)
            }
            Self::Shoot(shot) => {
                harm(shot.damage)
                    && (1.0..=100.0).contains(&shot.speed)
                    && (0.0..=90.0).contains(&shot.spread)
                    && blocks(shot.range.0)
                    && some(shot.range.1)
                    && shot.range.0 < shot.range.1
                    && every(shot.every)
                    && (0.0..=shot.every).contains(&shot.windup)
            }
        };
        match (nobody, right) {
            (true, _) => Some("`whom` names nobody"),
            (_, false) => Some(
                "distances from 0 to 64 blocks (the least below the most), times from 0 to \
                 600 seconds, `every` from 0.1 and no shorter than `windup`, speed from 1 to \
                 100, spread from 0 to 90 degrees, knockback from 0 to 10, damage not below 0, shelter and forage \
                 within 32 blocks, \
                 something to eat, senses from 0 to 1, light from 0 to 15, blessings, taunts \
                 and fetching within 32 blocks",
            ),
            _ => None,
        }
    }
}

fn is_span((least, most): &Seconds) -> bool {
    *least >= 0.0 && least <= most && *most <= MAX_SECONDS
}

impl Behavior {
    pub(super) fn mistake(&self) -> Option<&'static str> {
        let share = |condition: &Condition| match condition {
            Condition::HealthBelow(share) | Condition::HealthAbove(share) => {
                (0.0..=1.0).contains(share)
            }
            _ => true,
        };
        if !(self.weight > 0.0 && self.weight <= 100.0) {
            Some("weight above 0, up to 100")
        } else if !is_span(&self.pause) {
            Some("pause from the least to the most, up to 600 seconds")
        } else if matches!(self.does, Brick::Bless(_) | Brick::Taunt(_)) && self.pause.0 < 0.5 {
            Some("a blessing or a taunt has a pause, half a second at least")
        } else if !self.when.iter().all(share) {
            Some("a share of health between 0 and 1")
        } else {
            self.does.mistake()
        }
    }
}
