#![allow(clippy::unwrap_used)]

use super::*;
use crate::input::Action;
use crate::inventory::ClientInventory;
use crate::screens::console::ConsoleLog;
use crate::screens::creation::GenerationSources;
use crate::settings::Settings;
use crate::settings::SkinChoice;
use crate::ui::{Direction, Hit, HitKind, Painter, UiAssets, UiContext, draw_screen, navigate};
use std::collections::HashSet;
use std::path::Path;
use strata_core::content::{SkinDesign, SkinPartKind};
use strata_core::lang::Translations;
use strata_core::pack::PackSet;

struct Fixture {
    content: Content,
    ui: UiAssets,
    atlas: UiAtlas,
    settings: Settings,
    wardrobe: Wardrobe,
    menu: Menu,
    inventory: ClientInventory,
    effects: Vec<Effect>,
    console: ConsoleLog,
    generation: GenerationSources,
}

fn no_labels(_: Action) -> (String, String) {
    Default::default()
}

fn fixture(tab: SkinTab) -> Fixture {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut errors = Vec::new();
    let packs = PackSet::discover(&assets.join("packs"), &mut errors);
    let ui = UiAssets::load(&assets.join("ui"), &packs, &mut errors).unwrap();
    let (content, _) = Content::load(&packs, &PackSet::default());
    let settings = Settings::default();
    Fixture {
        atlas: UiAtlas::build(&content, ui.font.font(1)),
        menu: Menu::Skin(SkinState::new(tab, &settings)),
        wardrobe: Wardrobe::new("/nowhere/at/all".into()),
        effects: Vec::new(),
        inventory: Default::default(),
        console: Default::default(),
        generation: Default::default(),
        content,
        ui,
        settings,
    }
}

impl Fixture {
    fn with_model<R>(&mut self, f: impl FnOnce(&mut dyn ScreenModel) -> R) -> R {
        f(self.model().0.as_mut())
    }

    fn model(&mut self) -> (Box<dyn ScreenModel + '_>, &UiAssets, &UiAtlas) {
        let shared = Shared {
            content: &self.content,
            settings: &mut self.settings,
            worlds: &[],
            icons: &[],
            inventory: Some(&mut self.inventory),
            container: None,
            crafting: None,
            levels: None,
            focus: None,
            key_labels: &no_labels,
            newer_version: None,
            console: &self.console,
            packs: &[],
            generation: &self.generation,
            statistics: None,
            knowledge: None,
            bears: &[],
            places: Default::default(),
            progress: None,
            wardrobe: &mut self.wardrobe,
            effects: &mut self.effects,
        };
        let model = super::super::menu::model(&mut self.menu, shared);
        (model, &self.ui, &self.atlas)
    }

    fn hits(&mut self, screen: Rect) -> Vec<Hit> {
        let translations = Translations::default();
        let (model, ui, atlas) = self.model();
        let ctx = UiContext {
            theme: &ui.theme,
            translations: &translations,
            language: "fr",
            key_label: &|name| name.to_owned(),
            offsets: None,
            editing: false,
            pointer: None,
        };
        let mut painter = Painter::new(atlas, 1);
        let def = &ui.screens.skin;
        draw_screen(def, &mut painter, model.as_ref(), &ctx, screen, None)
    }

    fn state(&self) -> &SkinState {
        match &self.menu {
            Menu::Skin(state) => state,
            _ => unreachable!(),
        }
    }
}

/// The smallest interface, and that of 800 × 480.
const SCREENS: [Rect; 2] = [
    Rect {
        x: 0,
        y: 0,
        w: 320,
        h: 220,
    },
    Rect {
        x: 0,
        y: 0,
        w: 400,
        h: 240,
    },
];

#[test]
fn every_control_is_in_the_screen_and_reached_by_the_arrows() {
    for tab in [SkinTab::Choose, SkinTab::Editor] {
        let mut game = fixture(tab);
        game.wardrobe.files = (0..9).map(|n| format!("{n}.png")).collect();
        for screen in SCREENS {
            let hits = game.hits(screen);
            assert!(hits.len() > 10, "{}", hits.len());
            for (index, hit) in hits.iter().enumerate() {
                let r = hit.rect;
                assert!(screen.contains(r.x, r.y), "{hit:?}");
                let end = (r.x + r.w as i32 - 1, r.y + r.h as i32 - 1);
                assert!(screen.contains(end.0, end.1), "{hit:?}");
                for other in &hits[..index] {
                    let o = other.rect;
                    let apart = r.x >= o.x + o.w as i32
                        || o.x >= r.x + r.w as i32
                        || r.y >= o.y + o.h as i32
                        || o.y >= r.y + r.h as i32;
                    assert!(apart, "{hit:?} over {other:?}");
                }
            }
            let mut reached: HashSet<usize> = [0].into();
            let mut todo = vec![0];
            while let Some(at) = todo.pop() {
                let value = matches!(hits[at].kind, HitKind::Slider | HitKind::Option);
                let ways = [
                    Direction::Up,
                    Direction::Down,
                    Direction::Left,
                    Direction::Right,
                ];
                // On a value, left and right change it.
                for way in &ways[..if value { 2 } else { 4 }] {
                    let next = navigate(&hits, Some(&hits[at]), *way);
                    let next = next.and_then(|hit| hits.iter().position(|h| *h == hit));
                    todo.extend(next.filter(|next| reached.insert(*next)));
                }
            }
            let missed: Vec<_> = (0..hits.len())
                .filter(|index| !reached.contains(index))
                .map(|index| &hits[index].id)
                .collect();
            assert!(missed.is_empty(), "{tab:?}: {missed:?}");
        }
    }
}

#[test]
fn the_editor_changes_parts_and_colours_and_wears_them() {
    let mut game = fixture(SkinTab::Editor);
    game.with_model(|m| m.adjust("parts", 0, -1, None));
    let skin = &game.settings.skin;
    assert_eq!(skin.worn, SkinChoice::Made);
    let hair = skin.design.parts[&SkinPartKind::Hair].clone();
    assert_eq!(
        hair.name(),
        "shaved",
        "backwards from the first is the last"
    );
    assert!(matches!(game.effects[..], [Effect::SettingsChanged]));
    game.with_model(|m| m.adjust("area", 0, 1, None));
    game.with_model(|m| m.activate("swatches", 4));
    let eyes = "strata:eyes".parse().unwrap();
    let area = &game.content.skin_maker.all_areas()[1];
    assert_eq!(area.id, eyes);
    let color = game.settings.skin.design.colors[&eyes].0;
    assert_eq!(color, area.swatches[4]);
    assert_eq!(game.with_model(|m| m.selected("swatches")), Some(4));
    // Through grey and back, the hue is not lost.
    let hue = game.with_model(|m| m.slider("hue")).unwrap().0;
    game.with_model(|m| m.adjust("saturation", 0, 0, Some(0.0)));
    game.with_model(|m| m.adjust("saturation", 0, 0, Some(0.8)));
    assert_eq!(game.with_model(|m| m.slider("hue")).unwrap().0, hue);
    game.with_model(|m| m.activate("random", 0));
    assert_eq!(game.settings.skin.design.parts.len(), 4);
    game.with_model(|m| m.activate("reset", 0));
    assert_eq!(game.settings.skin.design, SkinDesign::default());
}

#[test]
fn a_refused_picture_leaves_the_look_and_says_why() {
    let mut game = fixture(SkinTab::Choose);
    game.wardrobe.files = vec!["gone.png".into()];
    game.with_model(|m| m.activate("skins", 1));
    assert_eq!(game.settings.skin.worn, SkinChoice::Made);
    game.with_model(|m| m.activate("skins", 2));
    assert_eq!(game.settings.skin.worn, SkinChoice::Made);
    let problem = game.with_model(|m| m.text("problem")).unwrap();
    assert!(problem.contains("gone.png"), "{problem}");
    assert_eq!(game.with_model(|m| m.text("message")), None);
    let rows = game.with_model(|m| m.option_rows("skins"));
    let language = &game.settings.interface.language;
    let refused = (game.content.translations).text(language, "ui-skin-refused");
    assert_eq!(rows.last().unwrap().value, refused);
}

#[test]
fn every_message_fits_beside_the_back_button_in_each_language() {
    use crate::skins::{SkinError, SkinNote};
    let mut game = fixture(SkinTab::Choose);
    let name = || "my-little-traveller.png".to_owned();
    let refused = |error| Some(SkinNote::Refused(name(), error));
    let notes = [
        None,
        refused(SkinError::Unreadable),
        refused(SkinError::TooHeavy),
        refused(SkinError::NotPng),
        refused(SkinError::Broken),
        refused(SkinError::Size((1024, 1024))),
        refused(SkinError::Hole((48, 48))),
        Some(SkinNote::Exported(name())),
        Some(SkinNote::Template(
            "template-2.png".into(),
            "guide/guide.png".into(),
        )),
        Some(SkinNote::NotWritten),
        Some(SkinNote::NotOpened),
        Some(SkinNote::Opened),
        Some(SkinNote::Incomplete),
    ];
    assert!(!SkinNote::Opened.is_bad() && SkinNote::NotOpened.is_bad());
    for language in strata_core::lang::LANGUAGES {
        game.settings.interface.language = language.to_owned();
        for note in &notes {
            game.wardrobe.note = note.clone();
            let texts = game.with_model(|m| [m.text("message"), m.text("problem")]);
            let text = texts.into_iter().flatten().next().unwrap();
            // Three lines of 226 pixels, some lost at the end of the first two.
            let width = game.atlas.font.width(&text);
            assert!(width <= 3 * 226 - 90, "{language}: {width} for {text}");
        }
    }
}

#[test]
fn the_portrait_turns_until_it_is_turned_by_hand() {
    let mut game = fixture(SkinTab::Editor);
    let yaw = game.state().yaw();
    if let Menu::Skin(state) = &mut game.menu {
        state.advance(1.0);
    }
    assert_ne!(game.state().yaw(), yaw);
    game.with_model(|m| m.adjust("turn", 0, 0, Some(0.5)));
    let turned = game.state().yaw();
    if let Menu::Skin(state) = &mut game.menu {
        state.advance(1.0);
    }
    assert_eq!(game.state().yaw(), turned);
    assert!((turned - 180.0).abs() <= TURN_STEP);
}

#[test]
fn the_names_of_parts_and_colours_fit_between_their_arrows() {
    let game = fixture(SkinTab::Editor);
    let maker = &game.content.skin_maker;
    let mut names: Vec<String> = SkinPartKind::ALL
        .into_iter()
        .flat_map(|kind| maker.parts(kind))
        .map(|part| part.id.translation_key("skin-part"))
        .collect();
    let areas = maker.all_areas().iter();
    names.extend(areas.map(|area| area.id.translation_key("skin-color")));
    for language in strata_core::lang::LANGUAGES {
        for key in &names {
            let text = game.content.translations.text(language, key);
            let width = game.atlas.font.width(&text);
            assert!(width <= 56, "{language}: {width} for {text}");
        }
    }
}

#[test]
fn a_list_that_shrinks_while_scrolled_stays_in_reach() {
    let mut game = fixture(SkinTab::Choose);
    game.wardrobe.files = (0..40).map(|n| format!("{n}.png")).collect();
    game.with_model(|m| m.scroll("skins", 100));
    let last = game.with_model(|m| m.option_rows("skins").pop());
    assert_eq!(last.unwrap().label, "39.png");
    assert_eq!(game.with_model(|m| m.scroll_position("skins")), Some(35));
    game.wardrobe.files = vec!["only.png".into()];
    let rows = game.with_model(|m| m.option_rows("skins"));
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[2].label, "only.png");
    assert_eq!(game.with_model(|m| m.scroll_position("skins")), Some(0));
    game.with_model(|m| m.activate("skins", 1));
    assert_eq!(game.settings.skin.worn, SkinChoice::Made);
    game.wardrobe.files = (0..40).map(|n| format!("{n}.png")).collect();
    game.with_model(|m| m.scroll("skins", -1));
    assert_eq!(game.with_model(|m| m.scroll_position("skins")), Some(34));
}

#[test]
fn the_portrait_is_dressed_or_not() {
    let mut game = fixture(SkinTab::Choose);
    assert!(game.with_model(|m| m.shown("dressing")));
    let text = |game: &mut Fixture| game.with_model(|m| m.text("dressed")).unwrap();
    let before = text(&mut game);
    game.with_model(|m| m.activate("dressed", 0));
    assert_ne!(text(&mut game), before);
    assert!(matches!(&game.menu, Menu::Skin(state) if !state.dressed));
}
