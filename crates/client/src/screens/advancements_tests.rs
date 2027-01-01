use super::*;
use crate::screens::console::ConsoleLog;
use crate::screens::creation::GenerationSources;
use crate::settings::Settings;
use std::path::Path;
use strata_core::content::Content;
use strata_core::id::Identifier;
use strata_core::pack::PackSet;

/// The inside of the tree in `advancements.ron`.
const VIEW: (u32, u32) = (298, 96);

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
    with_model_in(content, "en", state, progress, focus, f)
}

fn with_model_in<R>(
    content: &Content,
    language: &str,
    state: &mut AdvancementsState,
    progress: (&ProgressView, bool),
    focus: Option<usize>,
    f: impl FnOnce(&mut AdvancementsModel<'_>) -> R,
) -> R {
    let mut settings = Settings::default();
    settings.interface.language = language.to_owned();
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
        bears: &[],
        places: Default::default(),
        progress: Some(progress),
        wardrobe: &mut crate::skins::Wardrobe::new(Default::default()),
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
        heads: Vec::new(),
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
    let (tree, title, reward) =
        with_model(&content, &mut state, (&progress, true), Some(index), |m| {
            let tree = m.tree("tree", VIEW).unwrap();
            (
                tree,
                m.text("detail_title").unwrap(),
                m.text("detail_reward").unwrap(),
            )
        });
    let x = tree.offset.0 + i32::from(column) * tree.step.0 as i32;
    assert!(
        x >= MARGIN && x + tree.size as i32 <= VIEW.0 as i32 - MARGIN,
        "{x}"
    );
    assert_eq!(title, "Nothing can stop it");
    assert_eq!(reward, "Reward: 100 experience points, 5 recipes");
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

/// Places in `advancements.ron`: the status and the reward keep to one line each above the hint, which has
/// three lines above the buttons.
#[test]
fn every_status_and_hint_fits_its_place_in_every_language() {
    let content = content();
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let packs = PackSet::discover(&assets.join("packs"), &mut Vec::new());
    let ui = crate::ui::UiAssets::load(&assets.join("ui"), &packs, &mut Vec::new()).unwrap();
    let atlas = crate::ui::UiAtlas::build(&content, ui.font.font(1));
    let painter = crate::ui::Painter::new(&atlas, 1);
    let every: Vec<String> = (content.advancements.list.iter())
        .map(|a| a.id.to_string())
        .collect();
    let every: Vec<&str> = every.iter().map(String::as_str).collect();
    let mut wide = Vec::new();
    for language in ["fr", "en", "lol"] {
        for progress in [view(&[]), view(&every)] {
            let mut state = AdvancementsState::default();
            let progress = (&progress, false);
            with_model_in(&content, language, &mut state, progress, None, |model| {
                for (index, entry) in content.advancements.list.iter().enumerate() {
                    let status = model.status(index);
                    let hint = model.shared.tr(&entry.hint_key());
                    let reward = model.reward_text(index).unwrap_or_default();
                    for (text, room) in [(status, 276), (reward, 276), (hint, 3 * 290)] {
                        if painter.text_width(&text) > room {
                            wide.push(format!("{language} {}: {text}", painter.text_width(&text)));
                        }
                    }
                }
            });
        }
    }
    assert!(wide.is_empty(), "{wide:#?}");
}
