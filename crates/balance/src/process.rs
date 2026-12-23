//! Every way the packs give to turn items into others: crafting, benches, cooking,
//! cutting, filling, working and hardening blocks.

use crate::game::Game;
use crate::player::Player;
use strata_core::content::{
    Block, BlockId, Item, ItemAction, ItemId, StationDef, TICKS_PER_SECOND,
};
use strata_core::crafting::Ingredient;
use strata_core::id::Identifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Craft,
    Bench,
    Cook,
    Cut,
    Fill,
    Work,
    Harden,
    Sign,
    Upgrade,
}

impl Kind {
    /// As shown in the tables.
    pub fn name(self) -> &'static str {
        match self {
            Self::Craft => "fabrication",
            Self::Bench => "station",
            Self::Cook => "cuisson",
            Self::Cut => "taille",
            Self::Fill => "remplissage",
            Self::Work => "outil sur bloc",
            Self::Harden => "au contact de l'eau",
            Self::Sign => "signature",
            Self::Upgrade => "trousse d'amélioration",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Process {
    pub id: String,
    pub kind: Kind,
    /// The bench it needs, for `Kind::Bench`.
    pub bench: Option<Identifier>,
    /// Blocks to put down first, any of them; empty: none. (A kit is used on a block that
    /// is already one of its ingredients.)
    pub stations: Vec<ItemId>,
    /// For each ingredient, the items it accepts and how many.
    pub inputs: Vec<(Vec<ItemId>, f64)>,
    pub result: ItemId,
    pub count: f64,
    /// Seconds of the player's time.
    pub hand: f64,
    /// Seconds of a stone furnace, paid in fuel.
    pub furnace: f64,
}

/// All of them, in a stable order.
pub fn all(game: &Game, player: &Player) -> Vec<Process> {
    let mut list = crafts(game, player);
    list.extend(benches(game, player));
    list.extend(cookings(game, player));
    list.extend(cuttings(game, player));
    list.extend(fillings(game, player));
    list.extend(worked(game, player));
    list.extend(kits(game, player));
    list
}

fn crafts(game: &Game, player: &Player) -> Vec<Process> {
    let recipes = game.content.recipes.iter();
    // A copy gives back what it is made from: it makes nothing new.
    let making = recipes.filter(|(_, _, recipe)| !recipe.copies);
    making
        .map(|(_, id, recipe)| {
            let cells = recipe.ingredients().into_iter();
            let inputs = cells.map(|i| (i.items().to_vec(), 1.0)).collect();
            let result = (recipe.result, recipe.count);
            process(id, Kind::Craft, grouped(inputs), result, player)
        })
        .collect()
}

/// Equal ingredients together: « 3 planks » rather than three times one.
fn grouped(inputs: Vec<(Vec<ItemId>, f64)>) -> Vec<(Vec<ItemId>, f64)> {
    let mut groups: Vec<(Vec<ItemId>, f64)> = Vec::new();
    for (items, count) in inputs {
        match groups.iter_mut().find(|(other, _)| *other == items) {
            Some((_, total)) => *total += count,
            None => groups.push((items, count)),
        }
    }
    groups
}

fn process(
    id: &Identifier,
    kind: Kind,
    inputs: Vec<(Vec<ItemId>, f64)>,
    (result, count): (ItemId, u16),
    player: &Player,
) -> Process {
    Process {
        id: id.to_string(),
        kind,
        bench: None,
        stations: Vec::new(),
        inputs,
        result,
        count: f64::from(count),
        hand: player.craft,
        furnace: 0.0,
    }
}

fn single(ingredient: &Ingredient) -> Vec<(Vec<ItemId>, f64)> {
    vec![(ingredient.items().to_vec(), 1.0)]
}

fn benches(game: &Game, player: &Player) -> Vec<Process> {
    let list = game.content.benches.list().iter();
    list.map(|recipe| {
        let inputs = (recipe.ingredients.iter())
            .map(|(ingredient, count)| (ingredient.items().to_vec(), f64::from(*count)))
            .collect();
        let result = (recipe.result, recipe.count);
        Process {
            bench: Some(recipe.bench.clone()),
            stations: bench_block(game, &recipe.bench).into_iter().collect(),
            ..process(&recipe.id, Kind::Bench, inputs, result, player)
        }
    })
    .collect()
}

fn cookings(game: &Game, player: &Player) -> Vec<Process> {
    let list = game.content.cooking.recipes().iter();
    list.map(|recipe| {
        let result = (recipe.result, recipe.count);
        Process {
            stations: stations(game, |block| {
                let furnace = block.furnace.as_ref();
                furnace.is_some_and(|f| f.kinds.is_empty() || f.kinds.contains(&recipe.kind))
            }),
            furnace: f64::from(recipe.time) / f64::from(TICKS_PER_SECOND),
            // Furnaces are loaded and emptied by stacks.
            hand: player.craft / 8.0,
            ..process(
                &recipe.id,
                Kind::Cook,
                single(&recipe.ingredient),
                result,
                player,
            )
        }
    })
    .collect()
}

fn cuttings(game: &Game, player: &Player) -> Vec<Process> {
    let cutters = stations(game, |block| block.station == Some(StationDef::Stonecutter));
    let list = game.content.cooking.cuttings().iter();
    list.map(|recipe| {
        let result = (recipe.result, recipe.count);
        let inputs = single(&recipe.ingredient);
        Process {
            stations: cutters.clone(),
            ..process(&recipe.id, Kind::Cut, inputs, result, player)
        }
    })
    .collect()
}

/// Buckets, bottles and waterskins filled, books signed.
fn fillings(game: &Game, player: &Player) -> Vec<Process> {
    let content = &game.content;
    let mut list = Vec::new();
    let mut add = |kind, from: ItemId, to: ItemId| {
        if let Some(id) = content.items.identifier(to) {
            let inputs = vec![(vec![from], 1.0)];
            list.push(process(id, kind, inputs, (to, 1), player));
        }
    };
    let empty = (content.items.iter()).find(|(_, _, i)| i.action == Some(ItemAction::TakeFluid));
    for (item, _, entry) in content.items.iter() {
        if let (Some(ItemAction::PlaceFluid(_)), Some((bucket, _, _))) = (entry.action, empty) {
            add(Kind::Fill, bucket, item);
        }
        if let Some(strata_core::content::BookKind::Writable(signed)) = entry.utility.book {
            add(Kind::Sign, item, signed);
        }
    }
    for (&item, fill) in &content.survival.fills {
        add(Kind::Fill, item, fill.fresh);
        add(Kind::Fill, item, fill.salty);
    }
    list
}

/// Blocks changed in place by a tool or by water, when both have an item.
fn worked(game: &Game, player: &Player) -> Vec<Process> {
    let mut list = Vec::new();
    for (block, _, entry) in game.content.blocks.iter() {
        let tools = entry
            .worked
            .iter()
            .map(|(_, worked)| (Kind::Work, worked.into));
        let water = entry.hardens.map(|into| (Kind::Harden, into));
        for (kind, into) in tools.chain(water) {
            let items = game.block_item(block).zip(game.block_item(into));
            // Farmland gives back dirt: working a block only makes what it then drops.
            let kept =
                |to| crate::loot::expected(&game.loot(into), Some(to), None).contains_key(&to);
            if let Some((from, to)) = items.filter(|&(from, to)| from != to && kept(to))
                && let Some(id) = game.content.items.identifier(to)
            {
                let inputs = vec![(vec![from], 1.0)];
                list.push(process(id, kind, inputs, (to, 1), player));
            }
        }
    }
    list
}

/// Kits used on a furnace, a chest or a backpack put down.
fn kits(game: &Game, player: &Player) -> Vec<Process> {
    let content = &game.content;
    let rules = strata_server::BlockRules::new(content);
    let carried = |block: BlockId| {
        let bag = |(_, _, item): &(ItemId, &Identifier, &Item)| {
            let placed = item.bag.as_ref().and_then(|bag| bag.placed.as_ref());
            placed.is_some() && placed == content.blocks.identifier(block)
        };
        let item = content.items.iter().find(bag).map(|(item, _, _)| item);
        item.or_else(|| game.block_item(block))
    };
    let mut list = Vec::new();
    for (kit, id, item) in content.items.iter() {
        let Some(def) = &item.kit else {
            continue;
        };
        for (block, _, _) in content.blocks.iter() {
            let Some(upgraded) = rules.upgraded_by(block, def) else {
                continue;
            };
            if let Some((from, to)) = carried(block).zip(carried(upgraded)) {
                let inputs = vec![(vec![from], 1.0), (vec![kit], 1.0)];
                list.push(process(id, Kind::Upgrade, inputs, (to, 1), player));
            }
        }
    }
    list.dedup_by(|a, b| (a.result, &a.inputs) == (b.result, &b.inputs));
    list
}

/// The items of the blocks that `serve`.
fn stations(game: &Game, serve: impl Fn(&Block) -> bool) -> Vec<ItemId> {
    let blocks = (game.content.blocks.iter()).filter(|(_, _, block)| serve(block));
    let mut items: Vec<ItemId> = blocks
        .filter_map(|(id, _, _)| game.block_item(id))
        .collect();
    items.sort();
    items.dedup();
    items
}

/// The block that opens `bench`.
pub fn bench_block(game: &Game, bench: &Identifier) -> Option<ItemId> {
    let opens =
        |station: &Option<StationDef>| matches!(station, Some(StationDef::Bench(b)) if b == bench);
    let found = (game.content.blocks.iter()).find(|(_, _, block)| opens(&block.station));
    game.block_item(found?.0)
}
