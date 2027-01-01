//! A screen drawn over a capture, without a server: what the player has is given.

use crate::camera::Camera;
use crate::gameplay::Gameplay;
use crate::interaction::BlockInfo;
use crate::mesh_scheduler::MeshScheduler;
use crate::mesher::{BlockTable, MeshOptions};
use crate::render::{Gpu, OFFSCREEN_FORMAT, OffscreenTarget};
use crate::screens::{Screens, SkinTab, UiFrame};
use crate::settings::{Lighting, Settings};
use crate::skins::Wardrobe;
use crate::streaming::WorldView;
use crate::ui::UiAssets;
use crate::world::ClientWorld;
use glam::DVec3;
use std::path::PathBuf;
use std::sync::Arc;
use strata_core::companion::Order;
use strata_core::companion_gear::{CreatureStat, Deed, GearBonus};
use strata_core::content::{BlockId, Content, EntityType, EntityTypeId, ItemId, StationDef};
use strata_core::coords::BlockPos;
use strata_core::crafting::loom_result;
use strata_core::inventory::{Container, CraftGrid, ItemStack, PlayerInventory};
use strata_core::light::LightTable;
use strata_protocol::{
    CompanionKey, CompanionSheet, CompanionView, CompanionsView, EffectView, GameMode, MountSheet,
    NetEntity, OpenedContainer, VitalsView, Whereabouts,
};

#[derive(Debug, Clone, PartialEq)]
pub enum ShownMenu {
    Skins(SkinTab),
    /// The inventory, its appearance panel open or not.
    Inventory {
        looks: bool,
    },
    /// The banner loom, with this in its cells.
    Loom(Vec<ItemStack>),
    /// The companions: in the HUD, or in the wheel of orders.
    Companions {
        wheel: bool,
    },
    /// What a mount wears and carries.
    Mount(Vec<ItemStack>),
    /// The collection of heads, those found.
    Heads(Vec<ItemId>),
}

pub struct MenuShot {
    pub menu: ShownMenu,
    pub ui: UiAssets,
    pub settings: Settings,
    /// The skins folder.
    pub skins: PathBuf,
    pub inventory: PlayerInventory,
    /// On the player, whose gauges then show.
    pub effects: Vec<EffectView>,
}

impl MenuShot {
    pub(crate) fn draw(
        &self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: &OffscreenTarget,
        content: &Arc<Content>,
    ) {
        let mut screens = Screens::new(
            gpu,
            OFFSCREEN_FORMAT,
            self.ui.clone(),
            content,
            self.settings.clone(),
            PathBuf::new(),
            Wardrobe::new(self.skins.clone()),
        );
        let mut game = self.game(content);
        match &self.menu {
            ShownMenu::Skins(tab) => screens.show_skins(*tab, content),
            ShownMenu::Inventory { looks } => screens.show_slots(*looks, content),
            ShownMenu::Companions { wheel } => {
                if let Some(game) = &mut game {
                    game.companions = some_companions(content);
                    screens.show_companions(game, *wheel);
                }
            }
            ShownMenu::Mount(stacks) => {
                screens.show_slots(false, content);
                if let Some(game) = &mut game {
                    game.container = harnessed(stacks, content);
                }
            }
            ShownMenu::Heads(found) => {
                screens.show_collection();
                if let Some(game) = &mut game {
                    let names = found
                        .iter()
                        .filter_map(|item| content.items.identifier(*item));
                    game.progress.heads = names.cloned().collect();
                }
            }
            ShownMenu::Loom(cells) => {
                screens.show_slots(false, content);
                if let Some(game) = &mut game {
                    lay_on_loom(game, cells, content);
                }
            }
        }
        let frame = UiFrame {
            encoder,
            view: &target.view,
            size: target.size,
            debug: &[],
            tags: &[],
            subtitles: &[],
        };
        screens.draw(gpu, frame, content, game.as_mut());
    }

    /// Someone with the inventory, in an empty world.
    fn game(&self, content: &Arc<Content>) -> Option<Gameplay> {
        let table = Arc::new(BlockTable::from_content(content));
        let meshing = MeshScheduler::new(table, 1, MeshOptions::default()).ok()?;
        let light = LightTable::from_content(content);
        let world = ClientWorld::default();
        let view = WorldView::new(world, meshing, light, Lighting::Flat).ok()?;
        let camera = Camera::new(DVec3::ZERO, 0.0, 0.0, 70.0);
        let info = BlockInfo::new(Arc::clone(content));
        let mut game = Gameplay::new(view, camera, info, self.settings.controls.clone());
        game.inventory.restore(self.inventory.clone());
        if !self.effects.is_empty() {
            game.set_mode(GameMode::Survival);
            game.vitals.view = Some(hurt(&self.effects));
        }
        Some(game)
    }
}

/// The gauges of someone who has had better days.
fn hurt(effects: &[EffectView]) -> VitalsView {
    VitalsView {
        health: 13.0,
        max_health: 20.0,
        food: Some(15.0),
        max_food: 20.0,
        thirst: Some(12.0),
        max_thirst: 20.0,
        stamina: Some(70.0),
        max_stamina: 100.0,
        effects: effects.to_vec(),
        ..VitalsView::default()
    }
}

/// Three of the species that go along with their owner.
fn some_companions(content: &Content) -> CompanionsView {
    let roles = content.livestock.iter().filter_map(|(kind, raised)| {
        let companion = raised.taming.as_ref()?.companion.as_ref()?;
        Some((*kind, companion.role))
    });
    let mut kinds: Vec<_> = roles.collect();
    kinds.sort_by_key(|(kind, _)| content.entities.identifier(*kind).cloned());
    let orders = [Order::Follow, Order::Defend, Order::StandBack];
    let of = |(index, order): (usize, Order)| {
        let (kind, role) = *kinds.get(index % kinds.len().max(1))?;
        Some(CompanionView {
            key: CompanionKey::Here(NetEntity(index as u64)),
            kind,
            role,
            health: 100 - 30 * index as u8,
            order,
            whereabouts: Whereabouts::Here,
        })
    };
    CompanionsView {
        list: orders.into_iter().enumerate().filter_map(of).collect(),
        limit: content.companions.active,
    }
}

/// The first species that wears the first of those pieces, with them and the rest in its bags.
fn harnessed(stacks: &[ItemStack], content: &Content) -> Option<OpenedContainer> {
    let piece = |stack: &ItemStack| content.harnesses.get(&stack.item);
    let place = &stacks.iter().find_map(piece)?.place;
    let mut kinds = content.entities.iter();
    let (kind, _, species) = kinds.find(|(kind, ..)| content.places_of(*kind).contains(place))?;
    let (worn, load): (Vec<_>, Vec<_>) =
        (stacks.iter().cloned()).partition(|stack| piece(stack).is_some());
    let storage: usize = (worn.iter().filter_map(piece))
        .map(|piece| usize::from(piece.storage))
        .sum();
    let bonus = GearBonus::of(worn.iter(), &content.harnesses, &content.upgrades);
    let mut slots: Vec<_> = load.into_iter().map(Some).collect();
    slots.resize(storage, None);
    slots.extend(content.places_of(kind).iter().map(|place| {
        let fits = |stack: &&ItemStack| piece(stack).is_some_and(|piece| piece.place == *place);
        worn.iter().find(fits).cloned()
    }));
    Some(OpenedContainer {
        block: BlockId::AIR,
        pos: BlockPos::new(0, 0, 0),
        contents: Container { slots },
        upgrades_at: storage as u16,
        furnace: None,
        bag: None,
        tank: None,
        mount: Some(match species.mount {
            Some(_) => MountSheet {
                kind,
                speed: Some(9.6),
                jump: None,
                health: Some(24.0),
                companion: None,
            },
            None => some_sheet(kind, species, &bonus),
        }),
    })
}

/// A companion whose speed is still to be found out.
fn some_sheet(kind: EntityTypeId, species: &EntityType, bonus: &GearBonus) -> MountSheet {
    let born = species.mob.as_ref().map_or(1.0, |mob| mob.health);
    let deeds = Deed::ALL.into_iter();
    MountSheet {
        kind,
        speed: None,
        jump: None,
        health: Some(bonus.on(CreatureStat::Health, born).round()),
        companion: Some(CompanionSheet {
            protection: Some(bonus.protection()),
            deeds: deeds
                .filter_map(|deed| Some((deed, Some(deed.value(species, bonus)?))))
                .collect(),
        }),
    }
}

fn lay_on_loom(game: &mut Gameplay, cells: &[ItemStack], content: &Content) {
    let mut grid = CraftGrid::loom();
    for (cell, stack) in grid.slots.slots.iter_mut().zip(cells) {
        *cell = Some(stack.clone());
    }
    let loom = content.blocks.iter();
    let loom = loom.filter(|(_, _, block)| block.station == Some(StationDef::BannerLoom));
    let view = &mut game.crafting.view;
    view.station = loom.map(|(id, ..)| (id, BlockPos::new(0, 0, 0))).next();
    view.side = grid.side;
    view.result = loom_result(&content.banners, &grid, None);
    view.grid = grid.slots;
}
