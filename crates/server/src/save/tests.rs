use super::*;
use strata_protocol::GameMode;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("strata-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn new_world(name: &str) -> NewWorld {
    NewWorld {
        name: name.to_owned(),
        seed: "42".to_owned(),
        mode: GameMode::Creative,
        border: 1000,
        fluids: true,
        day_cycle: true,
        fire_spread: true,
        fire_destroy: true,
        discover_recipes: true,
        durability: Default::default(),
        gear_mobility: true,
        storage_magnets: true,
        structural_integrity: true,
        survival: Default::default(),
        generation: Default::default(),
        on_death: Default::default(),
        hardcore: false,
        away_death: Default::default(),
        monsters: true,
        wild_danger: 100,
        creature_spawning: true,
        creatures_change_blocks: true,
        monsters_break_doors: Default::default(),
        explosions_break_blocks: true,
        companion_limit: None,
        companion_death: Default::default(),
        item_lifetime: None,
        discovery: Default::default(),
        commands: true,
        start_camp: false,
        advancements: true,
    }
}

#[test]
fn folder_names_are_safe_and_unique() {
    assert_eq!(folder_name("  Mon Château !"), "mon-chateau");
    assert_eq!(folder_name("../.."), "world");
    assert!(!is_folder_name("../x"));
    let saves = temp("names");
    let (a, _) = create(&saves, &new_world("Île"), 1, 0).unwrap();
    let (b, _) = create(&saves, &new_world("Île"), 1, 0).unwrap();
    assert_eq!((a.id.as_str(), b.id.as_str()), ("ile", "ile-2"));
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn worlds_are_listed_opened_and_deleted() {
    let saves = temp("list");
    let (folder, meta) = create(&saves, &new_world("Alpha"), 7, 100).unwrap();
    let listed = list(&saves);
    assert_eq!(listed.len(), 1);
    assert_eq!(
        (listed[0].name.as_str(), listed[0].status),
        ("Alpha", WorldStatus::Ready)
    );
    assert_eq!(open(&saves, &folder.id).unwrap().1, meta);
    delete(&saves, &folder.id).unwrap();
    assert!(list(&saves).is_empty());
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn the_progress_tree_option_is_kept_in_the_world() {
    let saves = temp("advancements");
    let mut new = new_world("Quiet");
    new.advancements = false;
    let (_, meta) = create(&saves, &new, 1, 0).unwrap();
    assert!(!meta.advancements);
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn hardcore_is_survival_without_commands() {
    let saves = temp("hardcore");
    let mut new = new_world("One life");
    new.hardcore = true;
    let (_, creative) = create(&saves, &new, 1, 0).unwrap();
    assert!(!creative.hardcore, "not in creative");
    new.mode = GameMode::Survival;
    let (_, mut survival) = create(&saves, &new, 1, 0).unwrap();
    assert!(survival.hardcore);
    assert!(!survival.commands_allowed(), "no cheating in hardcore");
    std::fs::remove_dir_all(saves).unwrap();
}

#[test]
fn other_formats_are_refused_with_a_clear_status() {
    let saves = temp("format");
    let (folder, mut meta) = create(&saves, &new_world("Old"), 7, 100).unwrap();
    meta.format = 0;
    folder.write_meta(&meta).unwrap();
    assert_eq!(list(&saves)[0].status, WorldStatus::TooOld);
    assert!(matches!(
        open(&saves, &folder.id),
        Err(SaveError::Incompatible { found: 0 })
    ));
    std::fs::remove_dir_all(saves).unwrap();
}
