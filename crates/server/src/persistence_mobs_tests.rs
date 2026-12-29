//! Creatures in a save: everything of them comes back, with their column.

#![allow(clippy::unwrap_used)]

use super::tests::{content, new_world, settings};
use super::*;
use crate::ecs::Entity;
use crate::loader::Viewer;
use crate::loader::tests::loader;
use crate::rules::BlockRules;
use crate::save::SavedValue;
use strata_core::chunk::Column;
use strata_core::coords::ColumnPos;
use strata_core::survival::EffectGrant;
use strata_protocol::GameMode;

const HOME: ColumnPos = ColumnPos { x: 0, z: 0 };

struct Visit {
    game: Game,
    loader: ColumnLoader,
    persistence: Persistence,
}

fn terra() -> DimensionId {
    DimensionId("strata:terra".parse().unwrap())
}

/// Opens the world, with the ground of one column under the creatures.
fn open(folder: &WorldFolder, meta: WorldMeta, content: &Arc<Content>) -> Visit {
    let persistence = Persistence::new(settings(folder, meta), Arc::clone(content));
    let body = Body::at(DVec3::new(2.5, 80.0, 2.5));
    let game = Game::new(BlockRules::new(content), 5_000, body, GameMode::Creative);
    let mut loader = loader();
    loader.mobs = persistence.mobs(&terra());
    let mut visit = Visit {
        game,
        loader,
        persistence,
    };
    visit.ground(content);
    visit
}

impl Visit {
    fn ground(&mut self, content: &Content) {
        let stone = content.blocks.key(&"strata:stone".parse().unwrap());
        let mut column = Column::empty(HOME);
        for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
            column.set(x, 63, z, stone.unwrap());
        }
        self.loader.insert(column);
        self.game.tick(&mut self.loader);
    }

    fn save(&mut self) {
        let Self {
            game,
            loader,
            persistence,
        } = self;
        persistence.save(game, loader, &terra(), None);
    }

    fn mobs(&self) -> Vec<crate::save::SavedMob> {
        self.game.saved_mobs().into_iter().map(|(_, m)| m).collect()
    }
}

fn wounded_calf(visit: &mut Visit, content: &Content) -> Entity {
    let cow = content.entities.key(&"strata:cow".parse().unwrap());
    let at = DVec3::new(8.5, 70.0, 8.5);
    let game = &mut visit.game;
    let calf = game.spawn_mob(cow.unwrap(), at, 1.25).unwrap();
    game.resize_mob(calf, 0.5);
    game.ecs.healths.get_mut(calf).unwrap().current = 4.5;
    let burning = EffectGrant {
        effect: "strata:burning".parse().unwrap(),
        seconds: 20.0,
        strength: 1.0,
    };
    game.ecs.effects.get_mut(calf).unwrap().give(&burning);
    let mob = game.ecs.mobs.get_mut(calf).unwrap();
    let owner = "strata:owner".parse().unwrap();
    let name = SavedValue::Text("Viator".into());
    (mob.age, mob.breathless) = (1234, 56);
    mob.data.0.insert(owner, name);
    game.ecs.bodies.get_mut(calf).unwrap().velocity = DVec3::new(0.5, -3.0, 0.25);
    calf
}

#[test]
fn a_creature_comes_back_as_it_was_left() {
    let (saves, folder, meta) = new_world("mobs");
    let content = content();
    let mut visit = open(&folder, meta.clone(), &content);
    assert!(visit.mobs().is_empty(), "a world from before creatures");
    wounded_calf(&mut visit, &content);
    let left = visit.mobs();
    visit.save();
    visit.save();
    drop(visit);

    let back = open(&folder, meta, &content);
    assert_eq!(back.mobs(), left);
    let (calf, _) = back.game.ecs.mobs.iter().next().unwrap();
    let height = back.game.ecs.bodies.get(calf).unwrap().stature.height;
    assert!((height - 0.7).abs() < 1e-6, "still small");
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn a_creature_leaves_and_returns_with_its_column_once() {
    let (saves, folder, meta) = new_world("mobs-unload");
    let content = content();
    let mut visit = open(&folder, meta.clone(), &content);
    wounded_calf(&mut visit, &content);
    let left = visit.mobs();
    let away = Viewer {
        x: 1600.0,
        z: 0.0,
        yaw: 0.0,
        view_distance: 2,
    };
    visit.loader.update(&away);
    assert!(visit.loader.column(HOME).is_none());
    visit.game.tick(&mut visit.loader);
    assert!(visit.mobs().is_empty(), "nobody stands on nothing");
    visit.save();
    let same_file = open(&folder, meta.clone(), &content);
    assert_eq!(same_file.mobs(), left, "saved while away");

    visit.ground(&content);
    assert_eq!(visit.mobs(), left);
    visit.ground(&content);
    assert_eq!(visit.mobs().len(), 1, "not doubled");
    // Dead: it does not come back.
    let (calf, _) = visit.game.ecs.mobs.iter().next().unwrap();
    visit.game.ecs.healths.get_mut(calf).unwrap().current = 0.0;
    for x in -1..=1 {
        for z in -1..=1 {
            if (x, z) != (0, 0) {
                visit.loader.insert(Column::empty(ColumnPos { x, z }));
            }
        }
    }
    visit.game.tick(&mut visit.loader);
    visit.save();
    assert!(open(&folder, meta, &content).mobs().is_empty());
    std::fs::remove_dir_all(saves).unwrap();
}

/// New land where every column has a herd, around the player.
fn settle(visit: &mut Visit, content: &Content) {
    let grass = content.blocks.key(&"strata:grass_block".parse().unwrap());
    let plains = "strata:plains".parse().unwrap();
    visit.game.set_biomes(vec![plains]);
    visit.game.set_world_seed(3, &terra());
    visit.game.thinking = false;
    for (x, z) in (-3..=3).flat_map(|x| (-3..=3).map(move |z| (x, z))) {
        let mut column = Column::empty(ColumnPos { x, z });
        for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
            column.set(x, 63, z, grass.unwrap());
        }
        visit.loader.insert(column);
    }
    for _ in 0..150 {
        visit.game.tick(&mut visit.loader);
    }
}

#[test]
fn settled_land_is_the_same_after_a_save_and_never_settled_twice() {
    let (saves, folder, meta) = new_world("mobs-settled");
    let mut content = Arc::into_inner(content()).unwrap();
    for (_, category) in &mut content.spawning.categories {
        category.every = 0.0;
        category.settles = if category.monsters { 0.0 } else { 0.3 };
    }
    let content = Arc::new(content);
    let sorted = |visit: &Visit| {
        let mut mobs = visit.mobs();
        mobs.sort_by(|a, b| a.position.partial_cmp(&b.position).unwrap());
        (mobs.into_iter().map(|mob| (mob.kind, mob.position))).collect::<Vec<_>>()
    };
    let mut visit = open(&folder, meta.clone(), &content);
    settle(&mut visit, &content);
    let left = sorted(&visit);
    assert!(left.len() >= 9, "{}", left.len());
    visit.save();
    drop(visit);

    let mut back = open(&folder, meta.clone(), &content);
    settle(&mut back, &content);
    assert_eq!(sorted(&back), left);
    // Hunted to the last: nobody comes instead.
    let all: Vec<Entity> = back.game.ecs.mobs.iter().map(|(mob, _)| mob).collect();
    for mob in all {
        back.game.ecs.healths.get_mut(mob).unwrap().current = 0.0;
    }
    back.game.tick(&mut back.loader);
    back.save();
    let mut empty = open(&folder, meta, &content);
    settle(&mut empty, &content);
    assert!(empty.mobs().is_empty());
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn companions_away_and_things_thrown_come_back_from_the_save() {
    use strata_core::inventory::ItemStack;
    let content = content();
    let (_dir, folder, meta) = new_world("companions");
    let mut visit = open(&folder, meta.clone(), &content);
    let wolf = content.entities.key(&"strata:wolf".parse().unwrap());
    let at = DVec3::new(8.5, 64.0, 8.5);
    let pet = visit.game.spawn_mob(wolf.unwrap(), at, 0.0).unwrap();
    visit.game.give_owner(pet);
    visit
        .game
        .hurt(pet, &"strata:attack".parse().unwrap(), 100.0);
    visit.game.tick(&mut visit.loader);
    let away = visit.game.saved_companions();
    assert_eq!((away.len(), visit.mobs().len()), (1, 0));
    let stick = content.items.key(&"strata:stick".parse().unwrap()).unwrap();
    let stack = ItemStack::new(stick, 1, &content.items);
    visit.game.throw_all([stack]);
    visit.save();

    let mut back = open(&folder, meta, &content);
    let start = back.persistence.player_start(&terra(), || at);
    assert_eq!(start.companions, away);
    back.game.restore_companions(start.companions);
    assert_eq!(back.game.saved_companions(), away);
    assert!(back.mobs().is_empty(), "nowhere twice");
    let drops = back.persistence.drops(&terra());
    assert_eq!(drops.len(), 1);
    assert!(drops[0].3, "still known as thrown");
}
