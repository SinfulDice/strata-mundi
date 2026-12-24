use super::*;
use crate::content::Content;
use crate::families::tests::base as content;

/// Pixels of a dyed picture that take the colour, and all that show.
fn painted(image: &RgbaImage) -> (usize, usize) {
    let alphas = image.as_bytes().chunks(4).map(|c| c[3]);
    let shown = alphas.clone().filter(|a| *a > 0).count();
    let kept = alphas.filter(|a| *a == UNTINTED_ALPHA).count();
    (shown - kept, shown)
}

fn named(content: &Content, name: &str) -> ItemId {
    let id = format!("strata:{name}").parse().unwrap();
    content.items.key(&id).unwrap()
}

#[test]
fn every_dyed_piece_shows_it_on_its_icon_and_when_worn() {
    let mut looks = content().worn_looks.clone();
    assert!(content().dyed_icons.len() > 30);
    for (&item, icon) in &content().dyed_icons {
        let name = content().items.identifier(item).unwrap();
        let (takes, _) = painted(icon);
        assert!(takes >= 6, "{name}: {takes} pixels of its icon");
        assert!(content().banners.is_gear(item));
        let mut worn = 0;
        for layer in looks.layers_mut(item) {
            let dyed = content().skins.by_identifier(layer.dyed.as_ref().unwrap());
            worn += painted(dyed.unwrap()).0;
        }
        assert!(worn >= 8, "{name}: {worn} pixels once worn");
    }
}

/// Bands on metal, all of the leather and the cloth.
#[test]
fn metals_are_still_told_apart_once_dyed() {
    let mut looks = content().worn_looks.clone();
    let mut share = |name: &str| {
        let layers = looks.layers_mut(named(content(), name));
        let dyed = layers.map(|layer| {
            let skin = content().skins.by_identifier(layer.dyed.as_ref().unwrap());
            painted(skin.unwrap())
        });
        let (takes, shown) = dyed.fold((0, 0), |sum, one| (sum.0 + one.0, sum.1 + one.1));
        takes as f32 / shown as f32
    };
    for metal in ["iron_plate", "gold_plate", "diamond_plate"] {
        for piece in ["helmet", "chestplate", "leggings", "boots"] {
            let name = format!("{metal}_{piece}");
            let share = share(&name);
            assert!((0.01..0.6).contains(&share), "{name}: {share}");
        }
    }
    for whole in ["leather_tunic", "cloth_tunic"] {
        assert!(share(whole) > 0.8, "{whole}: {}", share(whole));
    }
}

#[test]
fn all_armour_takes_a_dye() {
    for (id, name, item) in content().items.iter() {
        let armor = item.gear.armor.is_some() && item.equip.is_some();
        let takes = content().dyed_icons.contains_key(&id);
        assert!(!armor || takes, "{name}");
        assert!(!takes || item.equip.is_some(), "{name}");
    }
}

/// Whatever the names of the files, and even when the packs before draw it otherwise.
#[test]
fn the_pack_of_highest_priority_says_how_an_item_is_dyed() {
    let folder = std::env::temp_dir().join(format!("strata-dyeing-{}", std::process::id()));
    let root = folder.join("amod");
    std::fs::create_dir_all(root.join("dyeing")).unwrap();
    let manifest = "(namespace: \"amod\", version: \"1.0.0\", priority: 5)";
    std::fs::write(root.join("pack.ron"), manifest).unwrap();
    let row = "\"1...............\", ".repeat(16);
    let cap = format!(
        "Dyeing(items: [Dyed(names: [\"strata:leather_cap\"], icon: [{row}])], \
         colors: {{'1': (\"dyed\", 1)}})"
    );
    std::fs::write(root.join("dyeing/aaa.ron"), &cap).unwrap();
    let load = || {
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let mut errors = Vec::new();
        let base = PackSet::discover(&base, &mut errors);
        let packs = PackSet::joined(&base, &PackSet::discover(&folder, &mut errors));
        let (content, more) = Content::load(&packs, &PackSet::default());
        errors.extend(more);
        (content, errors)
    };
    let (modded, errors) = load();
    assert!(errors.is_empty(), "{errors:?}");
    let cap_id = named(&modded, "leather_cap");
    let (takes, _) = painted(&modded.dyed_icons[&cap_id]);
    let scale = modded.dyed_icons[&cap_id].width() as usize / 16;
    assert_eq!(takes, 16 * scale * scale, "the column the last pack paints");
    let mut looks = modded.worn_looks.clone();
    for layer in looks.layers_mut(cap_id) {
        assert_eq!(layer.dyed.as_ref().unwrap().namespace(), "amod");
    }
    std::fs::write(root.join("dyeing/bbb.ron"), &cap).unwrap();
    assert_eq!(load().1.len(), 1, "twice in one pack is told");
    std::fs::remove_dir_all(folder).unwrap();
}
