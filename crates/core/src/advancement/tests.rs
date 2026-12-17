use super::*;
use crate::content::Content;
use crate::pack::PackSet;
use crate::stats::Statistics;
use std::path::Path;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, errors) = Content::load(&packs, &PackSet::default());
    let ours: Vec<_> = (errors.iter())
        .filter(|e| e.to_string().contains("advancement"))
        .collect();
    assert!(ours.is_empty(), "{ours:#?}");
    content
}

fn id(text: &str) -> Identifier {
    text.parse().unwrap()
}

fn entry(name: &str, parent: Option<AdvancementId>, criteria: Vec<Criterion>) -> Advancement {
    Advancement {
        id: id(&format!("test:{name}")),
        tab: id("test:tab"),
        parent,
        icon: ItemId(1),
        criteria,
        any: false,
        hidden: false,
        reward: Reward::default(),
        order: 0,
    }
}

fn tree(list: Vec<Advancement>) -> Advancements {
    let tab = AdvancementTab {
        id: id("test:tab"),
        icon: ItemId(1),
        order: 0,
    };
    Advancements::new(list, vec![tab])
}

fn one(criterion: Criterion) -> Advancements {
    tree(vec![entry("only", None, vec![criterion])])
}

#[test]
fn the_survival_tab_loads_whole_translated_and_laid_out() {
    let content = content();
    let advancements = &content.advancements;
    assert!(advancements.list.len() >= 40, "{}", advancements.list.len());
    let survival = id("strata:survival");
    assert_eq!(advancements.tabs.len(), 1, "empty tabs are left out");
    assert_eq!(advancements.tabs[0].id, survival);
    let keys = advancements.translation_keys();
    assert!(content.translations.missing(&keys).is_empty());
    let layout = advancements.layout(&survival, |_| true);
    assert_eq!(layout.nodes.len(), advancements.list.len());
    for node in &layout.nodes {
        let entry = advancements.get(node.advancement).unwrap();
        if let Some(parent) = entry.parent.and_then(|p| layout.place(p)) {
            assert_eq!(parent.column + 1, node.column, "{}", entry.id);
            assert!(parent.row <= node.row, "{}", entry.id);
        }
    }
    let first = advancements.key(&id("strata:first_log")).unwrap();
    let pickaxe = advancements.key(&id("strata:diamond_pickaxe")).unwrap();
    let mut ancestors = 0;
    let mut at = advancements.get(pickaxe).unwrap().parent;
    while let Some(parent) = at {
        ancestors += 1;
        at = advancements.get(parent).unwrap().parent;
        if at.is_none() {
            assert_eq!(
                parent, first,
                "the diamond pickaxe leads back to the first log"
            );
        }
    }
    assert!(ancestors >= 8);
}

fn write_pack(dir: &Path, files: &[(&str, &str)]) {
    let root = dir.join("test");
    std::fs::create_dir_all(root.join("advancements")).unwrap();
    std::fs::create_dir_all(root.join("advancement_tabs")).unwrap();
    std::fs::write(root.join("pack.ron"), "(namespace: \"test\", priority: 0)").unwrap();
    for (path, text) in files {
        std::fs::write(root.join(path), text).unwrap();
    }
}

#[test]
fn broken_parents_cycles_and_names_are_reported_and_left_out() {
    let content = content();
    let dir = std::env::temp_dir().join(format!("strata-advancements-{}", std::process::id()));
    let entry = |parent: &str, tab: &str, criterion: &str| {
        format!(
            "Advancement(tab: \"test:{tab}\", parent: {parent}, icon: \"strata:stick\", criteria: [{criterion}])"
        )
    };
    let obtain = "Obtain(Item(\"strata:stick\"))";
    let files = [
        (
            "advancement_tabs/main.ron",
            "AdvancementTab(icon: \"strata:stick\")".to_owned(),
        ),
        (
            "advancement_tabs/other.ron",
            "AdvancementTab(icon: \"strata:apple\", order: 1)".to_owned(),
        ),
        ("advancements/root.ron", entry("None", "main", obtain)),
        (
            "advancements/child.ron",
            entry("\"test:root\"", "main", "Craft(Any)"),
        ),
        (
            "advancements/loop_a.ron",
            entry("\"test:loop_b\"", "main", obtain),
        ),
        (
            "advancements/loop_b.ron",
            entry("\"test:loop_a\"", "main", obtain),
        ),
        (
            "advancements/under_loop.ron",
            entry("\"test:loop_a\"", "main", obtain),
        ),
        (
            "advancements/orphan.ron",
            entry("\"test:nobody\"", "main", obtain),
        ),
        (
            "advancements/elsewhere.ron",
            entry("\"test:root\"", "other", obtain),
        ),
        (
            "advancements/odd_item.ron",
            entry("None", "main", "Obtain(Item(\"strata:nothing\"))"),
        ),
        (
            "advancements/odd_stat.ron",
            entry(
                "None",
                "main",
                "Statistic(stat: \"strata:nope\", at_least: 1)",
            ),
        ),
        ("advancements/no_tab.ron", entry("None", "missing", obtain)),
        ("advancements/empty.ron", entry("None", "main", "")),
    ];
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    write_pack(&dir, &files);
    let mut errors = Vec::new();
    let packs = PackSet::discover(&dir, &mut errors);
    let sources = AdvancementSources {
        items: &content.items,
        tags: &content.tags,
        recipes: &content.recipes,
        entities: &content.entities,
        statistics: &content.statistics,
    };
    let advancements = load_advancements(&packs, &sources, &mut errors);
    std::fs::remove_dir_all(&dir).unwrap();
    let names: Vec<String> = advancements.list.iter().map(|a| a.id.to_string()).collect();
    assert_eq!(names, ["test:child", "test:root"]);
    assert_eq!(errors.len(), 9, "{errors:#?}");
    let child = advancements.key(&id("test:child")).unwrap();
    let root = advancements.key(&id("test:root")).unwrap();
    assert_eq!(advancements.get(child).unwrap().parent, Some(root));
    assert_eq!(
        advancements.tabs.len(),
        1,
        "the other tab lost its only advancement"
    );
}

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
            Event::Upgraded,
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
fn progress_is_saved_by_name_and_keeps_what_packs_lost() {
    let advancements = tree(vec![
        entry("made", None, vec![Criterion::Upgrade]),
        entry(
            "half",
            Some(0),
            vec![Criterion::SetBonus, Criterion::Level(3)],
        ),
    ]);
    let mut state = ProgressState::default();
    advancements.record(&mut state, &Event::Upgraded);
    advancements.record(&mut state, &Event::SetBonus);
    advancements.record(&mut state, &Event::Biome(&id("test:plains")));
    let mut saved = state.to_saved(&advancements);
    assert_eq!(saved.done, [id("test:made")]);
    assert_eq!(saved.met.get(&id("test:half")), Some(&vec![0]));
    saved.done.push(id("gone:old"));
    let text = ron::to_string(&saved).unwrap();
    let back: SavedProgress = ron::from_str(&text).unwrap();
    let restored = ProgressState::from_saved(back, &advancements);
    assert_eq!(restored.done, state.done);
    assert_eq!(restored.met_count(1), 1);
    assert_eq!(restored.biomes, state.biomes);
    assert!(
        restored
            .to_saved(&advancements)
            .done
            .contains(&id("gone:old"))
    );
    let older: SavedProgress = ron::from_str("()").unwrap();
    assert_eq!(
        ProgressState::from_saved(older, &advancements),
        ProgressState::default()
    );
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
