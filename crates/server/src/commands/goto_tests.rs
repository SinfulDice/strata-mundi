#![allow(clippy::unwrap_used)]

use super::super::tests::setup;
use super::*;
use crate::ecs::Travel;
use strata_core::sky::DayCycle;

#[test]
fn the_creatures_around_are_sent_where_asked_and_the_far_ones_are_not() {
    let (mut game, mut meta, content) = setup();
    let mut console = Console {
        game: &mut game,
        meta: &mut meta,
        content: &content,
        cycle: DayCycle::default(),
    };
    console.run("/summon cow ~3 ~ ~");
    console.run("/summon zombie ~90 ~ ~");
    let travels = |console: &Console<'_>| {
        let mobs = console.game.ecs.mobs.iter();
        mobs.map(|(entity, _)| console.game.mob_travel(entity))
            .collect::<Vec<_>>()
    };
    for line in ["/goto me", "/goto ~ 70 ~4", "/goto away"] {
        let done = console.run(line).feedback;
        assert_eq!(done.key, "command-goto-done", "{line}");
        assert_eq!(done.args[0].1, "1");
        assert_eq!(travels(&console), [Travel::Searching, Travel::Idle]);
    }
    for outside in ["/goto 1e30 64 0", "/goto 0 -5 0"] {
        let refused = console.run(outside).feedback;
        assert_eq!(refused.key, "command-goto-outside", "{outside}");
    }
    assert!(!console.run("/goto stop").feedback.error);
    assert_eq!(travels(&console), [Travel::Idle; 2]);
    for wrong in ["/goto", "/goto 1 2", "/goto here", "/goto 1 NaN 3"] {
        assert_eq!(console.run(wrong).feedback.key, "command-usage", "{wrong}");
    }
}
