use super::{BlockInfo, Interaction};
use crate::camera::Camera;
use crate::input::{Action, Binding, Bindings, InputState};
use crate::inventory::ClientInventory;
use crate::world::ClientWorld;
use glam::DVec3;
use std::path::Path;
use std::sync::Arc;
use strata_core::chunk::{BiomeId, BiomeMap, Column};
use strata_core::content::{BlockId, Content};
use strata_core::coords::ColumnPos;
use strata_core::pack::PackSet;
use strata_protocol::{EntityState, NetEntity, WorldAction};
use winit::keyboard::KeyCode;

fn info() -> BlockInfo {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, _) = Content::load(&packs, &PackSet::default());
    BlockInfo::new(Arc::new(content))
}

fn usable(info: &BlockInfo, id: &str) -> bool {
    let block = info.content.blocks.key(&id.parse().unwrap()).unwrap();
    info.is_usable(block)
}

#[test]
fn a_book_gives_way_to_beds_tents_and_containers() {
    let info = info();
    for id in [
        "strata:chest",
        "strata:red_bed",
        "strata:red_bed_head",
        "strata:tent",
        "strata:sleeping_bag",
        "strata:oak_door",
        "strata:fir_trapdoor",
        "strata:oak_fence_gate",
        "strata:oak_sign",
        "strata:oak_chair",
        "strata:oak_shelf",
        "strata:flower_pot",
    ] {
        assert!(usable(&info, id), "{id}");
    }
    for id in ["strata:stone", "strata:oak_fence", "strata:oak_table"] {
        assert!(!usable(&info, id), "{id}");
    }
}

/// Presses use on a door, holds on once it is open and stone shows behind it, then
/// presses again.
fn hold_after_a_door(
    bindings: Bindings,
    binding: Binding,
) -> (Option<WorldAction>, bool, Option<WorldAction>) {
    let info = info();
    let block = |id: &str| info.content.blocks.key(&id.parse().unwrap()).unwrap();
    let mut world = ClientWorld::default();
    let pos = ColumnPos { x: 0, z: 0 };
    let mut column = Column::empty(pos);
    column.set(8, 65, 6, block("strata:oak_trapdoor"));
    column.set(8, 65, 5, block("strata:stone"));
    world.insert(column, BiomeMap::uniform(BiomeId(0)));
    let mut hotbar = ClientInventory::default();
    hotbar.creative = true;
    let stone = info.item_of(block("strata:stone"));
    hotbar.set(hotbar.selected_index(), stone, &info.content.items);
    let camera = Camera::new(DVec3::new(8.5, 65.1, 8.5), 0.0, 0.0, 70.0);
    let mut input = InputState::new(bindings);
    let mut play = Interaction::default();
    let mut frame = |input: &mut InputState, world: &ClientWorld| {
        let action = play.update(0.1, &camera, world, &info, input, &mut hotbar);
        input.end_frame();
        action
    };
    input.set_binding(binding, true);
    let opened = frame(&mut input, &world);
    world.set_block(8, 65, 6, BlockId::AIR);
    let quiet = (0..20).all(|_| frame(&mut input, &world).is_none());
    input.set_binding(binding, false);
    frame(&mut input, &world);
    input.set_binding(binding, true);
    (opened, quiet, frame(&mut input, &world))
}

#[test]
fn a_press_that_opened_something_does_nothing_more_until_let_go() {
    let mut bindings = Bindings::default();
    bindings.rebind(Action::Use, Binding::Key(KeyCode::KeyF));
    let keyboard = bindings.bindings_for(Action::Use);
    let usual = Bindings::default();
    let uses: Vec<Binding> = usual.bindings_for(Action::Use).chain(keyboard).collect();
    assert!(uses.iter().any(|b| matches!(b, Binding::Pad(_))));
    assert!(uses.iter().any(|b| matches!(b, Binding::Mouse(_))));
    assert!(uses.iter().any(|b| matches!(b, Binding::Key(_))));
    for binding in uses {
        let set = match binding {
            Binding::Key(_) => bindings.clone(),
            _ => usual.clone(),
        };
        let (opened, quiet, after) = hold_after_a_door(set, binding);
        assert!(matches!(opened, Some(WorldAction::UseBlock { .. })));
        assert!(quiet, "{binding:?} went on after the door");
        assert!(matches!(after, Some(WorldAction::Place { .. })));
    }
}

/// No item has this name.
const NOTHING: &str = "test:nothing";

/// What using `held` on a creature two blocks ahead sends, with a key or a button.
fn tended(
    info: &BlockInfo,
    (species, hungry, tame): (&str, bool, bool),
    held: &str,
    binding: Binding,
) -> Option<WorldAction> {
    let content = &info.content;
    let kind = content.entities.key(&species.parse().unwrap()).unwrap();
    let mut world = ClientWorld::default();
    let mut state = EntityState::new(NetEntity(7), kind, [8.5, 64.0, 6.5], 0.0);
    (state.looks.hungry, state.looks.tame) = (hungry, tame);
    world.entities.spawn_from(state, content);
    let mut hotbar = ClientInventory::default();
    hotbar.creative = true;
    let item = content.items.key(&held.parse().unwrap());
    assert!(item.is_some() || held == NOTHING, "{held}");
    hotbar.set(hotbar.selected_index(), item, &content.items);
    let camera = Camera::new(DVec3::new(8.5, 64.8, 8.5), 0.0, 0.0, 70.0);
    let mut input = InputState::new(Bindings::default());
    input.set_binding(binding, true);
    Interaction::default().update(0.1, &camera, &world, info, &input, &mut hotbar)
}

#[test]
fn a_creature_is_tended_only_with_what_concerns_it() {
    let info = info();
    let uses: Vec<Binding> = Bindings::default().bindings_for(Action::Use).collect();
    assert!(uses.iter().any(|b| matches!(b, Binding::Pad(_))));
    for binding in uses {
        for (species, held, concerned) in [
            ("strata:cow", "strata:fern", true),
            ("strata:cow", "strata:bucket", true),
            ("strata:cow", "strata:shears", false),
            ("strata:sheep", "strata:shears", true),
            ("strata:sheep", "strata:lime_dye", true),
            ("strata:sheep", "strata:bread", false),
            ("strata:pig", "strata:bread", true),
            ("strata:pig, fed", "strata:bread", false),
            ("strata:cow, fed", "strata:fern", true),
            ("strata:wolf", "strata:beef", true),
            ("strata:wolf", NOTHING, false),
            ("strata:wolf", "strata:iron_sword", false),
            ("strata:wolf, tame", NOTHING, true),
            ("strata:wolf, tame", "strata:iron_sword", true),
            ("strata:wolf, tame", "strata:bread", false),
            ("strata:zombie", "strata:bread", false),
            ("strata:zombie", "strata:flint_and_steel", false),
        ] {
            let (kind, state) = species.split_once(", ").unwrap_or((species, ""));
            let creature = (kind, state != "fed", state == "tame");
            let sent = tended(&info, creature, held, binding);
            let wanted = concerned.then_some(WorldAction::Interact(NetEntity(7)));
            assert_eq!(sent, wanted, "{held} on {species}");
        }
    }
}

/// Who a player with eyes at `from` aims at, looking north, when it stands at (8.5, 64, 6.5)
/// and faces `yaw`.
fn aims_at(info: &BlockInfo, species: &str, (from, yaw): (DVec3, f32)) -> bool {
    let content = &info.content;
    let kind = content.entities.key(&species.parse().unwrap()).unwrap();
    let mut world = ClientWorld::default();
    let state = EntityState::new(NetEntity(7), kind, [8.5, 64.0, 6.5], yaw);
    world.entities.spawn_from(state, content);
    let camera = Camera::new(from, 0.0, 0.0, 70.0);
    super::aim_entity(&camera, &world, info, (None, 5.0), |_| false).is_some()
}

#[test]
fn a_click_on_the_muzzle_is_a_click_on_the_creature() {
    use std::f32::consts::FRAC_PI_2;
    let info = info();
    // Heights in blocks, and how far ahead of its middle the tip of its muzzle is.
    for (species, height, muzzle) in [
        ("strata:dog", 0.62, 0.85),
        ("strata:wolf", 0.62, 0.8),
        ("strata:horse", 1.6, 1.0),
    ] {
        // It faces east: its muzzle is to the right.
        let at = |aside: f64| DVec3::new(8.5 + aside, 64.0 + height, 9.5);
        assert!(
            aims_at(&info, species, (at(muzzle), FRAC_PI_2)),
            "{species}"
        );
        assert!(
            !aims_at(&info, species, (at(-muzzle), FRAC_PI_2)),
            "{species}"
        );
        assert!(
            !aims_at(&info, species, (at(muzzle), -FRAC_PI_2)),
            "{species}"
        );
        assert!(aims_at(&info, species, (at(0.0), FRAC_PI_2)), "{species}");
    }
}
