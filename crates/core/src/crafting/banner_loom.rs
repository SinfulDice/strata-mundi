//! The banner loom: a banner, a dye, and a pattern chosen in the list give the banner one
//! more layer; a plain banner of the same colour laid beside takes a copy instead.

use super::{into_cursor, into_inventory};
use crate::banner::{BannerLayer, Banners, MAX_BANNER_LAYERS};
use crate::inventory::ItemRules;
use crate::inventory::{Click, CraftGrid, ItemStack, Window, clear_empty};

pub const LOOM_BANNER: usize = 0;
pub const LOOM_DYE: usize = 1;
/// A plain banner, to copy the first one on.
pub const LOOM_COPY: usize = 2;
/// Banners made in one shift click at most.
const MAX_REPEATS: u32 = 64;

/// What each pattern would give with the banner and the dye laid; nothing when they are
/// missing or the banner is full.
pub fn loom_choices(banners: &Banners, grid: &CraftGrid) -> Vec<(u16, ItemStack)> {
    (0..banners.patterns().len())
        .filter_map(|index| u16::try_from(index).ok())
        .filter_map(|index| Some((index, layered(banners, grid, index)?)))
        .collect()
}

/// What taking the result gives now.
pub fn loom_result(banners: &Banners, grid: &CraftGrid, choice: Option<u16>) -> Option<ItemStack> {
    if grid.slots.get(LOOM_COPY).is_some() {
        return copied(banners, grid);
    }
    layered(banners, grid, choice?)
}

fn copied(banners: &Banners, grid: &CraftGrid) -> Option<ItemStack> {
    let (model, plain) = (grid.slots.get(LOOM_BANNER)?, grid.slots.get(LOOM_COPY)?);
    let layers = banners.of_stack(model);
    let fits = plain.item == model.item && !layers.is_empty() && plain.data.is_empty();
    fits.then(|| with_layers(plain, |stack| layers.write_to(&mut stack.data)))
}

fn layered(banners: &Banners, grid: &CraftGrid, choice: u16) -> Option<ItemStack> {
    let banner = grid.slots.get(LOOM_BANNER)?;
    let dye = banners.dye_of(grid.slots.get(LOOM_DYE)?.item)?;
    let pattern = banners.patterns().get(usize::from(choice))?;
    let mut layers = banners.of_stack(banner);
    if !banners.is_banner(banner.item) || layers.0.len() >= MAX_BANNER_LAYERS {
        return None;
    }
    layers.0.push(BannerLayer {
        pattern: pattern.id.clone(),
        dye: dye.clone(),
    });
    Some(with_layers(banner, |stack| {
        layers.write_to(&mut stack.data)
    }))
}

fn with_layers(stack: &ItemStack, write: impl FnOnce(&mut ItemStack)) -> ItemStack {
    let mut one = ItemStack {
        count: 1,
        ..stack.clone()
    };
    write(&mut one);
    one
}

/// A click on the result: how many banners were made.
pub fn take_loom(
    window: &mut Window<'_>,
    banners: &Banners,
    choice: Option<u16>,
    click: Click,
    rules: &impl ItemRules,
) -> u32 {
    let repeats = match click {
        Click::Primary | Click::Secondary => 1,
        Click::Transfer => MAX_REPEATS,
        _ => 0,
    };
    let mut times = 0;
    while times < repeats {
        let result = (window.craft.as_deref()).and_then(|grid| loom_result(banners, grid, choice));
        let Some(result) = result else {
            break;
        };
        let placed = match click {
            Click::Transfer => into_inventory(window, result, rules),
            _ => into_cursor(window, result, rules),
        };
        if !placed {
            break;
        }
        consume(window);
        times += 1;
    }
    times
}

/// Copying uses the plain banner only; a layer uses the banner and the dye.
fn consume(window: &mut Window<'_>) {
    let Some(grid) = window.craft.as_deref_mut() else {
        return;
    };
    let used: &[usize] = match grid.slots.get(LOOM_COPY) {
        Some(_) => &[LOOM_COPY],
        None => &[LOOM_BANNER, LOOM_DYE],
    };
    for &cell in used {
        if let Some(slot) = grid.slots.slots.get_mut(cell) {
            if let Some(stack) = slot.as_mut() {
                stack.count = stack.count.saturating_sub(1);
            }
            clear_empty(slot);
        }
    }
}

#[cfg(test)]
#[path = "banner_loom_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;
