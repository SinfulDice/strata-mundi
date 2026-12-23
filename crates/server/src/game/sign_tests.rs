//! Signs: only the sign the server opened is written, only with clean and short text.

use super::family_tests::lay;
use super::tests::{World, block, wait, world};
use super::*;
use strata_core::content::Face;
use strata_core::raycast::RayHit;
use strata_core::sign_text::{SIGN_LINE_LENGTH, SignText};
use strata_protocol::BlockDisplay;

const GROUND: BlockPos = BlockPos { x: 11, y: 63, z: 8 };
const SIGN: BlockPos = BlockPos { x: 11, y: 64, z: 8 };

fn with_sign() -> World {
    let mut w = world();
    lay(&mut w, RayHit::middle(GROUND, Face::Up), "strata:oak_sign");
    let opened = |m: &ServerMessage| matches!(m, ServerMessage::SignOpened { pos: SIGN, .. });
    assert!(
        w.game.take_messages().iter().any(opened),
        "written when placed"
    );
    w
}

fn text(first: &str) -> SignText {
    SignText([first, "", "", ""].map(String::from))
}

fn write(w: &mut World, line: &str) {
    w.game.write_sign(&w.loader, SIGN, &text(line));
}

fn read(w: &World) -> Option<SignText> {
    SignText::read_from(&w.game.block_entities.get(&SIGN)?.data)
}

fn open(w: &mut World) {
    wait(w, 3);
    w.game.use_block(&mut w.loader, SIGN, [8; 3]);
}

#[test]
fn a_sign_is_written_then_written_again() {
    let mut w = with_sign();
    write(&mut w, "Auberge");
    assert_eq!(read(&w), Some(text("Auberge")));
    let shown = ServerMessage::BlockShows {
        pos: SIGN,
        display: Some(BlockDisplay::Sign(text("Auberge"))),
    };
    assert!(w.game.take_messages().contains(&shown));
    write(&mut w, "trop tard");
    assert_eq!(read(&w), Some(text("Auberge")), "not opened again");
    open(&mut w);
    write(&mut w, "Taverne");
    assert_eq!(read(&w), Some(text("Taverne")));
    open(&mut w);
    write(&mut w, "  ");
    assert_eq!(read(&w), None, "rubbed out");
}

#[test]
fn hostile_text_is_bounded() {
    let mut w = with_sign();
    write(&mut w, &"\u{202E}<key:jump>{ $x }\n".repeat(1000));
    let kept = read(&w).unwrap();
    assert_eq!(kept.0[0].chars().count(), SIGN_LINE_LENGTH);
    assert!(kept.0[0].starts_with("<key:jump>{ $x }"));
}

#[test]
fn only_an_opened_sign_within_reach_is_written() {
    let mut w = with_sign();
    let other = BlockPos::new(9, 64, 9);
    w.game.write_sign(&w.loader, other, &text("ici"));
    assert!(w.game.block_entities.is_empty());
    let mut w = with_sign();
    w.game.ecs.bodies.get_mut(w.game.player).unwrap().position.x = 1.5;
    write(&mut w, "loin");
    assert_eq!(read(&w), None);
    let mut w = with_sign();
    w.game
        .set_block(&mut w.loader, SIGN, BlockId::AIR, &mut Vec::new());
    write(&mut w, "parti");
    assert!(w.game.block_entities.is_empty());
}

#[test]
fn adventurers_read_the_signs_of_a_map_without_writing() {
    let mut w = with_sign();
    write(&mut w, "Bienvenue");
    w.game.set_mode(GameMode::Adventure);
    w.game.take_messages();
    open(&mut w);
    write(&mut w, "graffiti");
    assert_eq!(read(&w), Some(text("Bienvenue")));
}

#[test]
fn a_mode_changed_while_writing_is_looked_at_again() {
    let mut w = with_sign();
    write(&mut w, "Bienvenue");
    open(&mut w);
    w.game.set_mode(GameMode::Adventure);
    write(&mut w, "graffiti");
    assert_eq!(read(&w), Some(text("Bienvenue")));

    let mut w = with_sign();
    w.game.set_mode(GameMode::Adventure);
    write(&mut w, "le mien");
    assert_eq!(read(&w), Some(text("le mien")), "just put down");
}

#[test]
fn a_broken_sign_forgets_its_text() {
    let mut w = with_sign();
    write(&mut w, "Auberge");
    w.game.take_messages();
    let floor = BlockId::AIR;
    w.game
        .set_block(&mut w.loader, GROUND, floor, &mut Vec::new());
    assert!(w.game.block_entities.is_empty());
    let forgotten = ServerMessage::BlockShows {
        pos: SIGN,
        display: None,
    };
    assert!(w.game.take_messages().contains(&forgotten));
}

#[test]
fn a_column_comes_with_its_signs() {
    let mut w = with_sign();
    write(&mut w, "Auberge");
    let shown = w.game.column_displays(&w.loader, SIGN.column());
    assert_eq!(shown.len(), 1);
    let elsewhere = strata_core::coords::ColumnPos { x: 5, z: 5 };
    assert!(w.game.column_displays(&w.loader, elsewhere).is_empty());
    assert_ne!(
        w.loader.block(SIGN),
        Some(block(&w.content, "strata:stone"))
    );
}
