//! Waking for the first time in the middle of the night: the camp is quiet, on the real
//! terrain, from the loading on.

#![allow(clippy::unwrap_used)]

use super::test_player::Player;
use strata_core::content::EntityTypeId;

const MIDNIGHT: u64 = 18_000;

#[test]
fn no_monster_appears_near_the_camp_nor_while_the_world_loads() {
    let mut player = Player::arrive_with(|meta| {
        meta.day_time = MIDNIGHT;
        meta.start_camp = true;
    });
    let zombie: EntityTypeId = player.species("strata:zombie");
    let mut known = Vec::new();
    let mut first = None;
    for tick in 0..2400 {
        player.server.tick();
        let game = &player.server.game;
        let at = game.player_body().unwrap().position;
        for (entity, mob) in game.ecs.mobs.iter() {
            if mob.kind != zombie || known.contains(&entity) {
                continue;
            }
            known.push(entity);
            first.get_or_insert(tick);
            let away = game.ecs.bodies.get(entity).unwrap().position.distance(at);
            assert!(away > 23.0, "{away} blocks from the player");
        }
        if known.is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    let first = first.unwrap();
    assert!(first >= 60, "three seconds of peace: {first}");
}
