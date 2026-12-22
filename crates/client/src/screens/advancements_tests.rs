use super::*;
use crate::screens::console::ConsoleLog;
use crate::screens::creation::GenerationSources;
use crate::settings::Settings;
use std::path::Path;
use strata_core::content::Content;
use strata_core::id::Identifier;
use strata_core::pack::PackSet;

/// The inside of the tree in `advancements.ron`.
const VIEW: (u32, u32) = (298, 104);

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn id(text: &str) -> Identifier {
    text.parse().unwrap()
}

/// Runs `f` on the model of the tree with `view` (creative or not) and `focus`.
fn with_model<R>(
    content: &Content,
    state: &mut AdvancementsState,
    progress: (&ProgressView, bool),
    focus: Option<usize>,
    f: impl FnOnce(&mut AdvancementsModel<'_>) -> R,
) -> R {
    let mut settings = Settings::default();
    settings.interface.language = "en".to_owned();
    let (console, generation) = (ConsoleLog::default(), GenerationSources::default());
    let key_labels = |_| (String::new(), String::new());
    let mut effects = Vec::new();
    let shared = Shared {
        content,
        settings: &mut settings,
        worlds: &[],
        icons: &[],
        inventory: None,
        container: None,
        crafting: None,
        levels: None,
        focus: focus.map(|index| ("tree".to_owned(), index)),
        key_labels: &key_labels,
        newer_version: None,
        console: &console,
        packs: &[],
        generation: &generation,
        statistics: None,
        knowledge: None,
        places: Default::default(),
        progress: Some(progress),
        effects: &mut effects,
    };
    let mut model = AdvancementsModel {
        state,
        progress: Some(progress),
        shared,
    };
    f(&mut model)
}

fn view(done: &[&str]) -> ProgressView {
    ProgressView {
        recording: true,
        done: done.iter().map(|d| id(d)).collect(),
        met: Vec::new(),
    }
}

#[test]
fn the_tree_shows_made_open_and_locked_advancements_and_hides_secrets() {
    let content = content();
    let mut state = AdvancementsState::default();
    let progress = view(&["strata:first_log"]);
    let tree = with_model(&content, &mut state, (&progress, false), None, |m| {
        m.tree("tree", VIEW).unwrap()
    });
    let advancements = &content.advancements;
    let death = advancements.key(&id("strata:death")).unwrap();
    assert!(advancements.get(death).unwrap().hidden);
    let shown = advancements.list.len() - 1;
    assert_eq!(
        tree.nodes.len(),
        shown,
        "the hidden death waits for its parent"
    );
    assert_eq!(tree.links.len(), shown - 2, "two roots");
    let states = |state| tree.nodes.iter().filter(|n| n.state == state).count();
    assert_eq!(states(NodeState::Done), 1);
    assert!(
        states(NodeState::Open) >= 4,
        "the log's children and the camp note"
    );
    assert!(states(NodeState::Locked) > 20);
    let creative = with_model(&content, &mut state, (&progress, true), None, |m| {
        (m.tree("tree", VIEW).unwrap(), m.text("note").unwrap())
    });
    assert_eq!(creative.0.nodes.len(), advancements.list.len(), "all shown");
    assert!(creative.0.nodes.iter().all(|n| n.state == NodeState::Open));
    assert!(creative.1.contains("creative"));
}

#[test]
fn the_view_follows_the_focus_and_zooms() {
    let content = content();
    let mut state = AdvancementsState::default();
    let progress = view(&[]);
    let advancements = &content.advancements;
    let target = advancements.key(&id("strata:diamond_pickaxe")).unwrap();
    let (index, column) = with_model(&content, &mut state, (&progress, true), None, |m| {
        let layout = m.layout(&BTreeSet::new());
        let place = layout.place(target).unwrap();
        let index = layout.nodes.iter().position(|n| n.advancement == target);
        (index.unwrap(), place.column)
    });
    let (tree, title, status) =
        with_model(&content, &mut state, (&progress, true), Some(index), |m| {
            let tree = m.tree("tree", VIEW).unwrap();
            (
                tree,
                m.text("detail_title").unwrap(),
                m.text("detail_status").unwrap(),
            )
        });
    let x = tree.offset.0 + i32::from(column) * tree.step.0 as i32;
    assert!(
        x >= MARGIN && x + tree.size as i32 <= VIEW.0 as i32 - MARGIN,
        "{x}"
    );
    assert_eq!(title, "Nothing can stop it");
    assert!(
        status.ends_with(" - Reward: 100 experience points"),
        "{status}"
    );
    let narrow = (120, 60);
    let tree = with_model(&content, &mut state, (&progress, true), Some(index), |m| {
        m.tree("tree", narrow).unwrap()
    });
    let x = tree.offset.0 + i32::from(column) * tree.step.0 as i32;
    assert!(
        x + tree.size as i32 <= narrow.0 as i32 - MARGIN,
        "the window's own size: {x}"
    );
    with_model(&content, &mut state, (&progress, true), None, |m| {
        m.activate("zoom_out", 0);
        m.activate("zoom_out", 0);
    });
    assert_eq!(state.zoom, 0);
    let small = with_model(&content, &mut state, (&progress, true), None, |m| {
        m.tree("tree", VIEW).unwrap()
    });
    assert!(small.size < 20, "squares without icons");
}

#[test]
fn locked_and_started_advancements_say_what_is_missing() {
    let content = content();
    let mut state = AdvancementsState::default();
    let mut progress = view(&["strata:first_log"]);
    progress.met.push((id("strata:planks"), 1));
    let advancements = &content.advancements;
    state.selected = advancements.key(&id("strata:workbench"));
    let locked = with_model(&content, &mut state, (&progress, false), None, |m| {
        m.text("detail_status").unwrap()
    });
    assert!(locked.contains("Saved by the plank"), "{locked}");
    state.selected = advancements.key(&id("strata:artisan"));
    progress
        .done
        .extend(["strata:planks", "strata:workbench"].map(id));
    let off = ProgressView {
        recording: false,
        ..progress.clone()
    };
    let note = with_model(&content, &mut state, (&off, false), None, |m| {
        m.text("note").unwrap()
    });
    assert!(note.contains("turned off"), "{note}");
}
