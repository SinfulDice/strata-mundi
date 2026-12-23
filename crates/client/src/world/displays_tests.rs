use super::*;
use std::path::Path;
use strata_core::banner::{BannerLayer, BannerLayers};
use strata_core::pack::PackSet;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn set(world: &mut ClientWorld, content: &Content, pos: BlockPos, id: &str) {
    let block = content.blocks.key(&id.parse().unwrap()).unwrap();
    world.set_block(pos.x, pos.y, pos.z, block);
}

fn sign(line: &str) -> Option<BlockDisplay> {
    let mut text = SignText::default();
    text.0[0] = line.to_owned();
    Some(BlockDisplay::Sign(text))
}

const POS: BlockPos = BlockPos::new(3, 64, 3);

#[test]
fn a_sign_is_read_from_its_front_within_the_chosen_distance() {
    let content = content();
    let mut world = ClientWorld::default();
    set(&mut world, &content, POS, "strata:oak_sign__south");
    world.show(POS, sign("Auberge"));
    let (front, behind) = (DVec3::new(3.5, 64.5, 8.0), DVec3::new(3.5, 64.5, 0.0));
    let seen = |world: &ClientWorld, eyes, distance| {
        world.written_signs(&content, eyes, distance, 64).len()
    };
    assert_eq!(seen(&world, front, 16), 1);
    assert_eq!(seen(&world, behind, 16), 0, "its back is blank");
    assert_eq!(seen(&world, front, 2), 0, "too far");
    assert_eq!(seen(&world, front, 0), 0, "switched off");
    world.show(POS, sign(""));
    assert_eq!(seen(&world, front, 16), 0);
    world.show(POS, sign("Auberge"));
    set(&mut world, &content, POS, "strata:stone");
    assert_eq!(seen(&world, front, 16), 0, "the sign is gone");
}

#[test]
fn only_the_nearest_signs_are_written_in_a_steady_order() {
    let content = content();
    let mut world = ClientWorld::default();
    for x in 0..10 {
        let pos = BlockPos::new(x, 64, 3);
        set(&mut world, &content, pos, "strata:oak_sign__south");
        world.show(pos, sign(&x.to_string()));
    }
    let names = |x: f64| -> Vec<String> {
        let eyes = DVec3::new(x, 64.5, 5.0);
        (world.written_signs(&content, eyes, 16, 3).iter())
            .map(|face| face.text.0[0].clone())
            .collect()
    };
    assert_eq!(names(0.0), ["0", "1", "2"]);
    assert_eq!(names(9.0), ["7", "8", "9"]);
    assert_eq!(names(5.6), names(5.4), "the same signs in the same order");
}

#[test]
fn things_stand_on_the_shelf_in_order_against_the_wall() {
    let content = content();
    let mut world = ClientWorld::default();
    set(&mut world, &content, POS, "strata:oak_shelf");
    let form = content
        .blocks
        .get(world.block_at(POS))
        .unwrap()
        .form
        .unwrap();
    assert_eq!(form.back(), Some(Face::North));
    let apple = content.items.key(&"strata:apple".parse().unwrap());
    let items = vec![apple, None, apple, apple];
    world.show(POS, Some(BlockDisplay::Items(items)));
    let shown = world.shown_items(&content, DVec3::new(3.0, 64.0, 5.0), 16);
    let at: Vec<DVec3> = shown.iter().map(|(_, place, _)| place.origin).collect();
    assert_eq!(at.len(), 2, "three places, one of them empty");
    assert!((at[0].x - (3.0 + 1.0 / 6.0)).abs() < 1e-9);
    assert!((at[1].x - (3.0 + 5.0 / 6.0)).abs() < 1e-9);
    assert!(at.iter().all(|p| p.y == 64.4375 && p.z == 3.25));
    let far = world.shown_items(&content, DVec3::new(3.0, 64.0, 40.0), 16);
    assert!(far.is_empty());
}

#[test]
fn a_column_gone_or_sent_again_forgets_what_it_showed() {
    let content = content();
    let mut world = ClientWorld::default();
    world.show(POS, sign("nowhere"));
    set(&mut world, &content, POS, "strata:oak_sign__south");
    let eyes = DVec3::new(3.5, 64.5, 6.0);
    assert!(
        world.written_signs(&content, eyes, 16, 64).is_empty(),
        "no column then"
    );
    world.show(POS, sign("Auberge"));
    world.remove(POS.column());
    set(&mut world, &content, POS, "strata:oak_sign__south");
    assert!(world.written_signs(&content, eyes, 16, 64).is_empty());
}

#[test]
fn every_potted_plant_has_its_model() {
    let content = content();
    let models = crate::models::ModelLibrary::from_content(&content);
    assert!(content.potted_plants().len() > 5);
    for &item in content.potted_plants() {
        let radius = models.radius(ModelKind::Potted(item)).unwrap();
        assert!(radius > 0.2 && radius < 1.0, "{item:?}");
    }
}

#[test]
fn banners_show_known_patterns_from_their_front_the_nearest_first() {
    let content = content();
    let mut world = ClientWorld::default();
    let layer = |pattern: &str| BannerLayer {
        pattern: pattern.parse().unwrap(),
        dye: "strata:blue".parse().unwrap(),
    };
    let layers = BannerLayers(vec![layer("strata:cross"), layer("gone:shape")]);
    let banner = Some(BlockDisplay::Banner(layers));
    let next = POS.neighbour(Face::East);
    for pos in [POS, next] {
        set(&mut world, &content, pos, "strata:red_banner__south");
        world.show(pos, banner.clone());
    }
    let front = DVec3::new(3.5, 64.5, 20.0);
    let seen = world.hung_banners(&content, front, 8, 64);
    assert_eq!(seen.len(), 2, "seen from further than writing");
    assert_eq!(seen[0].layers.len(), 1, "the unknown pattern is left out");
    assert_eq!(world.hung_banners(&content, front, 8, 1).len(), 1);
    assert!(world.hung_banners(&content, front, 0, 64).is_empty(), "off");
    let behind = DVec3::new(3.5, 64.5, -4.0);
    assert!(world.hung_banners(&content, behind, 8, 64).is_empty());
    set(&mut world, &content, next, "strata:stone");
    assert_eq!(world.hung_banners(&content, front, 8, 64).len(), 1);
}
