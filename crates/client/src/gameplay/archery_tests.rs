use super::super::seen::tests::game;
use super::*;
use crate::input::{Binding, Bindings};
use strata_core::inventory::ItemStack;
use strata_protocol::{ClientMessage, local_pair};
use winit::event::MouseButton;

const DT: f32 = 0.1;
const USE: Binding = Binding::Mouse(MouseButton::Right);
const ATTACK: Binding = Binding::Mouse(MouseButton::Left);
const HELD: &[Binding] = &[USE];

/// Runs one image per step, with the buttons held in it; the actions sent.
fn play(game: &mut Gameplay, steps: &[&[Binding]]) -> Vec<WorldAction> {
    let mut input = InputState::new(Bindings::default());
    let (client, server) = local_pair();
    for held in steps {
        for button in [USE, ATTACK] {
            input.set_binding(button, held.contains(&button));
        }
        game.update(DT, &input, &client);
        input.end_frame();
    }
    let mut actions = Vec::new();
    while let Ok(Some(message)) = server.try_recv() {
        if let ClientMessage::Action { action, .. } = message {
            actions.push(action);
        }
    }
    actions
}

/// In creative, looking up, a bow in hand.
fn archer() -> Gameplay {
    let mut game = game();
    game.mode = GameMode::Creative;
    game.camera.pitch = 1.2;
    let content = std::sync::Arc::clone(&game.info.content);
    let bow = content.items.key(&"strata:bow".parse().unwrap()).unwrap();
    let mut inventory = game.inventory.inventory().clone();
    inventory.slots.slots[0] = Some(ItemStack::new(bow, 1, &content.items));
    game.inventory.receive(inventory);
    game
}

#[test]
fn held_it_is_drawn_and_let_go_it_shoots() {
    let mut game = archer();
    let content = std::sync::Arc::clone(&game.info.content);
    let sent = play(&mut game, &[HELD; 6]);
    assert!(matches!(sent[..], [WorldAction::StartUse { slot: 0, .. }]));
    let half = game.tension(&content).unwrap();
    assert!((0.3..0.7).contains(&half), "{half}");
    assert!(game.draw_pace() < 0.5);
    let sent = play(&mut game, &[&[]]);
    assert!(matches!(sent[..], [WorldAction::StopUse]));
    assert_eq!((game.tension(&content), game.draw_pace()), (None, 1.0));
}

#[test]
fn the_attack_button_lowers_it_and_strikes_nothing() {
    let mut game = archer();
    let both: &[Binding] = &[USE, ATTACK];
    let sent = play(&mut game, &[&[USE], &[USE], both, both, both, &[]]);
    let [WorldAction::StartUse { .. }, WorldAction::CancelUse] = sent[..] else {
        panic!("{sent:?}");
    };
}

#[test]
fn another_slot_lowers_it() {
    let mut game = archer();
    play(&mut game, &[HELD; 6]);
    game.inventory.select(4);
    let sent = play(&mut game, &[&[USE]]);
    assert!(sent.contains(&WorldAction::CancelUse), "{sent:?}");
    assert!(!sent.contains(&WorldAction::StopUse));
}

#[test]
fn a_screen_lowers_it() {
    let mut game = archer();
    play(&mut game, &[HELD; 6]);
    let (client, server) = local_pair();
    game.cancel_tasks(&client);
    let sent = server.try_recv().unwrap();
    let lowered = matches!(
        sent,
        Some(ClientMessage::Action {
            action: WorldAction::CancelUse,
            ..
        })
    );
    assert!(lowered, "{sent:?}");
    assert!(play(&mut game, &[&[]]).is_empty());
}

#[test]
fn without_arrows_nothing_is_drawn() {
    let mut game = archer();
    game.mode = GameMode::Survival;
    assert!(play(&mut game, &[&[USE], &[]]).is_empty());
    let content = std::sync::Arc::clone(&game.info.content);
    let arrow = content.items.key(&"strata:arrow".parse().unwrap()).unwrap();
    let mut inventory = game.inventory.inventory().clone();
    inventory.slots.slots[20] = Some(ItemStack::new(arrow, 1, &content.items));
    game.inventory.receive(inventory);
    assert_eq!(play(&mut game, &[&[USE], &[]]).len(), 2);
}
