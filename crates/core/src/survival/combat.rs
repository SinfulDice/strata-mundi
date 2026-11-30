//! Hitting, as in Minecraft 1.9: each weapon has a recharge time (from its attack speed);
//! a blow before it is full deals less, a full one while falling is a critical hit; the
//! target is pushed away. The numbers are in `survival.ron` (`combat`).

use glam::DVec3;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CombatRules {
    /// A bare hand (or an item that is no weapon): damage and blows per second.
    pub fist_damage: f32,
    pub fist_speed: f32,
    /// Share of the damage dealt by a blow without any charge (Minecraft: 0.2).
    pub min_share: f32,
    /// A blow charged at least this much while falling is critical, multiplied by
    /// `critical`.
    pub critical_charge: f32,
    pub critical: f32,
    /// Distance from the eyes to the target's box, in blocks.
    pub reach: f64,
    /// Horizontal and upward push of a full blow, in blocks per tick.
    pub knockback: f64,
    pub knockback_up: f64,
    /// Stamina and exhaustion (hunger) each blow costs.
    pub stamina: f32,
    pub exhaustion: f32,
    /// Uses a blow takes from a weapon, and from another worn tool (a pickaxe).
    pub weapon_wear: u16,
    pub tool_wear: u16,
}

impl Default for CombatRules {
    fn default() -> Self {
        Self {
            fist_damage: 1.0,
            fist_speed: 4.0,
            min_share: 0.2,
            critical_charge: 0.9,
            critical: 1.5,
            reach: 3.5,
            knockback: 0.4,
            knockback_up: 0.2,
            stamina: 8.0,
            exhaustion: 0.1,
            weapon_wear: 1,
            tool_wear: 2,
        }
    }
}

/// How charged a blow is, 0 to 1, `ticks` after the last one with a weapon of
/// `attack_speed` blows per second.
pub fn charge(ticks: u64, attack_speed: f32) -> f32 {
    let full = 20.0 / attack_speed.max(0.1);
    (ticks as f32 / full).clamp(0.0, 1.0)
}

/// The damage of a blow of `damage` at `charge`, critical or not.
pub fn blow_damage(damage: f32, charge: f32, critical: bool, rules: &CombatRules) -> f32 {
    let charge = charge.clamp(0.0, 1.0);
    let share = rules.min_share + (1.0 - rules.min_share) * charge * charge;
    let critical = if critical { rules.critical } else { 1.0 };
    (damage * share * critical).max(0.0)
}

/// Whether a blow is critical: charged enough, the attacker falling (not on the ground,
/// not flying, not swimming).
pub fn is_critical(charge: f32, falling: bool, rules: &CombatRules) -> bool {
    falling && charge >= rules.critical_charge
}

/// The push given to a target at `to` by a blow from `from`, at `charge`, lessened by the
/// target's resistance (0 to 1).
pub fn knockback(
    from: DVec3,
    to: DVec3,
    charge: f32,
    resistance: f64,
    rules: &CombatRules,
) -> DVec3 {
    let away = (to - from).with_y(0.0).try_normalize().unwrap_or(DVec3::X);
    let strength = f64::from(charge.clamp(0.0, 1.0)) * (1.0 - resistance.clamp(0.0, 1.0));
    (away * rules.knockback + DVec3::Y * rules.knockback_up) * strength
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blow_charges_with_the_attack_speed() {
        assert_eq!(charge(0, 1.6), 0.0);
        assert!((charge(6, 1.6) - 0.48).abs() < 1e-6);
        assert_eq!(charge(13, 1.6), 1.0);
        assert_eq!(charge(5, 4.0), 1.0);
    }

    #[test]
    fn damage_grows_with_the_square_of_the_charge_and_criticals_multiply() {
        let rules = CombatRules::default();
        assert!((blow_damage(10.0, 0.0, false, &rules) - 2.0).abs() < 1e-6);
        assert!((blow_damage(10.0, 0.5, false, &rules) - 4.0).abs() < 1e-6);
        assert!((blow_damage(10.0, 1.0, false, &rules) - 10.0).abs() < 1e-6);
        assert!((blow_damage(10.0, 1.0, true, &rules) - 15.0).abs() < 1e-6);
        assert!(is_critical(0.95, true, &rules));
        assert!(!is_critical(0.5, true, &rules));
        assert!(!is_critical(1.0, false, &rules));
    }

    #[test]
    fn knockback_pushes_away_and_up_lessened_by_resistance() {
        let rules = CombatRules::default();
        let push = knockback(DVec3::ZERO, DVec3::new(2.0, 5.0, 0.0), 1.0, 0.0, &rules);
        assert!((push - DVec3::new(0.4, 0.2, 0.0)).length() < 1e-9);
        let half = knockback(DVec3::ZERO, DVec3::new(0.0, 0.0, -3.0), 1.0, 0.5, &rules);
        assert!((half - DVec3::new(0.0, 0.1, -0.2)).length() < 1e-9);
        let weak = knockback(DVec3::ZERO, DVec3::X, 0.0, 0.0, &rules);
        assert_eq!(weak, DVec3::ZERO);
    }
}
