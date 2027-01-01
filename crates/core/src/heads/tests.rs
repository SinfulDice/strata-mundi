use super::*;
use crate::content::{EntityType, HeadState};
use crate::families::tests::base;
use crate::inventory::ItemStack;
use crate::lang::LANGUAGES;
use crate::pack::PackSet;
use crate::rig::AttachPoint;
use crate::texture::Rgba;
use crate::upgrade::{stack_stats, with_upgrade};
use std::path::Path;

fn species(content: &Content) -> impl Iterator<Item = (EntityTypeId, &Identifier, &EntityType)> {
    (content.entities.iter()).filter(|(_, _, entity)| entity.mob.is_some())
}

/// Creatures, bosses and gods alike: whatever lives has a head.
#[test]
fn no_species_goes_without_a_head() {
    let content = base();
    assert!(species(content).count() >= 21);
    for (kind, id, _) in species(content) {
        let head = content.heads.of_species(kind);
        let head = head.unwrap_or_else(|| panic!("{id} has no head"));
        let block = content.blocks.get(head.block).unwrap();
        let form = block
            .form
            .unwrap_or_else(|| panic!("{id}: not laid as a head"));
        assert_eq!(form.kind.states(), HeadState::COUNT, "{id}");
        assert!(head.chance > 0.0, "{id} never leaves its head");
        let item = content.items.get(head.item).unwrap();
        assert_eq!(item.equip, Some(crate::content::EquipSlot::Head), "{id}");
        for language in LANGUAGES {
            let key = head.name.translation_key("block");
            assert!(
                content.translations.has(language, &key),
                "{id} in {language}"
            );
        }
    }
}

#[test]
fn heads_are_modelled_and_drawn_at_the_right_size() {
    let content = base();
    for head in content.heads.iter() {
        let name = &head.name;
        let (_, rig) = content.head_model(head.item).unwrap();
        let across = head.size.x.max(head.size.y);
        assert!((0.1..=1.0).contains(&across), "{name}: {across} blocks");
        let reach = rig.reach(false);
        assert!(reach.radius <= 1.0, "{name} reaches {reach:?}");
        assert!(
            reach.bottom >= -0.5 && reach.top <= 1.5,
            "{name}: {reach:?}"
        );
        let block = content.blocks.get(head.block).unwrap();
        let icon = content.textures.images.get(block.icon.unwrap()).unwrap();
        let drawn = (icon.as_bytes().chunks(4)).filter(|pixel| pixel[3] > 0);
        let area = (icon.width() * icon.height()) as usize;
        assert!(drawn.count() * 5 > area, "{name}: an icon nearly empty");
    }
}

#[test]
fn a_head_looks_like_its_creature() {
    let content = base();
    for (kind, id, entity) in species(content) {
        let whole = content.rigs.get(entity.rig.unwrap()).unwrap();
        let head = content.heads.of_species(kind).unwrap();
        let rig = content.rigs.get(head.rig.unwrap()).unwrap();
        assert_eq!(rig.skin, whole.skin, "{id} has another skin");
        assert!(rig.cubes.len() <= whole.cubes.len());
        for cube in &rig.cubes {
            let like = |other: &&crate::rig::Cube| (other.uv, other.size) == (cube.uv, cube.size);
            assert!(whole.cubes.iter().any(|other| like(&other)), "{id}");
        }
    }
}

#[test]
fn a_worn_head_covers_that_of_its_wearer() {
    let content = base();
    let player = "strata:player".parse().unwrap();
    let wearer = (content
        .rigs
        .key(&player)
        .and_then(|key| content.rigs.get(key)))
    .unwrap();
    let bone = wearer.attachment(AttachPoint::Head).unwrap().bone;
    for head in content.heads.iter() {
        let (_, rig) = content.head_model(head.item).unwrap();
        let (mut pose, mut worn) = (Vec::new(), Vec::new());
        wearer.rest_pose(&mut pose);
        wear_head(head, (rig, wearer), &mut pose, 1.15, &mut worn).unwrap();
        assert_eq!(worn.len(), rig.bones.len());
        assert_eq!(pose[bone].matrix3, glam::Mat3A::ZERO);
        let (min, max) = rig.bounds_of(0, worn[0]).unwrap();
        let (low, high) = wearer.head_bounds().unwrap();
        assert!((min.y - low.y).abs() < 1e-3, "{}", head.name);
        let across = (max - min).truncate().max_element();
        assert!(across >= (high.x - low.x) * 1.1, "{}", head.name);
    }
}

#[test]
fn heads_follow_the_skin_of_the_creature() {
    let content = base();
    let zombie = content
        .heads
        .iter()
        .find(|h| h.name.name() == "zombie_head")
        .unwrap();
    let block = content.blocks.get(zombie.block).unwrap();
    let face = content.textures.images.get(block.faces[2]).unwrap();
    let middle = face.get(8, 8);
    assert!(middle != Rgba([0; 4]));
}

/// A rune to come is nothing but a file: no code knows of it.
#[test]
fn a_pack_raises_the_chance_with_an_upgrade() {
    let dir = std::env::temp_dir().join(format!("strata-beheading-{}", std::process::id()));
    let root = dir.join("test");
    std::fs::create_dir_all(root.join("upgrades")).unwrap();
    std::fs::write(root.join("pack.ron"), "(namespace: \"test\", priority: 0)").unwrap();
    let rune = "Upgrade(slot: \"strata:craft\", applies_to: [\"strata:weapons\"], levels: [\
        Level(effects: [Stat(stat: \"strata:beheading\", op: Add, value: 5.0)], xp: 2, \
        material: Item(\"strata:diamond\"), count: 1)])";
    std::fs::write(root.join("upgrades/beheading.ron"), rune).unwrap();
    let base = PackSet::discover(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs"),
        &mut Vec::new(),
    );
    let extra = PackSet::discover(&dir, &mut Vec::new());
    let (content, errors) = Content::load(&PackSet::joined(&base, &extra), &PackSet::default());
    std::fs::remove_dir_all(&dir).unwrap();
    let ours: Vec<_> = (errors.iter())
        .filter(|error| error.to_string().contains("beheading"))
        .collect();
    assert!(ours.is_empty(), "{ours:?}");
    let chance = |weapon: &str| {
        let item = content.items.key(&weapon.parse().unwrap()).unwrap();
        let plain = ItemStack::new(item, 1, &content.items);
        let rune = "test:beheading".parse().unwrap();
        let stack = with_upgrade(&plain, &rune, 1);
        let stats = stack_stats(&stack, &content.items, &content.upgrades);
        stats.weapon.unwrap().beheading
    };
    assert_eq!(chance("strata:iron_sword"), 5.0);
    assert_eq!(chance("strata:executioner_axe"), 15.0);
}

#[test]
fn a_head_without_a_model_is_a_cube_one_can_see() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let cow = std::fs::read_to_string(assets.join("strata/entities/cow.ron")).unwrap();
    let bare = cow.lines().filter(|line| !line.trim().starts_with("rig:"));
    let dir = std::env::temp_dir().join(format!("strata-no-rig-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("test/entities")).unwrap();
    std::fs::write(
        dir.join("test/pack.ron"),
        "(namespace: \"test\", priority: 0)",
    )
    .unwrap();
    std::fs::write(
        dir.join("test/entities/ghost.ron"),
        bare.collect::<Vec<_>>().join("\n"),
    )
    .unwrap();
    let packs = PackSet::joined(
        &PackSet::discover(&assets, &mut Vec::new()),
        &PackSet::discover(&dir, &mut Vec::new()),
    );
    let (content, errors) = Content::load(&packs, &PackSet::default());
    std::fs::remove_dir_all(&dir).unwrap();
    let block = content
        .blocks
        .key(&"test:ghost_head".parse().unwrap())
        .unwrap();
    assert_eq!(
        content.blocks.get(block).unwrap().render,
        crate::content::RenderKind::Opaque
    );
    assert!(
        errors
            .iter()
            .any(|error| error.to_string().contains("no model"))
    );
}
