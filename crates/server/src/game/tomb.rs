//! Gravestones (world option « on death: gravestone »): everything the player carried
//! goes into a stone put down where they died (the nearest free cell, above any liquid),
//! with the experience they would have dropped. It cannot be broken outside creative and
//! does not burn; only its owner opens it, and everything goes back to the slots it came
//! from when they are free (the rest to the inventory, then to the ground).

use super::Game;
use crate::game::BlockEntity;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::BlockId;
use strata_core::coords::{BlockPos, WORLD_HEIGHT};
use strata_core::id::Identifier;
use strata_core::inventory::{Container, DataValue, ItemStack, PLAYER_SLOTS, PlayerInventory};
use strata_core::updates::BlockChange;
use strata_protocol::ServerMessage;
use strata_protocol::commands::Feedback;

/// Who a gravestone belongs to. One local player for now; multiplayer (v1.0) names its
/// players.
pub(super) const LOCAL_PLAYER: &str = "local";
/// Slots saved in gravestones from before they told how many the player had.
const OLD_SLOTS: i64 = 47;
/// How far around the place of death a free cell is looked for, in blocks.
const SEARCH_RADIUS: i32 = 2;

fn owner_key() -> Identifier {
    strata_core::survival::engine("owner")
}

fn experience_key() -> Identifier {
    strata_core::survival::engine("experience")
}

/// How many of its first cells were slots of the player; the others held loose stacks.
fn slots_key() -> Identifier {
    strata_core::survival::engine("slots")
}

impl Game {
    /// Puts everything the player carries (and `extra`) into a gravestone near
    /// `position` (none when there is nothing to keep); gives `extra` back when there is
    /// no gravestone or no room for one.
    pub(super) fn bury(
        &mut self,
        loader: &mut ColumnLoader,
        extra: Vec<ItemStack>,
        position: DVec3,
        changes: &mut Vec<BlockChange>,
    ) -> Result<Option<BlockPos>, Vec<ItemStack>> {
        if extra.is_empty() && !self.has_belongings() {
            return Ok(None);
        }
        let tomb = self.rules.gravestone();
        let Some((tomb, pos)) = tomb.zip(self.grave_cell(loader, position)) else {
            return Err(extra);
        };
        let carried = self
            .with_inventory(|inventory, _| {
                let slots = std::mem::replace(&mut inventory.slots, Container::new(PLAYER_SLOTS));
                (slots, inventory.cursor.take())
            })
            .unwrap_or_default();
        let (mut container, cursor) = carried;
        container
            .slots
            .extend(cursor.into_iter().chain(extra).map(Some));
        let points = self
            .experience(self.player)
            .death_drop(&self.rules.experience);
        self.set_experience(self.player, Default::default());
        let mut entity = BlockEntity {
            container,
            ..BlockEntity::default()
        };
        let data = &mut entity.data.0;
        data.insert(owner_key(), DataValue::Text(LOCAL_PLAYER.to_owned()));
        data.insert(experience_key(), DataValue::Int(i64::from(points)));
        data.insert(slots_key(), DataValue::Int(PLAYER_SLOTS as i64));
        self.set_block(loader, pos, tomb, changes);
        self.block_entities.insert(pos, entity);
        let args = [("x", pos.x), ("y", pos.y), ("z", pos.z)].map(|(k, v)| (k, v.to_string()));
        self.messages
            .push(ServerMessage::Notice(Feedback::ok("death-tomb", &args)));
        Ok(Some(pos))
    }

    /// Something to lose: an item carried or experience that would drop.
    fn has_belongings(&self) -> bool {
        let points = (self.experience(self.player)).death_drop(&self.rules.experience);
        let carries = self
            .ecs
            .inventories
            .get(self.player)
            .is_some_and(|inventory| {
                inventory.cursor.is_some() || inventory.slots.slots.iter().any(Option::is_some)
            });
        carries || points > 0
    }

    /// A gravestone broken in creative leaves its experience as orbs.
    pub(super) fn spill_grave_xp(&mut self, entity: &BlockEntity, pos: BlockPos) {
        if let Some(DataValue::Int(points)) = entity.data.0.get(&experience_key()) {
            let centre = DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
            let points = u32::try_from(*points).unwrap_or(0);
            self.spawn_xp(points, centre + 0.5);
        }
    }

    /// The free cell nearest `position`: around it at its height, one above, one below,
    /// then up the columns (out of lava, water or the void).
    fn grave_cell(&self, loader: &ColumnLoader, position: DVec3) -> Option<BlockPos> {
        let y = (position.y.floor() as i32).clamp(1, WORLD_HEIGHT - 2);
        let (x, z) = (position.x.floor() as i32, position.z.floor() as i32);
        let free = |pos: BlockPos| {
            pos.is_valid(self.border)
                && loader.block(pos).is_some_and(|block| {
                    (block == BlockId::AIR || self.rules.is_replaceable(block))
                        && self.rules.liquid(block).is_none()
                })
        };
        let rings = (0..=SEARCH_RADIUS).flat_map(|r| {
            (-r..=r)
                .flat_map(move |dx| (-r..=r).map(move |dz| (dx, dz)))
                .filter(move |(dx, dz)| dx.abs().max(dz.abs()) == r)
        });
        let rings: Vec<(i32, i32)> = rings.collect();
        let near = [0, 1, -1].into_iter().flat_map(|dy| {
            let ring = rings.clone();
            ring.into_iter()
                .map(move |(dx, dz)| BlockPos::new(x + dx, y + dy, z + dz))
        });
        let up = rings.iter().flat_map(|&(dx, dz)| {
            (y..WORLD_HEIGHT - 1).map(move |y| BlockPos::new(x + dx, y, z + dz))
        });
        near.chain(up).find(|&pos| free(pos))
    }

    /// Right click on a gravestone: its owner gets everything back; `None` if it is no
    /// gravestone.
    pub(super) fn open_grave(
        &mut self,
        loader: &mut ColumnLoader,
        pos: BlockPos,
    ) -> Option<Vec<BlockChange>> {
        let mut changes = Vec::new();
        let sneaking = (self.ecs.controls.get(self.player)).is_some_and(|c| c.sneaking);
        let grave =
            self.rules.gravestone().is_some() && loader.block(pos) == self.rules.gravestone();
        if !grave || sneaking {
            return None;
        }
        if !self.in_reach(pos) || !self.take_action() {
            return Some(changes);
        }
        let owned = (self.block_entities.get(&pos))
            .and_then(|entity| entity.data.0.get(&owner_key()))
            == Some(&DataValue::Text(LOCAL_PLAYER.to_owned()));
        if !owned {
            self.messages.push(ServerMessage::Notice(Feedback::error(
                "tomb-not-yours",
                &[],
            )));
            return Some(changes);
        }
        let Some(entity) = self.block_entities.remove(&pos) else {
            return Some(changes);
        };
        self.set_block(loader, pos, BlockId::AIR, &mut changes);
        self.restore_from_grave(entity, pos);
        Some(changes)
    }

    fn restore_from_grave(&mut self, entity: BlockEntity, pos: BlockPos) {
        let points = match entity.data.0.get(&experience_key()) {
            Some(DataValue::Int(points)) => u32::try_from(*points).unwrap_or(0),
            _ => 0,
        };
        let slots = match entity.data.0.get(&slots_key()) {
            Some(DataValue::Int(slots)) => *slots,
            _ => OLD_SLOTS,
        };
        let slots = usize::try_from(slots).unwrap_or(0);
        let left = self
            .with_inventory(|inventory, rules| {
                let mut left = Vec::new();
                for (index, stack) in entity.container.slots.into_iter().enumerate() {
                    let Some(stack) = stack else { continue };
                    let slot = (inventory.slots.slots.get_mut(index)).filter(|_| index < slots);
                    match slot {
                        Some(slot @ None) if PlayerInventory::accepts(index, &stack, rules) => {
                            *slot = Some(stack);
                        }
                        _ => left.push(stack),
                    }
                }
                left.into_iter()
                    .filter_map(|stack| inventory.give(stack, rules))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let centre = DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
        self.spill(left, centre + DVec3::new(0.5, 0.0, 0.5));
        self.grant_xp(self.player, points);
        self.messages
            .push(ServerMessage::Notice(Feedback::ok("tomb-recovered", &[])));
    }
}
