#![allow(clippy::unwrap_used)]

use super::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use strata_core::inventory::PlayerInventory;
use strata_protocol::{ClientMessage, ServerMessage, local_pair};
use strata_server::{IntegratedServer, ServerConfig, WorldSettings, save};
use strata_worldgen::{Generator, Seed};

/// Items of the base pack nothing gives in survival, on purpose, and why. A name missing
/// here is a hole in the game: give it a source, or its reason.
const WITHOUT_SOURCE: [(&str, &str); 35] = [
    ("arrow", "its feather comes from chickens"),
    ("bedrock", "holds up the world: unbreakable"),
    ("beef", "from cows: animals are not in the model yet"),
    (
        "brown_mushroom_block",
        "gives its mushrooms; silk touch later (v0.9)",
    ),
    ("chicken", "from hens: animals are not in the model yet"),
    ("coal_ore", "gives its coal; silk touch later"),
    ("cooked_beef", "as beef"),
    ("cooked_chicken", "as chicken"),
    ("cooked_mutton", "as mutton"),
    ("cooked_porkchop", "as porkchop"),
    ("cooked_rabbit", "as rabbit"),
    ("cooked_sardine", "as sardine"),
    ("cooked_trout", "as trout"),
    ("deep_coal_ore", "gives its coal; silk touch later"),
    ("deep_diamond_ore", "gives its diamond; silk touch later"),
    ("diamond_ore", "gives its diamond; silk touch later"),
    ("egg", "as chicken"),
    ("farmland", "made on the spot with a hoe, gives dirt"),
    ("feather", "as chicken"),
    ("fried_egg", "as chicken"),
    (
        "glowstone",
        "waits for the Infernum, its home (v0.10); the lantern shines as much",
    ),
    ("grass_block", "gives dirt; silk touch later"),
    ("ice", "melts away; silk touch later"),
    ("milk_bucket", "from cows: animals are not in the model yet"),
    ("mutton", "from sheep: animals are not in the model yet"),
    ("mycelium", "gives dirt; silk touch later"),
    ("podzol", "gives dirt; silk touch later"),
    ("porkchop", "from pigs: animals are not in the model yet"),
    ("portal", "a test block, replaced by real portals (v0.10)"),
    ("rabbit", "from rabbits: animals are not in the model yet"),
    ("rabbit_hide", "as rabbit"),
    (
        "red_mushroom_block",
        "gives its mushrooms; silk touch later",
    ),
    ("sardine", "fish are not in the model yet"),
    ("snowy_grass_block", "gives dirt; silk touch later"),
    ("trout", "fish are not in the model yet"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn assets() -> PathBuf {
    root().join("assets")
}

fn game() -> Game {
    Game::load(&assets()).unwrap()
}

/// Few columns: enough to run everything, not to trust the numbers.
fn small() -> Plan {
    Plan {
        seeds: 1..3,
        side: 2,
        spacing: 61,
    }
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("strata-balance-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            let inner = files(&path).into_iter();
            all.extend(inner.map(|(file, bytes)| (format!("{name}/{file}"), bytes)));
        } else {
            all.insert(name, std::fs::read(&path).unwrap());
        }
    }
    all
}

/// `Costs::new` fails on a cost that needs itself: an export is the proof there is none.
#[test]
fn the_export_is_complete_and_always_the_same() {
    let game = game();
    let (first, second) = (temp("export-a"), temp("export-b"));
    export(&game, &small(), &assets(), &first).unwrap();
    export(&game, &small(), &assets(), &second).unwrap();
    let tables = files(&first);
    assert_eq!(tables, files(&second));
    assert_eq!(tables.len(), 9);
    for (name, bytes) in &tables {
        let lines = String::from_utf8_lossy(bytes).lines().count();
        assert!(lines > 5, "{name} is nearly empty");
    }
    let costs = String::from_utf8_lossy(&tables["couts.csv"]).into_owned();
    let without: Vec<&str> = (costs.lines())
        .filter(|line| line.contains(";aucune;"))
        .map(|line| line.split(';').next().unwrap())
        .map(|id| id.strip_prefix("strata:").unwrap())
        .collect();
    let mut without = without;
    // From creatures, which are not in the model yet.
    let heads = &game.content.heads;
    without.retain(|item| !heads.iter().any(|head| head.name.name() == *item));
    without.sort_unstable();
    assert_eq!(without, WITHOUT_SOURCE.map(|(item, _)| item));
    for dir in [first, second] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn the_committed_tables_are_those_of_the_packs() {
    let report = std::fs::read_to_string(root().join("docs/equilibrage/rapport.md")).unwrap();
    assert!(
        report.contains(&fingerprint::of(&assets()).unwrap()),
        "the packs changed since docs/equilibrage/ was written; run: {}",
        fingerprint::REFRESH
    );
}

/// The gold pickaxe wears out faster than it pays for itself; an iron one does not.
#[test]
fn a_tool_that_costs_more_than_it_brings_is_left_aside() {
    let game = game();
    with_world(&game, |world, stages| {
        let ledger = world.reference(stages).unwrap();
        let pick = |name: &str| {
            stages
                .iter()
                .find(|s| s.tier.name() == name)
                .unwrap()
                .pickaxe
        };
        let gold = world.item("strata:gold_ore").unwrap();
        let sources = |tool| world.sources(&[tool], &ledger.prices);
        assert!(!sources(pick("gold").unwrap()).contains_key(&gold));
        assert!(sources(pick("iron").unwrap())[&gold].wear > 0.0);
    });
}

fn with_world(game: &Game, check: impl FnOnce(&World<'_>, &[gear::Stage])) {
    let ores = mining::ores(game);
    let blocks: Vec<BlockId> = ores.iter().flat_map(|ore| ore.blocks.clone()).collect();
    let kinds = Kinds::new(&game.worldgen, &game.content.blocks);
    let survey = Survey::run(&game.worldgen, &small(), &blocks, &kinds).unwrap();
    let player = Player::default();
    let world = World {
        game,
        survey: &survey,
        player: &player,
        ores: &ores,
        processes: &process::all(game, &player),
    };
    check(&world, &gear::stages(game));
}

#[test]
fn stairs_are_dug_once_and_every_worn_pickaxe_is_paid() {
    let game = game();
    with_world(&game, |world, stages| {
        let path = world.progression(stages).unwrap();
        let mining: Vec<_> = path.steps.iter().filter(|s| !s.ores.is_empty()).collect();
        assert_eq!(mining.len(), 4);
        assert!(
            mining[1].stairs < mining[0].stairs,
            "the iron stairs are there"
        );
        assert!(mining[3].stairs < mining[2].stairs, "the diamond ones too");
        let last = mining[3];
        assert!(
            last.worn_out > 0.0 && last.gathering > 0.0,
            "their sticks at least"
        );
    });
}

#[test]
fn verdicts_leave_some_room_around_the_target() {
    assert_eq!(report::verdict(5.0, 5.0), "dans la cible");
    assert_eq!(report::verdict(7.4, 5.0), "dans la cible");
    assert!(report::verdict(7.6, 5.0).contains("trop long"));
    assert!(report::verdict(3.2, 5.0).contains("trop court"));
}

#[test]
fn better_swords_kill_faster_and_better_armour_lasts_longer() {
    let game = game();
    let stages = gear::stages(&game);
    let stage = |name: &str| stages.iter().find(|s| s.tier.name() == name).unwrap();
    let (iron, diamond) = (stage("iron"), stage("diamond"));
    let blows = |sword, armor: &[_]| combat::duel(&game, sword, armor).unwrap().blows;
    assert!(blows(diamond.sword, &[]) < blows(None, &[]));
    assert!(blows(iron.sword, &iron.armor) > blows(iron.sword, &[]));
    assert!(blows(iron.sword, &diamond.armor) > blows(iron.sword, &iron.armor));
    assert_eq!(combat::duel(&game, None, &[]).unwrap().weapon_wear, 0.0);
}

/// The set bonus counts in full, and so does a first reinforcement of every piece.
#[test]
fn no_armour_wastes_its_bonus_nor_a_reinforcement() {
    let game = game();
    let rules = &game.content.survival.rules.armor;
    for stage in gear::stages(&game) {
        let set = combat::worn(&game, &stage.armor).protection;
        assert_eq!(
            combat::wasted_protection(&game, &stage),
            0,
            "{}",
            stage.tier
        );
        let reinforced = f32::from(set + stage.armor.len() as u16) * rules.per_point;
        assert!(reinforced <= rules.max, "{}", stage.tier);
    }
}

/// Opens a copy of a world with the real server; what the player carries.
fn open(game: &Game, saves: &Path, id: &str) -> PlayerInventory {
    let (folder, meta) = save::open(saves, id).unwrap();
    let generator = Arc::new(Generator::new(Seed(meta.seed), Arc::clone(&game.worldgen)));
    let (client, connection) = local_pair();
    let config = ServerConfig {
        dimension: strata_core::dimension::DimensionId("strata:terra".parse().unwrap()),
        generator,
        content: Arc::clone(&game.content),
        generation_threads: 1,
        view_distance: 2,
        world: WorldSettings {
            meta,
            folder: Some(folder),
            autosave_ticks: 0,
            backups: None,
        },
    };
    let server = IntegratedServer::spawn(connection, config).unwrap();
    let limit = Instant::now() + Duration::from_secs(120);
    let inventory = loop {
        assert!(Instant::now() < limit, "`{id}` does not start");
        match client.try_recv().ok().unwrap() {
            Some(ServerMessage::Welcome { inventory, .. }) => break *inventory,
            _ => std::thread::sleep(Duration::from_millis(5)),
        }
    };
    client.send(ClientMessage::Disconnect { icon: None });
    server.join().unwrap();
    inventory
}

#[test]
fn the_committed_test_worlds_are_small_and_open() {
    let game = game();
    let committed = files(&root().join("test-worlds"));
    let copy = temp("worlds");
    for (name, bytes) in &committed {
        let path = copy.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    assert!(committed.values().map(Vec::len).sum::<usize>() < 1_000_000);
    let holds = |inventory: &PlayerInventory, item: &str| {
        let item = game.content.items.key(&item.parse().unwrap()).unwrap();
        (inventory.slots.slots.iter().flatten()).any(|stack| stack.item == item)
    };
    let start = open(&game, &copy, "test-1-debut");
    assert!(start.slots.slots.iter().all(Option::is_none));
    let iron = open(&game, &copy, "test-2-fer");
    assert!(holds(&iron, "strata:iron_pickaxe"));
    let diamond = open(&game, &copy, "test-3-diamant");
    assert!(holds(&diamond, "strata:diamond_plate_chestplate"));
    let known = |id: &str| {
        let (folder, _) = save::open(&copy, id).unwrap();
        folder.read_player().unwrap().unwrap().recipes.len()
    };
    assert_eq!(
        known("test-3-diamant"),
        game.content.recipes.len(),
        "recipes changed; run: cargo run --release -p balance -- worlds"
    );
    assert!(known("test-1-debut") < known("test-2-fer"));
    let (_, meta) = save::open(&copy, "test-1-debut").unwrap();
    assert!(meta.camp.is_some(), "the starting camp is laid out");
    std::fs::remove_dir_all(copy).unwrap();
}

#[test]
fn test_worlds_are_always_the_same_and_replace_the_old_ones() {
    let game = game();
    let out = temp("generated");
    worlds::write(&game, &out).unwrap();
    let first = files(&out);
    worlds::write(&game, &out).unwrap();
    assert_eq!(files(&out), first);
    assert_eq!(first.len(), 5, "three worlds, two with a player");
    std::fs::remove_dir_all(out).unwrap();
}
