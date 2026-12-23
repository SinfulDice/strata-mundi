#![allow(clippy::unwrap_used)]

use super::*;
use crate::process::Kind;

const ORE: ItemId = ItemId(1);
const COAL: ItemId = ItemId(2);
const INGOT: ItemId = ItemId(3);
const BLOCK: ItemId = ItemId(4);
const BUCKET: ItemId = ItemId(5);
const FULL_BUCKET: ItemId = ItemId(6);
const MUD: ItemId = ItemId(7);

fn made(inputs: &[(ItemId, f64)], result: ItemId, count: f64, furnace: f64) -> Process {
    Process {
        id: format!("test:{}", result.0),
        kind: Kind::Craft,
        bench: None,
        stations: Vec::new(),
        inputs: inputs.iter().map(|&(i, n)| (vec![i], n)).collect(),
        result,
        count,
        hand: 1.0,
        furnace,
    }
}

fn economy(processes: Vec<Process>) -> Economy {
    Economy {
        processes,
        gathered: [(ORE, 10.0), (COAL, 8.0)].into(),
        fuels: [(COAL, 80.0)].into(),
        remainders: [(FULL_BUCKET, BUCKET)].into(),
        furnace_wait: 0.25,
    }
}

#[test]
fn ingots_and_their_blocks_do_not_go_round_in_circles() {
    let costs = Costs::new(economy(vec![
        made(&[(BLOCK, 1.0)], INGOT, 9.0, 0.0),
        made(&[(INGOT, 9.0)], BLOCK, 1.0, 0.0),
        made(&[(ORE, 1.0)], INGOT, 1.0, 10.0),
    ]))
    .unwrap();
    let block = costs.bill(BLOCK).unwrap();
    assert!((block.raws[&ORE] - 9.0).abs() < 1e-9);
    assert!((block.raws[&COAL] - 9.0 * 10.0 / 80.0).abs() < 1e-9);
    assert!((block.furnace - 90.0).abs() < 1e-9);
    assert_eq!(costs.origin(INGOT), Some(Origin::Made(2)));
}

#[test]
fn what_an_ingredient_leaves_is_not_paid() {
    let costs = Costs::new(economy(vec![
        made(&[(ORE, 3.0)], BUCKET, 1.0, 0.0),
        made(&[(BUCKET, 1.0)], FULL_BUCKET, 1.0, 0.0),
        made(&[(FULL_BUCKET, 1.0), (COAL, 1.0)], MUD, 1.0, 0.0),
    ]))
    .unwrap();
    let mud = costs.bill(MUD).unwrap();
    assert_eq!(mud.raws, [(COAL, 1.0)].into());
    assert!((mud.hand - 2.0).abs() < 1e-9, "filling and mixing");
}

#[test]
fn a_loop_that_gives_items_away_is_refused() {
    let doubling = Costs::new(economy(vec![
        made(&[(ORE, 1.0)], INGOT, 1.0, 0.0),
        made(&[(INGOT, 1.0)], BLOCK, 1.0, 0.0),
        made(&[(BLOCK, 1.0)], INGOT, 2.0, 0.0),
    ]));
    assert!(doubling.is_err());
}

#[test]
fn an_item_without_a_source_has_no_cost() {
    let costs = Costs::new(economy(vec![made(&[(MUD, 1.0)], BLOCK, 1.0, 0.0)])).unwrap();
    assert!(costs.bill(BLOCK).is_none());
    assert!(costs.process_cost(0).is_none());
}
