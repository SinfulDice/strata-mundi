#![allow(clippy::unwrap_used)]

use super::super::tests::setup;
use super::*;
use strata_core::sky::DayCycle;

#[test]
fn a_creature_appears_where_asked_and_only_where_commands_are_allowed() {
    let (mut game, mut meta, content) = setup();
    let mut console = Console {
        game: &mut game,
        meta: &mut meta,
        content: &content,
        cycle: DayCycle::default(),
    };
    let done = console.run("/summon cow").feedback;
    assert_eq!(done.key, "command-summon-done");
    assert_eq!(done.args[0].1, "entity-strata-cow");
    assert!(!console.run("/summon strata:zombie ~3 70 ~").feedback.error);
    for (line, answer) in [
        ("/summon oak_boat", "command-summon-unknown"),
        ("/summon unicorn", "command-summon-unknown"),
        ("/summon cow 0 -5 0", "command-summon-refused"),
        ("/summon cow 99999999 70 0", "command-summon-refused"),
        ("/summon cow 1 2", "command-usage"),
        ("/summon", "command-usage"),
    ] {
        assert_eq!(console.run(line).feedback.key, answer, "{line}");
    }
    assert!(console.meta.commands_used);
    console.meta.commands = Some(false);
    let refused = console.run("/summon cow").feedback;
    assert_eq!(refused.key, "command-not-allowed");
    let places: Vec<_> = (game.saved_mobs().into_iter())
        .map(|(_, mob)| (mob.kind.to_string(), mob.position))
        .collect();
    let cow = ("strata:cow".to_owned(), [0.5, 80.0, 0.5]);
    let zombie = ("strata:zombie".to_owned(), [3.5, 70.0, 0.5]);
    assert_eq!(places, [cow, zombie]);
}
