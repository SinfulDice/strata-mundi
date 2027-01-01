#![allow(clippy::unwrap_used)]

use super::*;
use crate::generation::WorldTypeChoice;
use crate::screens::console::ConsoleLog;
use crate::screens::menu::{self, Menu};
use crate::settings::Settings;
use crate::ui::{
    Direction, Hit, HitKind, Painter, Rect, UiAssets, UiAtlas, UiContext, draw_screen, navigate,
};
use std::collections::BTreeSet;
use std::path::Path;
use strata_core::generation::{FlatLayer, FlatSettings};
use strata_core::pack::PackSet;

fn id(text: &str) -> Identifier {
    text.parse().unwrap()
}

fn sources() -> GenerationSources {
    let flat = FlatSettings {
        layers: vec![
            FlatLayer {
                block: id("strata:bedrock"),
                thickness: 1,
            },
            FlatLayer {
                block: id("strata:dirt"),
                thickness: 3,
            },
        ],
        caves: false,
        features: false,
    };
    let choice = |name: &str, biome: Option<&str>, flat: Option<FlatSettings>| WorldTypeChoice {
        id: id(name),
        biome: biome.map(id),
        flat,
    };
    GenerationSources {
        catalog: Arc::new(GenerationCatalog {
            types: vec![
                choice("strata:normal", None, None),
                choice("strata:flat", Some("strata:plains"), Some(flat)),
                choice("strata:single_biome", Some("strata:plains"), None),
            ],
            biomes: vec![id("strata:plains"), id("strata:desert")],
            sea_level: 120,
        }),
        maps: None,
    }
}

struct Fixture {
    content: Content,
    ui: UiAssets,
    atlas: UiAtlas,
    settings: Settings,
    console: ConsoleLog,
    generation: GenerationSources,
}

fn fixture() -> Fixture {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut errors = Vec::new();
    let packs = PackSet::discover(&assets.join("packs"), &mut errors);
    let ui = UiAssets::load(&assets.join("ui"), &packs, &mut errors).unwrap();
    let (content, _) = Content::load(&packs, &PackSet::default());
    let atlas = UiAtlas::build(&content, ui.font.font(1));
    Fixture {
        content,
        ui,
        atlas,
        settings: Settings::default(),
        console: ConsoleLog::default(),
        generation: sources(),
    }
}

fn no_labels(_: crate::input::Action) -> (String, String) {
    Default::default()
}

fn shared<'a>(
    content: &'a Content,
    settings: &'a mut Settings,
    console: &'a ConsoleLog,
    generation: &'a GenerationSources,
    effects: &'a mut Vec<Effect>,
) -> Shared<'a> {
    Shared {
        content,
        settings,
        worlds: &[],
        icons: &[],
        inventory: None,
        container: None,
        crafting: None,
        levels: None,
        focus: None,
        key_labels: &no_labels,
        newer_version: None,
        console,
        packs: &[],
        generation,
        statistics: None,
        knowledge: None,
        bears: &[],
        places: Default::default(),
        progress: None,
        wardrobe: Box::leak(Box::new(crate::skins::Wardrobe::new(Default::default()))),
        effects,
    }
}

impl Fixture {
    /// Draws `menu` on the smallest supported screen; returns its interactive elements.
    fn hits(&mut self, menu: &mut Menu) -> Vec<Hit> {
        self.draw(menu, Rect::new(0, 0, 320, 220), |hits, _, _| hits)
    }

    /// Draws `menu` on `screen`, then lets `read` look at it.
    fn draw<R>(
        &mut self,
        menu: &mut Menu,
        screen: Rect,
        read: impl FnOnce(Vec<Hit>, &dyn ScreenModel, &Painter) -> R,
    ) -> R {
        let language = self.settings.interface.language.clone();
        let key_label = |name: &str| name.to_owned();
        let mut effects = Vec::new();
        let shared = shared(
            &self.content,
            &mut self.settings,
            &self.console,
            &self.generation,
            &mut effects,
        );
        let ctx = UiContext {
            theme: &self.ui.theme,
            translations: &self.content.translations,
            language: &language,
            key_label: &key_label,
            offsets: None,
            editing: false,
            pointer: None,
        };
        let def = menu.def(&self.ui.screens);
        let model = menu::model(menu, shared);
        let mut painter = Painter::new(&self.atlas, 1);
        let hits = draw_screen(def, &mut painter, model.as_ref(), &ctx, screen, None);
        read(hits, model.as_ref(), &painter)
    }

    fn form(&mut self) -> CreateForm {
        let mut effects = Vec::new();
        let shared = shared(
            &self.content,
            &mut self.settings,
            &self.console,
            &self.generation,
            &mut effects,
        );
        CreateForm::new(&shared)
    }

    fn press(&mut self, menu: &mut Menu, id: &str) {
        let mut effects = Vec::new();
        let shared = shared(
            &self.content,
            &mut self.settings,
            &self.console,
            &self.generation,
            &mut effects,
        );
        menu::model(menu, shared).activate(id, 0);
    }
}

/// Every element can be reached with the arrows / d-pad from the first one.
fn assert_all_reachable(hits: &[Hit], what: &str) {
    let key = |hit: &Hit| (hit.id.clone(), hit.index);
    let mut seen = BTreeSet::from([key(&hits[0])]);
    let mut todo = vec![hits[0].clone()];
    while let Some(hit) = todo.pop() {
        for direction in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            if let Some(next) = navigate(hits, Some(&hit), direction)
                && seen.insert(key(&next))
            {
                todo.push(next);
            }
        }
    }
    let all: BTreeSet<_> = hits.iter().map(key).collect();
    let missed: Vec<_> = all.difference(&seen).collect();
    assert!(missed.is_empty(), "{what}: unreachable {missed:?}");
}

fn ids(hits: &[Hit]) -> BTreeSet<&str> {
    hits.iter().map(|h| h.id.as_str()).collect()
}

#[test]
fn every_element_of_the_creation_pages_is_reachable() {
    let mut fixture = fixture();
    let mut menu = Menu::CreateWorld(Box::new(fixture.form()));
    let hits = fixture.hits(&mut menu);
    assert!(ids(&hits).is_superset(&BTreeSet::from(["world_type", "customize", "create"])));
    assert_all_reachable(&hits, "main page");
    assert!(ids(&hits).is_superset(&BTreeSet::from(["mode", "commands", "more"])));

    if let Menu::CreateWorld(form) = &mut menu {
        form.page = Page::Options;
    }
    let hits = fixture.hits(&mut menu);
    let options = [
        "hunger",
        "fall_damage",
        "item_lifetime",
        "companion_limit",
        "lore",
        "advancements",
        "done",
    ];
    assert!(ids(&hits).is_superset(&BTreeSet::from(options)));
    assert_all_reachable(&hits, "more options");

    let Menu::CreateWorld(form) = &mut menu else {
        unreachable!()
    };
    form.page = Page::Generation;
    form.editor.cycle_type(1);
    let expected: [&[&str]; 3] = [
        &["world_type", "biome_size", "sea_level", "caves", "ores"],
        &[
            "layers",
            "block",
            "thickness",
            "add",
            "remove",
            "up",
            "down",
        ],
        &["copy", "code_field", "paste", "apply"],
    ];
    for (tab, wanted) in expected.iter().enumerate() {
        if let Menu::CreateWorld(form) = &mut menu {
            form.tab = tab;
        }
        let hits = fixture.hits(&mut menu);
        let found = ids(&hits);
        for id in wanted.iter().chain(&["tabs", "done"]) {
            assert!(found.contains(id), "tab {tab}: no `{id}` in {found:?}");
        }
        assert_all_reachable(&hits, &format!("flat world, tab {tab}"));
    }

    if let Menu::CreateWorld(form) = &mut menu {
        form.editor.cycle_type(1);
        form.tab = 1;
    }
    let hits = fixture.hits(&mut menu);
    assert!(ids(&hits).contains("biomes"));
    assert!(!ids(&hits).contains("layers"));
    assert_all_reachable(&hits, "single biome");
}

/// The captions wider than their button, two pixels kept free on each side.
fn overflowing(hits: Vec<Hit>, model: &dyn ScreenModel, painter: &Painter) -> Vec<String> {
    let buttons = hits.iter().filter(|hit| hit.kind == HitKind::Button);
    buttons
        .filter_map(|hit| Some((hit, model.text(&hit.id)?)))
        .filter(|(hit, text)| painter.text_width(text) + 4 > hit.rect.w)
        .map(|(_, text)| text)
        .collect()
}

#[test]
fn every_value_of_more_options_fits_its_button_at_800_by_480() {
    let mut fixture = fixture();
    let scale = crate::ui::auto_scale(800, 480, 8);
    let screen = Rect::new(0, 0, 800 / scale, 480 / scale);
    let mut all = BTreeSet::new();
    for language in ["fr", "en", "lol"] {
        fixture.settings.interface.language = language.to_owned();
        let mut form = fixture.form();
        form.page = Page::Options;
        let mut menu = Menu::CreateWorld(Box::new(form));
        // No option has more than eight values: every one comes up.
        for _ in 0..8 {
            let wide = fixture.draw(&mut menu, screen, overflowing);
            all.extend(wide);
            for hit in fixture.hits(&mut menu) {
                if hit.id != "done" {
                    fixture.press(&mut menu, &hit.id);
                }
            }
        }
    }
    assert!(all.is_empty(), "{all:#?}");
}

#[test]
fn monsters_and_creatures_are_chosen_at_the_creation() {
    let mut fixture = fixture();
    let mut form = fixture.form();
    form.page = Page::Options;
    assert!(form.world().monsters && form.world().creature_spawning);
    assert_eq!(form.world().wild_danger, 100);
    let mut menu = Menu::CreateWorld(Box::new(form));
    for wanted in [
        (true, 200),
        (false, 100),
        (true, 0),
        (true, 100),
        (true, 200),
    ] {
        fixture.press(&mut menu, "monsters");
        let Menu::CreateWorld(form) = &menu else {
            panic!("still there");
        };
        let world = form.world();
        assert_eq!((world.monsters, world.wild_danger), wanted);
    }
    fixture.press(&mut menu, "monsters");
    fixture.press(&mut menu, "creature_spawning");
    let Menu::CreateWorld(form) = &menu else {
        panic!("still there");
    };
    let world = form.world();
    assert!(!world.monsters && !world.creature_spawning);
    assert!(world.creatures_change_blocks);
}

#[test]
fn options_without_effect_yet_are_not_offered() {
    let mut fixture = fixture();
    let mut form = fixture.form();
    form.page = Page::Options;
    let hits = fixture.hits(&mut Menu::CreateWorld(Box::new(form)));
    for id in ["away_death", "spells", "bestiary"] {
        assert!(!ids(&hits).contains(id), "{id}");
        let rule = strata_protocol::gamerules::GAME_RULES.iter();
        assert!(rule.clone().all(|r| !r.name.ends_with(id)), "{id}");
    }
}

#[test]
fn the_mode_decides_commands_and_hardcore() {
    let mut form = fixture().form();
    assert_eq!(form.mode, GameMode::Survival);
    assert!(!form.commands, "off by default in survival");
    form.hardcore = true;
    form.next_mode();
    assert_eq!(form.mode, GameMode::Creative);
    assert!(form.commands && !form.hardcore);
    form.next_mode();
    assert_eq!(form.mode, GameMode::Adventure);
    assert!(!form.commands);
    form.next_mode();
    assert_eq!(form.mode, GameMode::Survival);
    let world = form.world();
    assert_eq!((world.mode, world.commands), (GameMode::Survival, false));
    assert!(world.advancements, "the progress tree is on by default");
    form.advancements = false;
    assert!(!form.world().advancements);
}

#[test]
fn the_usual_number_of_companions_is_that_of_the_packs() {
    let mut fixture = fixture();
    fixture.content.companions.active = 7;
    for language in ["fr", "en", "lol"] {
        fixture.settings.interface.language = language.to_owned();
        let mut form = fixture.form();
        form.page = Page::Options;
        let mut menu = Menu::CreateWorld(Box::new(form));
        let screen = Rect::new(0, 0, 320, 220);
        let text = fixture.draw(&mut menu, screen, |_, model, _| {
            model.text("companion_limit")
        });
        assert!(text.is_some_and(|text| text.contains("7 (")), "{language}");
    }
}
