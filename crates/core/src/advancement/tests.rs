use super::*;
use crate::content::Content;
use crate::pack::PackSet;
use std::path::Path;

fn base_packs() -> PackSet {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    PackSet::discover(&dir, &mut Vec::new())
}

fn content() -> Content {
    let packs = base_packs();
    let (content, errors) = Content::load(&packs, &PackSet::default());
    let ours: Vec<_> = (errors.iter())
        .filter(|e| e.to_string().contains("advancement"))
        .collect();
    assert!(ours.is_empty(), "{ours:#?}");
    content
}

pub(super) fn id(text: &str) -> Identifier {
    text.parse().unwrap()
}

pub(super) fn entry(
    name: &str,
    parent: Option<AdvancementId>,
    criteria: Vec<Criterion>,
) -> Advancement {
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

pub(super) fn tree(list: Vec<Advancement>) -> Advancements {
    let tab = AdvancementTab {
        id: id("test:tab"),
        icon: ItemId(1),
        order: 0,
    };
    Advancements::new(list, vec![tab])
}

pub(super) fn one(criterion: Criterion) -> Advancements {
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

/// The starting camp may be missing (world option) or already emptied: neither its pages
/// nor what hangs from its note may be the only way to a recipe.
#[test]
fn every_recipe_is_taught_without_the_starting_camp() {
    let content = content();
    let advancements = &content.advancements;
    let note = Some(advancements.key(&id("strata:camp_note")).unwrap());
    let out_of_reach = |entry: &Advancement| {
        let mut at = entry.parent;
        while at.is_some() && at != note {
            at = at.and_then(|a| advancements.get(a)).and_then(|a| a.parent);
        }
        at.is_some()
    };
    let mut taught: BTreeSet<RecipeId> = content.recipes.starting().collect();
    for entry in advancements.list.iter().filter(|a| !out_of_reach(a)) {
        for &recipe in &entry.reward.recipes {
            taught.extend(content.recipes.learnt_with(recipe));
        }
    }
    // The hints of their advancements give the pattern.
    let told = [
        "strata:iron_pickaxe",
        "strata:diamond_pickaxe",
        "strata:oak_door",
    ];
    for name in told {
        taught.extend(
            content
                .recipes
                .learnt_with(content.recipes.key(&id(name)).unwrap()),
        );
    }
    let untaught: Vec<_> = (content.recipes.iter())
        .filter(|(key, _, _)| !taught.contains(key))
        .map(|(_, name, _)| name.to_string())
        .collect();
    assert!(untaught.is_empty(), "never taught: {untaught:?}");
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
    let base = base_packs();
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
        (
            "advancements/odd_note.ron",
            entry("None", "main", "ReadNote(Some(\"strata:nothing\"))"),
        ),
        (
            "advancements/odd_biome.ron",
            entry("None", "main", "Biome(\"strata:nowhere\")"),
        ),
        (
            "advancements/odd_dimension.ron",
            entry("None", "main", "Dimension(\"strata:nowhere\")"),
        ),
        (
            "advancements/odd_kind.ron",
            entry(
                "None",
                "main",
                "Statistic(stat: \"strata:mined\", kind: Some(\"strata:nothing\"), at_least: 1)",
            ),
        ),
        (
            "advancements/not_per_kind.ron",
            entry(
                "None",
                "main",
                "Statistic(stat: \"strata:deaths\", kind: Some(\"strata:stone\"), at_least: 1)",
            ),
        ),
        (
            "advancements/known_names.ron",
            entry(
                "\"test:root\"",
                "main",
                "Biome(\"strata:beach\"), Dimension(\"strata:terra\"), Statistic(stat: \"strata:mined\", kind: Some(\"strata:stone\"), at_least: 1)",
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
        blocks: &content.blocks,
        messages: &content.messages,
        biomes: pack_names(&base, "biomes"),
        dimensions: pack_names(&base, "dimensions"),
    };
    let advancements = load_advancements(&packs, &sources, &mut errors);
    std::fs::remove_dir_all(&dir).unwrap();
    let names: Vec<String> = advancements.list.iter().map(|a| a.id.to_string()).collect();
    assert_eq!(names, ["test:child", "test:known_names", "test:root"]);
    assert_eq!(errors.len(), 14, "{errors:#?}");
    let child = advancements.key(&id("test:child")).unwrap();
    let root = advancements.key(&id("test:root")).unwrap();
    assert_eq!(advancements.get(child).unwrap().parent, Some(root));
    assert_eq!(
        advancements.tabs.len(),
        1,
        "the other tab lost its only advancement"
    );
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
fn a_missing_icon_is_told_and_takes_nothing_away() {
    let dir = std::env::temp_dir().join(format!("strata-odd-icon-{}", std::process::id()));
    let entry = |parent: &str, icon: &str| {
        format!(
            "Advancement(tab: \"test:main\", parent: {parent}, icon: \"strata:{icon}\", criteria: [Craft(Any)])"
        )
    };
    let (root, child) = (
        entry("None", "gone_head"),
        entry("Some(\"test:root\")", "stick"),
    );
    let files = [
        (
            "advancement_tabs/main.ron",
            "AdvancementTab(icon: \"strata:stick\")",
        ),
        ("advancements/root.ron", &root),
        ("advancements/child.ron", &child),
    ];
    write_pack(&dir, &files);
    let packs = PackSet::joined(&base_packs(), &PackSet::discover(&dir, &mut Vec::new()));
    let (content, errors) = Content::load(&packs, &PackSet::default());
    std::fs::remove_dir_all(&dir).unwrap();
    for name in ["test:root", "test:child"] {
        assert!(
            content.advancements.key(&name.parse().unwrap()).is_some(),
            "{name}"
        );
    }
    let told = errors
        .iter()
        .filter(|error| error.to_string().contains("gone_head"));
    assert_eq!(told.count(), 1);
}
