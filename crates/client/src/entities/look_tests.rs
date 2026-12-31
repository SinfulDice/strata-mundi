//! The young, their coats, and what creatures show of what they do.

use super::*;
use std::path::Path;
use strata_core::pack::PackSet;

const ID: NetEntity = NetEntity(1);

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn sheep(content: &Content) -> ClientEntities {
    alone(content, "strata:sheep")
}

fn alone(content: &Content, name: &str) -> ClientEntities {
    let kind = content.entities.key(&name.parse().unwrap());
    let mut entities = ClientEntities::default();
    let state = EntityState::new(ID, kind.unwrap(), [0.0, 64.0, 0.0], 0.0);
    entities.spawn_from(state, content);
    entities
}

fn dressed(young: bool, coat: Option<u8>) -> Looks {
    Looks {
        young,
        coat,
        ..Looks::default()
    }
}

/// The names of its model and of what it wears, and the tint.
fn model(entities: &ClientEntities, content: &Content) -> (String, Vec<(String, [f32; 3])>) {
    let creature = entities.entities[&ID].creature.as_ref().unwrap();
    let name = |rig| content.rigs.identifier(rig).unwrap().to_string();
    let worn = creature.outfit.layers().iter();
    let worn = worn.map(|worn| (name(worn.rig), worn.tint));
    (name(creature.rig), worn.collect())
}

#[test]
fn a_lamb_grows_up_and_a_shorn_sheep_wears_nothing() {
    let content = content();
    let mut entities = sheep(&content);
    let (rig, worn) = model(&entities, &content);
    assert_eq!((rig.as_str(), worn.len()), ("strata:sheep", 0));
    let coat = Some(4);
    entities.appears(ID, dressed(true, coat), &content);
    let (rig, lamb) = model(&entities, &content);
    assert_eq!(
        (rig.as_str(), lamb[0].0.as_str()),
        ("strata:lamb", "strata:lamb_fleece")
    );
    // Packs read again change nothing.
    entities.use_content(&content);
    assert_eq!(model(&entities, &content).1, lamb);
    entities.appears(ID, dressed(false, coat), &content);
    let (rig, grown) = model(&entities, &content);
    assert_eq!(
        (rig.as_str(), grown[0].0.as_str()),
        ("strata:sheep", "strata:fleece")
    );
    assert_eq!(grown[0].1, lamb[0].1, "the same colour");
}

#[test]
fn deeds_are_shown_once_and_a_quiet_creature_is_heard_now_and_then() {
    let content = content();
    let mut entities = sheep(&content);
    entities.acted(ID, EntityAction::Shear, &content);
    let signs = entities.take_signs(&content);
    assert!(signs.len() == 1 && signs[0].0.sound.is_some() && signs[0].0.particle.is_some());
    assert!((signs[0].1.size.0 - 0.9).abs() < 1e-6);
    assert!(entities.take_signs(&content).is_empty());
    for _ in 0..6000 {
        entities.advance(0.05);
    }
    let heard = entities.take_signs(&content);
    assert!(
        (6..=25).contains(&heard.len()),
        "{} in five minutes",
        heard.len()
    );
    assert!(
        heard
            .iter()
            .all(|(_, shown)| (shown.of).is_some_and(|(_, action)| action == EntityAction::Murmur))
    );
}

#[test]
fn a_firefly_lights_the_way_of_its_owner_only() {
    let content = content();
    let mut entities = alone(&content, "strata:giant_firefly");
    assert_eq!(
        entities.lamps(&content).count(),
        0,
        "a wild one is only seen"
    );
    let tame = Looks {
        tame: true,
        ..Looks::default()
    };
    entities.appears(ID, tame, &content);
    let (at, level) = entities.lamps(&content).next().unwrap();
    assert!((64.0..65.0).contains(&at.y) && level >= 12, "{at} {level}");
    assert_eq!(sheep(&content).lamps(&content).count(), 0);
}

#[test]
fn a_zombie_wears_the_cap_it_came_with() {
    let content = content();
    let mut entities = alone(&content, "strata:zombie");
    let cap = content.items.key(&"strata:leather_cap".parse().unwrap());
    let capped = Looks {
        helmet: cap,
        ..Looks::default()
    };
    entities.appears(ID, capped, &content);
    let (_, worn) = model(&entities, &content);
    assert_eq!(worn.len(), 1);
    assert_eq!(worn[0].0, "strata:zombie_cap");
    entities.appears(ID, Looks::default(), &content);
    assert!(model(&entities, &content).1.is_empty());
}
