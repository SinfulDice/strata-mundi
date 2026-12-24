#![allow(clippy::unwrap_used)]

use super::*;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("strata-mobs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn cow(x: f64) -> SavedMob {
    ron::from_str(&format!(
        "Mob(kind: \"strata:cow\", position: ({x}, 64, 0), health: 10)"
    ))
    .unwrap()
}

const HERE: ColumnPos = ColumnPos { x: 1, z: -2 };
const FAR: ColumnPos = ColumnPos { x: 40, z: 0 };

fn all(_: &Identifier) -> bool {
    true
}

#[test]
fn creatures_wait_in_their_column_and_are_neither_lost_nor_doubled() {
    let dir = folder("wait");
    let mut store = MobStore::on_disk(dir.clone());
    store.put(HERE, cow(16.0));
    store.put(FAR, cow(640.0));
    store.flush(Vec::new()).unwrap();

    let mut store = MobStore::on_disk(dir.clone());
    let awake = store.take(HERE, all);
    assert_eq!(awake, [cow(16.0)]);
    assert!(store.take(HERE, all).is_empty(), "taken once");
    // It walked next to the other one: its old region forgets it.
    store.flush(vec![(FAR, cow(641.0))]).unwrap();
    let mut store = MobStore::on_disk(dir.clone());
    assert!(store.take(HERE, all).is_empty());
    assert_eq!(store.take(FAR, all).len(), 2);
    // Everybody gone: no file is left behind.
    store.flush(Vec::new()).unwrap();
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_species_gone_from_the_packs_waits_for_its_return() {
    let dir = folder("species");
    let mut store = MobStore::on_disk(dir.clone());
    store.put(HERE, cow(16.0));
    assert!(store.take(HERE, |_| false).is_empty());
    store.flush(Vec::new()).unwrap();
    let mut store = MobStore::on_disk(dir.clone());
    assert!(store.take(HERE, |_| false).is_empty());
    store.flush(Vec::new()).unwrap();
    assert_eq!(MobStore::on_disk(dir.clone()).take(HERE, all).len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_file_from_the_future_stays_and_a_damaged_one_is_set_aside() {
    let dir = folder("future");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("r.0.-1.ron");
    let future = "Mobs(format: 2, columns: [], herds: [])";
    std::fs::write(&path, future).unwrap();
    let mut store = MobStore::on_disk(dir.clone());
    assert!(store.take(HERE, all).is_empty());
    assert!(store.flush(vec![(HERE, cow(16.0))]).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), future);

    std::fs::write(&path, "Mobs(form").unwrap();
    let mut store = MobStore::on_disk(dir.clone());
    store.flush(vec![(HERE, cow(16.0))]).unwrap();
    let aside = std::fs::read_to_string(dir.join("r.0.-1.damaged")).unwrap();
    assert_eq!(aside, "Mobs(form");
    assert_eq!(MobStore::on_disk(dir.clone()).take(HERE, all).len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}
