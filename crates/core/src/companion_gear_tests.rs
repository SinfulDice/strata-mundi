use super::*;
use crate::companion::Role;
use crate::pack::PackSet;
use crate::upgrade::with_upgrade;
use std::path::Path;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, errors) = Content::load(&packs, &PackSet::default());
    assert!(errors.is_empty(), "{errors:?}");
    content
}

fn piece(content: &Content, name: &str, upgrades: &[(&str, u8)]) -> ItemStack {
    let item = content.items.key(&name.parse().unwrap()).unwrap();
    let stack = ItemStack::new(item, 1, &content.items);
    (upgrades.iter()).fold(stack, |stack, (id, level)| {
        with_upgrade(&stack, &id.parse().unwrap(), *level)
    })
}

fn bonus(content: &Content, worn: &[ItemStack]) -> GearBonus {
    GearBonus::of(worn.iter(), &content.harnesses, &content.upgrades)
}

#[test]
fn the_same_effect_on_two_pieces_counts_once() {
    let content = content();
    let vigour = |level| [("strata:companion_vigour", level)];
    let collar = piece(&content, "strata:leather_collar", &vigour(1));
    let armour = piece(&content, "strata:iron_companion_armor", &vigour(3));
    let one = bonus(&content, std::slice::from_ref(&armour));
    assert!((one.on(CreatureStat::Health, 20.0) - 26.0).abs() < 1e-3);
    let both = bonus(&content, &[collar, armour]);
    assert!((both.on(CreatureStat::Health, 20.0) - 31.2).abs() < 1e-3);
    assert_eq!(both.protection(), 10);
}

#[test]
fn padding_adds_to_the_armour_it_is_in() {
    let content = content();
    let padded = [("strata:companion_padding", 3), ("strata:nothing", 2)];
    let armour = piece(&content, "strata:diamond_companion_armor", &padded);
    assert_eq!(bonus(&content, &[armour]).protection(), 19);
    assert_eq!(bonus(&content, &[]), GearBonus::default());
}

#[test]
fn glass_brightens_only_what_glows() {
    let content = content();
    let glass = [("strata:companion_glass", 2)];
    let worn = bonus(
        &content,
        &[piece(&content, "strata:companion_harness", &glass)],
    );
    assert_eq!((worn.glow(13), worn.glow(14), worn.glow(0)), (15, 15, 0));
}

/// Every companion has a use for each piece, sees it on itself, and has an upgrade that
/// makes it better at what it is for.
#[test]
fn every_companion_is_served() {
    let content = content();
    let deed = |role| match role {
        Role::Attacker => vec![Deed::Strikes],
        Role::Healer => vec![Deed::Heals],
        Role::Protector => vec![Deed::Taunts],
        Role::Helper => vec![Deed::Fetches, Deed::Shines],
    };
    let mut companions = 0;
    for (kind, raised) in &content.livestock {
        let Some(def) = raised.taming.as_ref().and_then(|t| t.companion.as_ref()) else {
            continue;
        };
        companions += 1;
        let species = content.entities.get(*kind).unwrap();
        let pieces: Vec<_> = (content.harnesses.iter())
            .filter(|(_, piece)| def.wears.contains(&piece.place))
            .collect();
        for place in &def.wears {
            assert!(pieces.iter().any(|(_, piece)| piece.place == *place));
        }
        let shown = pieces.iter().filter(|(_, piece)| !piece.worn.is_empty());
        for (item, piece) in shown {
            let fits = piece.worn.iter().any(|look| {
                let rig = content.rigs.by_identifier(&look.rig).unwrap();
                rig.over == species.rig
            });
            assert!(fits, "{item:?} is not seen on {kind:?}");
        }
        let upgrades = content.upgrades.list().iter();
        let suits = |upgrade: &&crate::upgrade::Upgrade| {
            let targets = upgrade.applies_to.as_ref();
            targets.is_some_and(|targets| pieces.iter().any(|(item, _)| targets.accepts(**item)))
        };
        let stats: Vec<CreatureStat> = (upgrades.filter(suits))
            .flat_map(|upgrade| &upgrade.levels[0].effects)
            .filter_map(|effect| match effect {
                Effect::Stat { stat, .. } => CreatureStat::of(stat),
                _ => None,
            })
            .collect();
        let served = deed(def.role).into_iter().any(|deed| {
            deed.value(species, &GearBonus::default()).is_some() && stats.contains(&deed.stat())
        });
        assert!(served, "{kind:?}");
    }
    assert!(companions >= 7);
}

#[test]
fn a_tooltip_says_who_wears_it_before_its_numbers() {
    let content = content();
    let item = (content.items)
        .key(&"strata:iron_companion_armor".parse().unwrap())
        .unwrap();
    let hidden = content.item_tooltip(item, "en", false);
    assert!(
        hidden.contains("Wolf") && !hidden.contains("10"),
        "{hidden}"
    );
    let known = content.item_tooltip(item, "en", true);
    assert!(known.contains("+10 protection"), "{known}");
}
