//! What a creature is born with, its own and passed on: its skin among those of its
//! species (`hides`), how fast, how high, how hardy it is (`traits`).

use crate::id::Identifier;
use crate::rng::Rng;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename = "Hides", deny_unknown_fields)]
pub struct Hides {
    /// How often a young has the hide of neither parent, 0 to 1.
    #[serde(default)]
    pub odd: f32,
    /// A creature keeps the name of its own in the save.
    pub kinds: Vec<Hide>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename = "Hide", deny_unknown_fields)]
pub struct Hide {
    pub name: Identifier,
    /// Instead of that of its model.
    pub skin: Identifier,
    #[serde(default)]
    pub young_skin: Option<Identifier>,
    /// How often it is born so in the wild, over the sum of all.
    #[serde(default)]
    pub natural: u32,
}

impl Hides {
    pub fn get(&self, hide: u8) -> Option<&Hide> {
        self.kinds.get(usize::from(hide))
    }

    pub fn named(&self, name: &Identifier) -> Option<u8> {
        let index = self.kinds.iter().position(|hide| hide.name == *name)?;
        u8::try_from(index).ok()
    }

    pub fn natural(&self, rng: &mut Rng) -> u8 {
        let all: u64 = self.kinds.iter().map(|kind| u64::from(kind.natural)).sum();
        let mut left = rng.next_u64().checked_rem(all).unwrap_or(0);
        for (index, kind) in (0..).zip(&self.kinds) {
            let weight = u64::from(kind.natural);
            if left < weight {
                return index;
            }
            left -= weight;
        }
        0
    }

    pub fn inherited(&self, (a, b): (u8, u8), rng: &mut Rng) -> u8 {
        if rng.unit() < self.odd {
            return self.natural(rng);
        }
        if rng.unit() < 0.5 { a } else { b }
    }

    pub(super) fn mistake(&self) -> Option<&'static str> {
        let natural = self.kinds.iter().any(|kind| kind.natural > 0);
        let right = natural && self.kinds.len() <= 64 && (0.0..=1.0).contains(&self.odd);
        (!right).then_some("hides: some `natural` one, 64 at most, odd from 0 to 1")
    }
}

/// How much its best and its worst differ from the species: factors of its running speed,
/// of its jump and of its health.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename = "Traits", deny_unknown_fields)]
pub struct Traits {
    pub speed: (f32, f32),
    pub jump: (f32, f32),
    pub health: (f32, f32),
    /// A young differs from the mean of its parents by this share of the range at most.
    pub drift: f32,
}

/// What one has of `Traits`: from the worst (0) to the best (1) of its species. Nothing
/// goes past, however many generations are chosen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gifts {
    pub speed: f32,
    pub jump: f32,
    pub health: f32,
}

impl Traits {
    /// Most are average.
    pub fn natural(&self, rng: &mut Rng) -> Gifts {
        let mut drawn = || (rng.unit() + rng.unit() + rng.unit()) / 3.0;
        Gifts {
            speed: drawn(),
            jump: drawn(),
            health: drawn(),
        }
    }

    pub fn inherited(&self, (a, b): (Gifts, Gifts), rng: &mut Rng) -> Gifts {
        let mut mixed =
            |a: f32, b: f32| ((a + b) / 2.0 + rng.signed() * self.drift).clamp(0.0, 1.0);
        Gifts {
            speed: mixed(a.speed, b.speed),
            jump: mixed(a.jump, b.jump),
            health: mixed(a.health, b.health),
        }
    }

    pub fn speed(&self, gifts: &Gifts) -> f64 {
        between(self.speed, gifts.speed)
    }

    pub fn jump(&self, gifts: &Gifts) -> f64 {
        between(self.jump, gifts.jump)
    }

    pub fn health(&self, gifts: &Gifts) -> f64 {
        between(self.health, gifts.health)
    }

    pub(super) fn mistake(&self) -> Option<&'static str> {
        let factors = |(worst, best): (f32, f32)| 0.1 <= worst && worst <= best && best <= 4.0;
        let right = factors(self.speed)
            && factors(self.jump)
            && factors(self.health)
            && (0.0..=1.0).contains(&self.drift);
        (!right).then_some("traits: from the worst to the best, 0.1 to 4, drift from 0 to 1")
    }
}

fn between((worst, best): (f32, f32), gift: f32) -> f64 {
    f64::from(worst + (best - worst) * gift)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRAITS: Traits = Traits {
        speed: (0.7, 1.3),
        jump: (0.6, 1.4),
        health: (0.8, 1.2),
        drift: 0.15,
    };

    #[test]
    fn choosing_the_best_for_long_never_goes_past_the_best_of_the_species() {
        let mut rng = Rng::new(3);
        let mut best = TRAITS.natural(&mut rng);
        for _ in 0..200 {
            let young = TRAITS.inherited((best, best), &mut rng);
            if young.speed > best.speed {
                best = young;
            }
        }
        assert!(best.speed > 0.95 && best.speed <= 1.0);
        assert!(TRAITS.speed(&best) <= 1.3 + 1e-6);
    }

    #[test]
    fn without_a_choice_a_herd_stays_around_the_average() {
        let mut rng = Rng::new(8);
        let mut herd: Vec<Gifts> = (0..40).map(|_| TRAITS.natural(&mut rng)).collect();
        for _ in 0..100 {
            herd = (0..40)
                .map(|_| {
                    let mut one = || herd[(rng.next_u64() % 40) as usize];
                    let parents = (one(), one());
                    TRAITS.inherited(parents, &mut rng)
                })
                .collect();
        }
        let mean = herd.iter().map(|gifts| gifts.jump).sum::<f32>() / 40.0;
        assert!((0.1..0.9).contains(&mean), "{mean}");
        assert!(herd.iter().all(|gifts| (0.0..=1.0).contains(&gifts.jump)));
    }

    #[test]
    fn a_young_is_near_its_parents() {
        let mut rng = Rng::new(1);
        let parent = |speed| Gifts {
            speed,
            jump: 0.5,
            health: 0.5,
        };
        for _ in 0..200 {
            let young = TRAITS.inherited((parent(0.2), parent(0.6)), &mut rng);
            assert!((young.speed - 0.4).abs() <= 0.15 + 1e-6);
        }
    }
}
