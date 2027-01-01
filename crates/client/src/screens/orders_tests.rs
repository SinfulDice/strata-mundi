#![allow(clippy::unwrap_used)]

use super::*;
use crate::companions::lines::party;
use crate::screens::console::ConsoleLog;
use crate::screens::creation::GenerationSources;
use crate::screens::menu::model;
use crate::settings::Settings;
use crate::ui::{HitKind, Painter, UiAssets, UiAtlas, UiContext, draw_screen};
use std::path::Path;
use strata_core::companion::Role;
use strata_core::pack::PackSet;

const SECOND: CompanionKey = CompanionKey::Away(4);

fn one(content: &Content, key: CompanionKey, order: Order, there: Whereabouts) -> CompanionView {
    CompanionView {
        key,
        kind: content
            .entities
            .key(&"strata:wolf".parse().unwrap())
            .unwrap(),
        role: Role::Attacker,
        health: 80,
        order,
        whereabouts: there,
    }
}

fn view(content: &Content) -> CompanionsView {
    let here = |id: u64| CompanionKey::Here(NetEntity(id));
    CompanionsView {
        list: vec![
            one(content, here(1), Order::StandBack, Whereabouts::Here),
            one(content, here(2), Order::Stay, Whereabouts::Here),
            one(content, SECOND, Order::Follow, Whereabouts::PutAway),
            one(
                content,
                CompanionKey::Away(5),
                Order::Follow,
                Whereabouts::Resting,
            ),
        ],
        limit: 3,
    }
}

fn load() -> (Content, UiAssets) {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let mut errors = Vec::new();
    let packs = PackSet::discover(&assets.join("packs"), &mut errors);
    let ui = UiAssets::load(&assets.join("ui"), &packs, &mut errors).unwrap();
    (Content::load(&packs, &PackSet::default()).0, ui)
}

fn with_model<R>(
    (content, language): (&Content, &str),
    state: OrdersState,
    read: impl FnOnce(&mut dyn ScreenModel) -> R,
) -> (R, Vec<Effect>) {
    let mut settings = Settings::default();
    settings.interface.language = language.to_owned();
    let (mut effects, console) = (Vec::new(), ConsoleLog::default());
    let generation = GenerationSources::default();
    let mut wardrobe = crate::skins::Wardrobe::new(Default::default());
    let shared = Shared {
        content,
        settings: &mut settings,
        worlds: &[],
        icons: &[],
        inventory: None,
        container: None,
        crafting: None,
        levels: None,
        focus: None,
        key_labels: &|_| Default::default(),
        newer_version: None,
        console: &console,
        packs: &[],
        generation: &generation,
        statistics: None,
        knowledge: None,
        bears: &[],
        places: Default::default(),
        progress: None,
        wardrobe: &mut wardrobe,
        effects: &mut effects,
    };
    let mut menu = Menu::Orders(state);
    let mut orders = model(&mut menu, shared);
    let answer = read(orders.as_mut());
    drop(orders);
    (answer, effects)
}

#[test]
fn one_points_at_the_orders_clockwise_from_the_top() {
    let ways = [
        (0.0, 1.0),
        (1.0, 0.4),
        (1.0, -0.4),
        (0.0, -1.0),
        (-1.0, -0.4),
        (-1.0, 0.4),
    ];
    for (sector, (x, y)) in ways.into_iter().enumerate() {
        assert_eq!(sector_of(Vec2::new(x, y)), sector, "{x} {y}");
    }
}

#[test]
fn it_speaks_to_all_then_to_each_and_forgets_who_left() {
    let (content, _) = load();
    let target = NetEntity(9);
    let kind = content.entities.key(&"strata:zombie".parse().unwrap());
    let mut state = OrdersState::new(view(&content), kind.map(|kind| (target, kind)));
    let to_all = CompanionRequest::Order {
        whom: None,
        order: Order::Attack,
        target: Some(target),
    };
    assert_eq!(state.request(1), Some(to_all));
    assert_eq!(state.request(5), Some(CompanionRequest::Whistle));
    state.turn(1);
    let first = CompanionKey::Here(NetEntity(1));
    assert_eq!(state.request(5), Some(CompanionRequest::PutAway(first)));
    state.turn(2);
    assert_eq!(state.request(5), Some(CompanionRequest::Call(SECOND)));
    let mut fewer = view(&content);
    fewer.list.retain(|one| one.key != SECOND);
    state.follow(&fewer);
    assert_eq!(state.whom, None);
    state.turn(-1);
    assert_eq!(state.whom, Some(CompanionKey::Away(5)));
    state.turn(1);
    assert_eq!(state.whom, None, "round again");
}

#[test]
fn choosing_an_order_asks_the_server_and_closes_the_wheel() {
    let (content, _) = load();
    let state = OrdersState::new(view(&content), None);
    let (_, effects) = with_model((&content, "fr"), state, |m| m.activate("defend", 0));
    let asked = CompanionRequest::Order {
        whom: None,
        order: Order::Defend,
        target: None,
    };
    assert!(matches!(
        &effects[..],
        [Effect::Action(UiAction::Companions(request)), Effect::Pop] if *request == asked
    ));
    let state = OrdersState::new(view(&content), None);
    let (_, effects) = with_model((&content, "fr"), state, |m| m.activate("next", 0));
    assert!(effects.is_empty(), "still open");
}

#[test]
fn the_wheel_and_the_hud_fit_at_800_by_480() {
    let (content, ui) = load();
    let atlas = UiAtlas::build(&content, ui.font.font(1));
    let screen = Rect::new(0, 0, 400, 240);
    for language in ["fr", "en", "lol"] {
        for turns in 0..5 {
            let mut state = OrdersState::new(view(&content), None);
            state.turn(turns);
            let ctx = UiContext {
                theme: &ui.theme,
                translations: &content.translations,
                language,
                key_label: &|name| name.to_owned(),
                offsets: None,
                editing: false,
                pointer: None,
            };
            with_model((&content, language), state, |model| {
                let mut painter = Painter::new(&atlas, 1);
                let hits = draw_screen(&ui.screens.orders, &mut painter, model, &ctx, screen, None);
                assert_eq!(hits.len(), SECTORS.len() + 2);
                for hit in hits.iter().filter(|hit| hit.kind == HitKind::Button) {
                    let fixed = content
                        .translations
                        .text(language, &format!("order-{}", hit.id));
                    let text = match hit.id.as_str() {
                        "previous" | "next" => continue,
                        "home" => model.text("home").unwrap(),
                        _ => fixed,
                    };
                    assert!(painter.text_width(&text) + 4 <= hit.rect.w, "{text}");
                }
                for (id, room) in [("whom", 146), ("detail", 176), ("help", 392)] {
                    let text = model.text(id).unwrap();
                    let text = crate::ui::rich::plain(&text, |_| "[DEL]".to_owned());
                    assert!(painter.text_width(&text) <= room, "{text}");
                }
            });
        }
        let painter = Painter::new(&atlas, 1);
        let rows = party(&view(&content), &content, language);
        assert_eq!(rows.len(), 1, "only who goes along");
        assert_eq!((rows[0].health, rows[0].dim), (0.8, false));
        assert!(painter.text_width(&rows[0].text) <= 150, "{}", rows[0].text);
    }
}

#[test]
fn all_it_says_is_translated_and_drawn_by_the_pixel_font() {
    let (content, ui) = load();
    let mut keys: Vec<String> = [
        "orders-all",
        "orders-detail",
        "orders-target",
        "orders-call",
        "orders-call-all",
        "orders-put-away",
        "orders-help-keys",
        "orders-help-pad",
        "companion-line",
        "companion-numbered",
        "companion-sample",
        "companion-new",
        "companion-none-yet",
        "companion-waits",
        "companion-limit",
        "companion-nobody",
        "companion-all-here",
        "companion-no-fighter",
        "companion-no-target",
        "companion-spares",
        "companion-fighting",
        "companion-no-whistle",
        "companion-rests",
        "companion-beaten",
        "companion-back",
    ]
    .map(str::to_owned)
    .into();
    keys.extend(Role::ALL.map(|role| format!("role-{}", role.name())));
    for order in Order::ALL {
        keys.push(format!("order-{}", order.name()));
        for there in [
            Whereabouts::Here,
            Whereabouts::Coming,
            Whereabouts::PutAway,
            Whereabouts::Resting,
        ] {
            keys.push(lines::doing(&one(&content, SECOND, order, there)));
        }
    }
    let font = ui.font.font(1);
    let mut wide = Vec::new();
    let missing = font.glyph('\u{E123}');
    for language in ["fr", "en", "lol"] {
        for key in &keys {
            let args = [
                "species", "name", "number", "doing", "role", "health", "limit", "count",
            ];
            let said = |arg| {
                if arg == "species" {
                    "BIG BAD DOGGO"
                } else {
                    "8"
                }
            };
            let args = args.map(|arg| (arg, said(arg).to_owned()));
            let text = content.translations.text_with(language, key, &args);
            assert_ne!(&text, key, "{language}");
            // A key cap is about this wide.
            let text = crate::ui::rich::plain(&text, |_| "[DEL]".to_owned());
            let drawn = |ch: char| font.glyph(ch) != missing || "\u{2068}\u{2069}".contains(ch);
            assert!(text.chars().all(drawn), "{language}: {text}");
            let width = font.width(&text);
            if width > 392 {
                wide.push(format!("{language}, {width}: {text}"));
            }
        }
    }
    assert!(wide.is_empty(), "{wide:#?}");
}
