use super::*;
use crate::banner::BannerLayers;
use crate::content::{Content, ItemId};
use crate::families::tests::base as test_content;
use crate::inventory::PlayerInventory;

fn item(name: &str) -> ItemId {
    let content = test_content();
    let id = format!("strata:{name}").parse().unwrap();
    content.items.key(&id).unwrap_or_else(|| panic!("{name}"))
}

fn stack(content: &Content, name: &str, count: u16) -> ItemStack {
    ItemStack::new(item(name), count, &content.items)
}

/// Works at the loom; gives the banners made.
fn work(
    grid: &mut CraftGrid,
    player: &mut PlayerInventory,
    choice: Option<u16>,
    click: Click,
) -> u32 {
    let content = test_content();
    let mut window = Window {
        player,
        open: None,
        craft: Some(grid),
        policy: None,
    };
    take_loom(&mut window, &content.banners, choice, click, &content.items)
}

#[test]
fn a_layer_costs_one_banner_and_one_dye_up_to_six() {
    let content = test_content();
    assert!(content.banners.patterns().len() >= 12);
    let mut grid = CraftGrid::loom();
    let mut player = PlayerInventory::default();
    grid.slots.slots[LOOM_BANNER] = Some(stack(content, "red_banner", 1));
    for layer in 0..MAX_BANNER_LAYERS {
        grid.slots.slots[LOOM_DYE] = Some(stack(content, "blue_dye", 2));
        assert_eq!(work(&mut grid, &mut player, Some(3), Click::Primary), 1);
        assert_eq!(grid.slots.get(LOOM_BANNER), None);
        assert_eq!(grid.slots.get(LOOM_DYE).unwrap().count, 1);
        let made = player.cursor.take().unwrap();
        assert_eq!((made.item, made.count), (item("red_banner"), 1));
        assert_eq!(content.banners.of_stack(&made).0.len(), layer + 1);
        grid.slots.slots[LOOM_BANNER] = Some(made);
    }
    assert!(loom_choices(&content.banners, &grid).is_empty(), "full");
    assert_eq!(work(&mut grid, &mut player, Some(3), Click::Primary), 0);
    assert_eq!(grid.slots.get(LOOM_DYE).unwrap().count, 1);
}

#[test]
fn a_copy_uses_a_plain_banner_of_the_same_colour() {
    let content = test_content();
    let mut grid = CraftGrid::loom();
    let mut player = PlayerInventory::default();
    grid.slots.slots[LOOM_BANNER] = Some(stack(content, "red_banner", 1));
    grid.slots.slots[LOOM_DYE] = Some(stack(content, "blue_dye", 1));
    work(&mut grid, &mut player, Some(0), Click::Primary);
    let model = player.cursor.take().unwrap();
    grid.slots.slots[LOOM_BANNER] = Some(model.clone());
    grid.slots.slots[LOOM_COPY] = Some(stack(content, "blue_banner", 3));
    assert_eq!(work(&mut grid, &mut player, None, Click::Primary), 0);
    grid.slots.slots[LOOM_COPY] = Some(stack(content, "red_banner", 3));
    assert_eq!(work(&mut grid, &mut player, None, Click::Transfer), 3);
    assert_eq!(grid.slots.get(LOOM_COPY), None);
    assert_eq!(grid.slots.get(LOOM_BANNER), Some(&model), "the model stays");
    let copies: u16 = (player.slots.slots.iter().flatten())
        .filter(|made| made.stacks_with(&model))
        .map(|made| made.count)
        .sum();
    assert_eq!(copies, 3);
}

#[test]
fn nothing_comes_out_of_wrong_cells_or_choices() {
    let content = test_content();
    let mut player = PlayerInventory::default();
    for (first, second, choice) in [
        ("red_banner", "blue_dye", Some(9999)),
        ("red_banner", "blue_dye", None),
        ("red_banner", "stick", Some(0)),
        ("red_wool", "blue_dye", Some(0)),
    ] {
        let mut grid = CraftGrid::loom();
        grid.slots.slots[LOOM_BANNER] = Some(stack(content, first, 1));
        grid.slots.slots[LOOM_DYE] = Some(stack(content, second, 1));
        let before = grid.clone();
        assert_eq!(work(&mut grid, &mut player, choice, Click::Primary), 0);
        assert_eq!(grid, before);
    }
}

/// A forged or outdated list is cut to what the packs know.
#[test]
fn layers_read_back_are_known_and_bounded() {
    let content = test_content();
    let layer = |pattern: &str, dye: &str| BannerLayer {
        pattern: pattern.parse().unwrap(),
        dye: dye.parse().unwrap(),
    };
    let mut forged = vec![
        layer("strata:nope", "strata:red"),
        layer("strata:cross", "a:b"),
    ];
    forged.extend(vec![layer("strata:cross", "strata:red"); 50]);
    let mut banner = stack(content, "red_banner", 1);
    BannerLayers(forged).write_to(&mut banner.data);
    let read = content.banners.of_stack(&banner);
    assert!(read.0.len() <= MAX_BANNER_LAYERS && !read.is_empty());
    assert!(
        read.0
            .iter()
            .all(|l| *l == layer("strata:cross", "strata:red"))
    );
    let sound = BannerLayers(vec![layer("strata:star", "strata:white")]);
    sound.write_to(&mut banner.data);
    assert_eq!(BannerLayers::read_from(&banner.data), sound);
    assert_eq!(
        content.banner_stack_lines(&banner, "fr"),
        ["Étoile (blanc)"]
    );
}
