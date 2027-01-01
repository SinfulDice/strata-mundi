#![allow(clippy::unwrap_used)]

use super::super::tests::setup;
use super::*;
use strata_core::sky::DayCycle;

#[test]
fn effects_are_given_and_taken_away_on_who_is_named() {
    let (mut game, mut meta, content) = setup();
    game.set_mode(strata_protocol::GameMode::Survival);
    let mut console = Console {
        game: &mut game,
        meta: &mut meta,
        content: &content,
        cycle: DayCycle::default(),
    };
    for (line, answer) in [
        ("/effect give me haste", "command-effect-given"),
        ("/effect give me strata:poison 10 2", "command-effect-given"),
        ("/effect give me poison 5 1", "command-effect-refused"),
        ("/effect give me luck", "command-effect-unknown"),
        ("/effect clear me haste", "command-effect-ended"),
        ("/effect clear me haste", "command-effect-absent"),
        ("/effect clear me", "command-effect-cleared"),
        ("/effect give near haste", "command-effect-nobody"),
        ("/summon cow", "command-summon-done"),
        ("/effect give near haste", "command-effect-given"),
        ("/effect give me poison -1", "command-usage"),
        ("/effect give me poison 1 1 1", "command-usage"),
        ("/effect give everyone poison", "command-usage"),
        ("/effect give me", "command-usage"),
        ("/effect", "command-usage"),
    ] {
        assert_eq!(console.run(line).feedback.key, answer, "{line}");
    }
}
