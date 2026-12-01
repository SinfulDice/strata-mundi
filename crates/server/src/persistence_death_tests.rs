#![allow(clippy::unwrap_used)]

use super::tests::{content, new_world, settings};
use super::*;
use crate::loader::tests::loader;
use crate::rules::BlockRules;
use strata_core::inventory::{Container, DataValue};
use strata_core::survival::{DeathItems, engine};
use strata_protocol::{DeathView, GameMode};

#[test]
fn a_gravestone_the_bed_and_a_death_in_progress_come_back() {
    let (saves, folder, mut meta) = new_world("death");
    meta.on_death = DeathItems::Tomb;
    meta.hardcore = true;
    folder.write_meta(&meta).unwrap();
    let content = content();
    let dimension = DimensionId("strata:terra".parse().unwrap());
    let meta = folder.read_meta().unwrap();
    assert_eq!((meta.on_death, meta.hardcore), (DeathItems::Tomb, true));
    let mut persistence = Persistence::new(settings(&folder, meta), Arc::clone(&content));
    let rules = BlockRules::new(&content);
    let body = Body::at(DVec3::new(0.5, 70.0, 0.5));
    let mut game = Game::new(rules.clone(), 5_000, body, GameMode::Survival);
    let item = |name: &str| content.items.key(&name.parse().unwrap()).unwrap();
    let mut tomb = BlockEntity {
        container: Container::new(48),
        ..BlockEntity::default()
    };
    let helmet = item("strata:diamond_plate_helmet");
    tomb.container.slots[36] = Some(ItemStack::new(helmet, 1, &content.items));
    tomb.container.slots[47] = Some(ItemStack::new(item("strata:dirt"), 9, &content.items));
    tomb.data
        .0
        .insert(engine("owner"), DataValue::Text("local".into()));
    tomb.data.0.insert(engine("experience"), DataValue::Int(35));
    let pos = BlockPos::new(3, 64, 3);
    game.block_entities.insert(pos, tomb.clone());
    game.set_bed(Some((engine("terra"), BlockPos::new(1, 64, 1))));
    let death = DeathView {
        message: "death-strata-lava-1".into(),
        cause: Some(engine("lava")),
        score: 12,
        position: [3.5, 64.0, 3.5],
        items: DeathItems::Tomb,
        tomb: Some(pos),
        hardcore: true,
    };
    game.restore_death(death.clone());
    let mut stats = strata_core::stats::Statistics::default();
    stats.add(&engine("jumps"), 7);
    stats.add_for(&engine("mined"), &"strata:stone".parse().unwrap(), 3);
    game.set_statistics(stats.clone());
    persistence.save(&game, &mut loader(), &dimension, None);

    let reopened = Persistence::new(
        settings(&folder, folder.read_meta().unwrap()),
        content.clone(),
    );
    let mut back = Game::new(rules, 5_000, body, GameMode::Survival);
    back.set_block_entities(reopened.block_entities(&dimension));
    assert_eq!(
        back.block_entities[&pos], tomb,
        "slots by index, owner, experience"
    );
    let start = reopened.player_start(&dimension, || DVec3::ZERO);
    assert_eq!(start.bed, Some((engine("terra"), BlockPos::new(1, 64, 1))));
    assert_eq!(start.death, Some(death));
    assert_eq!(start.statistics, stats);
    std::fs::remove_dir_all(saves).unwrap();
}
