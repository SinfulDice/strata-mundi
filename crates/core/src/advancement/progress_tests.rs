use super::tests::{entry, id, one, tree};
use super::*;
use crate::stats::Statistics;

fn holding(items: &[u16]) -> BTreeSet<ItemId> {
    items.iter().map(|&i| ItemId(i)).collect()
}

#[test]
fn each_kind_of_condition_is_met_by_its_event_only() {
    let stick = ItemMatch::Items([ItemId(3)].into());
    let note = id("test:note");
    let dummy = id("test:dummy");
    let target = EntityTypeId(2);
    let desert = id("test:desert");
    let mut stats = Statistics::default();
    stats.add_for(&id("test:mined"), &id("test:stone"), 4);
    let none = Statistics::default();
    let held = holding(&[3]);
    let other = holding(&[4]);
    let cases: Vec<(Criterion, Event<'_>, Event<'_>)> = vec![
        (
            Criterion::Obtain(stick.clone()),
            Event::Holding(&held),
            Event::Holding(&other),
        ),
        (
            Criterion::Craft(stick.clone()),
            Event::Crafted(ItemId(3)),
            Event::Crafted(ItemId(4)),
        ),
        (
            Criterion::Place(stick.clone()),
            Event::Placed(ItemId(3)),
            Event::Mined(ItemId(3)),
        ),
        (
            Criterion::Mine(stick.clone()),
            Event::Mined(ItemId(3)),
            Event::Placed(ItemId(3)),
        ),
        (
            Criterion::Cook(ItemMatch::Any),
            Event::Cooked(ItemId(9)),
            Event::Grilled(ItemId(9)),
        ),
        (
            Criterion::Grill(ItemMatch::Any),
            Event::Grilled(ItemId(9)),
            Event::Cooked(ItemId(9)),
        ),
        (
            Criterion::Consume(stick.clone()),
            Event::Consumed(ItemId(3)),
            Event::Consumed(ItemId(5)),
        ),
        (
            Criterion::Wear(stick.clone()),
            Event::Wearing(&held),
            Event::Holding(&held),
        ),
        (
            Criterion::Study(ItemMatch::Any),
            Event::Studied(ItemId(2)),
            Event::Crafted(ItemId(2)),
        ),
        (
            Criterion::ReadNote(Some(note.clone())),
            Event::ReadNote(&note),
            Event::ReadNote(&dummy),
        ),
        (
            Criterion::LearnRecipe(None),
            Event::LearnedRecipe(RecipeId(0)),
            Event::TaughtRecipe(RecipeId(0)),
        ),
        (
            Criterion::LearnRecipe(Some(vec![RecipeId(0)])),
            Event::TaughtRecipe(RecipeId(0)),
            Event::TaughtRecipe(RecipeId(1)),
        ),
        (
            Criterion::Biome(desert.clone()),
            Event::Biome(&desert),
            Event::Biome(&note),
        ),
        (
            Criterion::Dimension(desert.clone()),
            Event::Dimension(&desert),
            Event::Biome(&desert),
        ),
        (Criterion::Below(64), Event::Height(30), Event::Height(65)),
        (
            Criterion::Above(200),
            Event::Height(201),
            Event::Height(199),
        ),
        (
            Criterion::Sleep(SleepPlace::Bed),
            Event::Slept(SleepPlace::Bed),
            Event::Slept(SleepPlace::Shelter),
        ),
        (
            Criterion::Sleep(SleepPlace::Anywhere),
            Event::Slept(SleepPlace::Shelter),
            Event::Upgraded,
        ),
        (Criterion::Upgrade, Event::Upgraded, Event::SetBonus),
        (Criterion::SetBonus, Event::SetBonus, Event::Upgraded),
        (Criterion::Level(10), Event::Level(12), Event::Level(9)),
        (
            Criterion::Strike(Some(target)),
            Event::Struck(target),
            Event::Defeated(target),
        ),
        (
            Criterion::Defeat(None),
            Event::Defeated(target),
            Event::Struck(EntityTypeId(3)),
        ),
        (
            Criterion::Statistic {
                stat: id("test:mined"),
                kind: Some(id("test:stone")),
                at_least: 4,
            },
            Event::Statistics(&stats),
            Event::Statistics(&none),
        ),
    ];
    for (criterion, meets, misses) in cases {
        let advancements = one(criterion.clone());
        let mut state = ProgressState::default();
        assert!(
            advancements.record(&mut state, &misses).is_empty(),
            "{criterion:?}"
        );
        assert_eq!(
            advancements.record(&mut state, &meets),
            [0],
            "{criterion:?}"
        );
        assert!(
            advancements.record(&mut state, &meets).is_empty(),
            "made once: {criterion:?}"
        );
    }
}

#[test]
fn several_biomes_count_each_one_once() {
    let advancements = one(Criterion::Biomes(2));
    let mut state = ProgressState::default();
    let (plains, forest) = (id("test:plains"), id("test:forest"));
    assert!(
        advancements
            .record(&mut state, &Event::Biome(&plains))
            .is_empty()
    );
    assert!(
        advancements
            .record(&mut state, &Event::Biome(&plains))
            .is_empty()
    );
    assert_eq!(advancements.record(&mut state, &Event::Biome(&forest)), [0]);
}

#[test]
fn a_child_waits_for_its_parent_and_all_or_any_criteria() {
    let mut child = entry(
        "child",
        Some(0),
        vec![Criterion::Upgrade, Criterion::SetBonus],
    );
    let mut either = entry(
        "either",
        Some(0),
        vec![Criterion::Level(5), Criterion::Upgrade],
    );
    either.any = true;
    child.order = 1;
    let advancements = tree(vec![
        entry("parent", None, vec![Criterion::Level(1)]),
        child,
        either,
    ]);
    let mut state = ProgressState::default();
    assert!(
        advancements.record(&mut state, &Event::Upgraded).is_empty(),
        "no parent yet"
    );
    assert!(advancements.record(&mut state, &Event::SetBonus).is_empty());
    assert_eq!(state.met_count(1), 2);
    assert_eq!(
        advancements.record(&mut state, &Event::Level(1)),
        [0, 2, 1],
        "parent first"
    );
    assert!(advancements.record(&mut state, &Event::Level(9)).is_empty());
}

#[test]
fn hidden_advancements_show_once_their_parent_is_made() {
    let mut secret = entry("secret", Some(0), vec![Criterion::Upgrade]);
    secret.hidden = true;
    let below = entry("below", Some(1), vec![Criterion::SetBonus]);
    let advancements = tree(vec![
        entry("root", None, vec![Criterion::Level(1)]),
        secret,
        below,
    ]);
    let mut done = BTreeSet::new();
    assert!(advancements.visible(0, &done));
    assert!(!advancements.visible(1, &done));
    assert!(!advancements.visible(2, &done), "under a hidden one");
    let layout = advancements.layout(&id("test:tab"), |a| advancements.visible(a, &done));
    assert_eq!(layout.nodes.len(), 1);
    done.insert(0);
    assert!(advancements.visible(1, &done) && advancements.visible(2, &done));
    let layout = advancements.layout(&id("test:tab"), |a| advancements.visible(a, &done));
    let rows: Vec<(u16, u16)> = layout.nodes.iter().map(|n| (n.column, n.row)).collect();
    assert_eq!(rows, [(0, 0), (1, 0), (2, 0)]);
}

#[test]
fn events_only_reach_the_criteria_still_waiting_for_them() {
    let advancements = tree(vec![
        entry("a", None, vec![Criterion::Upgrade]),
        entry("b", None, vec![Criterion::Level(30)]),
    ]);
    let mut state = ProgressState::default();
    for _ in 0..100 {
        advancements.record(&mut state, &Event::Height(10));
    }
    assert_eq!(state.checks, 0, "nothing listens to the height");
    advancements.record(&mut state, &Event::Upgraded);
    advancements.record(&mut state, &Event::Upgraded);
    assert_eq!(state.checks, 1, "a made advancement is not looked at again");
    assert!(!advancements.listens(Trigger::Upgrade, &state));
    assert!(advancements.listens(Trigger::Level, &state));
    assert!(!advancements.listens(Trigger::Height, &state));
}
