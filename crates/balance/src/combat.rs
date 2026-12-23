//! Blows of each sword against each armour, with the game's own damage rules, tick by tick.

use crate::game::Game;
use crate::gear::Stage;
use strata_core::content::ItemId;
use strata_core::gear::WeaponDef;
use strata_core::inventory::{ARMOR, ItemStack, PlayerInventory};
use strata_core::survival::{Defences, Health, blow_damage, charge, engine, take_hit};
use strata_core::worn::{WornStats, inventory_worn_stats};

/// A player beaten by another who waits for the full charge of every blow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Duel {
    pub blows: u32,
    pub seconds: f64,
    /// Share of a new weapon's uses one kill takes.
    pub weapon_wear: f64,
    /// Share of a chestplate's uses the loser spends.
    pub armor_wear: f64,
}

/// No fight lasts longer (an armour that stops everything).
const MAX_TICKS: u64 = 20 * 600;

/// What wearing the armour of `stage` gives, set bonuses included.
pub fn worn(game: &Game, armor: &[ItemId]) -> WornStats {
    let content = &game.content;
    let mut inventory = PlayerInventory::default();
    for (slot, &item) in ARMOR.zip(armor) {
        inventory.slots.slots[slot] = Some(ItemStack::new(item, 1, &content.items));
    }
    inventory_worn_stats(&inventory, &content.items, &content.upgrades, &content.worn)
}

/// Share of a blow the armour takes away.
pub fn absorbed(game: &Game, protection: u16) -> f64 {
    let armor = &game.content.survival.rules.armor;
    f64::from((f32::from(protection) * armor.per_point).clamp(0.0, armor.max))
}

fn weapon(game: &Game, sword: Option<ItemId>) -> WeaponDef {
    let rules = &game.content.survival.rules.combat;
    let fist = WeaponDef {
        damage: rules.fist_damage,
        attack_speed: rules.fist_speed,
    };
    let held = sword.and_then(|item| game.content.items.get(item)?.gear.weapon);
    held.unwrap_or(fist)
}

/// `None` when the fight would never end.
pub fn duel(game: &Game, sword: Option<ItemId>, armor: &[ItemId]) -> Option<Duel> {
    let content = &game.content;
    let survival = &content.survival;
    let rules = &survival.rules;
    let weapon = weapon(game, sword);
    let stats = worn(game, armor);
    let defences = Defences {
        protection: stats.protection,
        worn: Some(&stats.values),
        effects: None,
    };
    let mut health = Health::full(rules.health.max);
    let kind = survival.damage.get(&engine("attack"));
    let (mut blows, mut landed, mut wear, mut last) = (0_u32, 0_u32, 0_u32, None::<u64>);
    for tick in 0..MAX_TICKS {
        let charged = last.map_or(1.0, |last| charge(tick - last, weapon.attack_speed));
        if charged >= 1.0 {
            let amount = blow_damage(weapon.damage, charged, false, &rules.combat);
            let dealt = take_hit(
                &mut health,
                kind,
                amount,
                &defences,
                (rules, &survival.effects),
            );
            blows += 1;
            // A blow during the invulnerability of the last one wears nothing.
            if dealt > 0.0 {
                landed += 1;
                wear += ((amount / rules.armor.wear_per_damage).floor() as u32).max(1);
            }
            last = Some(tick);
        }
        if health.is_dead() {
            let uses = |item: Option<&ItemId>| {
                let durability = content.items.get(*item?)?.durability?;
                Some(f64::from(durability))
            };
            let spent = f64::from(landed * u32::from(rules.combat.weapon_wear));
            return Some(Duel {
                blows,
                seconds: tick as f64 / 20.0,
                weapon_wear: uses(sword.as_ref()).map_or(0.0, |uses| spent / uses),
                armor_wear: uses(armor.get(1)).map_or(0.0, |uses| f64::from(wear) / uses),
            });
        }
        health.tick();
    }
    None
}

/// Protection points beyond what the rules count: worn for nothing.
pub fn wasted_protection(game: &Game, stage: &Stage) -> u16 {
    let armor = &game.content.survival.rules.armor;
    let useful = (armor.max / armor.per_point).ceil() as u16;
    worn(game, &stage.armor).protection.saturating_sub(useful)
}
