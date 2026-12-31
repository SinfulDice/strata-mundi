//! A whole night of survival played by a very simple player, to balance how many monsters
//! come: it stands where it is, and strikes who is within reach or does nothing. Away from
//! home, it goes to who shoots at it.

use super::Wilds;
use crate::ecs::Entity;
use crate::game::Game;
use glam::DVec3;
use strata_core::content::{BlockId, Content, ItemId};
use strata_core::coords::BlockPos;
use strata_core::dimension::DimensionId;
use strata_core::inventory::{ARMOR, ItemStack};
use strata_core::mind::in_cone;
use strata_core::physics::MoveInput;
use strata_core::rng::Rng;
use strata_core::sky::{DayCycle, Moment};
use strata_core::survival::engine;

const SWORD: &str = "strata:iron_sword";
const PLATES: [&str; 4] = [
    "strata:iron_plate_helmet",
    "strata:iron_plate_chestplate",
    "strata:iron_plate_leggings",
    "strata:iron_plate_boots",
];
/// The camp of someone at home, around where they stand, without a wall.
const HOME: [(i32, i32, &str); 6] = [
    (4, 4, "strata:torch"),
    (-4, 4, "strata:torch"),
    (4, -4, "strata:torch"),
    (-4, -4, "strata:torch"),
    (3, 0, "strata:chest"),
    (-3, 0, "strata:crafting_table"),
];
/// Half the side of the house around that camp, walls included, and its height.
const HOUSE: (i32, i32) = (5, 4);
/// Between two blows, in ticks: the sword is at full strength after 13.
const CHARGE: u64 = 16;
/// Ticks to turn to another monster.
const REACTION: u64 = 12;
/// Share of the blows that miss.
const MISSED: f32 = 0.35;
/// How far it strikes, notices a monster (in blocks), and what it sees (in degrees).
const ARM: f64 = 3.0;
const NOTICED: f64 = 14.0;
const SEEN: f64 = 100.0;
/// Between two looks around, in ticks.
const GLANCE: u64 = 40;
/// What is eaten when hungry enough to stop healing: some bread.
const MEAL: (f32, f32) = (18.0, 20.0);
/// Lived before the night, unhurt.
const DAY: u64 = 7200;
/// Ticks it goes after a monster out of reach once hurt.
const ANGER: u64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lodging {
    Wild,
    Camp,
    House,
}

/// What the companions wear, with every upgrade it has room for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Gear {
    #[default]
    None,
    /// Iron, upgrades of the first level.
    Iron,
    /// Diamond, and the best upgrades.
    Diamond,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scene {
    pub armour: bool,
    /// An iron sword, and food; without, the player does nothing at all.
    pub fights: bool,
    pub lodging: Lodging,
    /// World option, in percent.
    pub danger: u16,
    /// The species of the companions that go along.
    pub team: &'static [&'static str],
    pub gear: Gear,
}

#[derive(Debug, Clone, Copy)]
pub struct Outcome {
    /// Minutes until death, if it came.
    pub died: Option<f32>,
    pub lowest: f32,
    /// Health lost, in points.
    pub taken: f32,
    pub kills: u64,
    /// Monsters killed near the player by others, and companions beaten.
    pub helped: u64,
    pub beaten: usize,
    /// The most monsters under the open sky at once, and how many on average there and
    /// under cover.
    pub most: usize,
    pub outside: f32,
    pub covered: f32,
}

/// What the player is doing with its sword.
struct Hands {
    target: Option<Entity>,
    /// The tick of the next blow.
    ready: u64,
    health: f32,
    /// Until this tick, it goes after who it can not reach.
    angry: u64,
    luck: Rng,
}

impl Wilds {
    /// The end of a day, `DAY` ticks of it, then from sunset to sunrise: by then the caves
    /// have the monsters of the day.
    pub fn night(&mut self, content: &Content, scene: Scene) -> Outcome {
        self.game.set_wild_danger(scene.danger);
        // A place like any other, neither the spawn point nor a camp.
        self.game.set_spawn(DVec3::new(4000.0, 100.0, 0.0));
        self.equip(content, scene);
        match scene.lodging {
            Lodging::Wild => {}
            Lodging::Camp => self.settle_down(content),
            Lodging::House => self.move_in(content),
        }
        let terra = "strata:terra".parse().map(DimensionId);
        let cycle = terra.map_or_else(|_| DayCycle::default(), |terra| content.day_cycle(&terra));
        let start = cycle.moment(Moment::Night);
        let end = cycle.next(start, Moment::Day);
        for time in start.saturating_sub(DAY)..start {
            self.game.set_daylight(cycle.daylight(time as f64));
            self.live();
        }
        self.befriend(content, scene.team, scene.gear);
        let told = |game: &Game, stat| game.statistics().get(&engine(stat));
        let before = ["damage_taken", "mob_kills"].map(|stat| told(&self.game, stat));
        let mut seconds = 0.0;
        let mut outcome = Outcome {
            died: None,
            lowest: f32::MAX,
            taken: 0.0,
            kills: 0,
            helped: 0,
            beaten: 0,
            most: 0,
            outside: 0.0,
            covered: 0.0,
        };
        let mut hands = Hands {
            target: None,
            ready: 0,
            health: 0.0,
            angry: 0,
            luck: Rng::new(start),
        };
        for time in start..end {
            self.game.set_daylight(cycle.daylight(time as f64));
            if scene.fights {
                self.fight(&mut hands, scene.lodging == Lodging::Wild);
                self.eat();
            }
            let near = self.monsters_near();
            self.game.tick(&mut self.loader);
            self.game.take_messages();
            let fell = |entity: &&Entity| self.game.ecs.mobs.get(**entity).is_none();
            outcome.helped += near.iter().filter(fell).count() as u64;
            let player = self.game.player;
            let health = (self.game.ecs.healths.get(player)).map_or(0.0, |health| health.current);
            outcome.lowest = outcome.lowest.min(health);
            if time % 20 == 0 {
                let census = self.census();
                outcome.most = outcome.most.max(census.outside);
                outcome.outside += census.outside as f32;
                outcome.covered += (census.monsters - census.outside) as f32;
                seconds += 1.0;
            }
            if self.game.is_dead() || health <= 0.0 {
                outcome.died = Some((time - start) as f32 / 1200.0);
                break;
            }
        }
        // Kept in tenths of a point.
        outcome.taken = (told(&self.game, "damage_taken") - before[0]) as f32 / 10.0;
        outcome.kills = told(&self.game, "mob_kills") - before[1];
        outcome.helped = outcome.helped.saturating_sub(outcome.kills);
        outcome.beaten = self.game.beaten_companions();
        outcome.outside /= f32::max(seconds, 1.0);
        outcome.covered /= f32::max(seconds, 1.0);
        outcome
    }

    fn equip(&mut self, content: &Content, scene: Scene) {
        let item = |name: &str| -> Option<ItemId> { content.items.key(&name.parse().ok()?) };
        let mut inventory = self.game.inventory();
        let mut put = |index: usize, name: &str| {
            let stack = item(name).map(|item| ItemStack::new(item, 1, &content.items));
            if let Some(slot) = inventory.slots.slots.get_mut(index) {
                *slot = stack;
            }
        };
        if scene.fights {
            put(0, SWORD);
        }
        if scene.armour {
            ARMOR.zip(PLATES).for_each(|(index, name)| put(index, name));
        }
        inventory.selected = 0;
        self.game.set_inventory(inventory);
    }

    fn settle_down(&mut self, content: &Content) {
        let Some(feet) = self
            .game
            .player_body()
            .map(|body| body.position.floor().as_ivec3())
        else {
            return;
        };
        for (x, z, name) in HOME {
            let block = (name.parse().ok()).and_then(|name| content.blocks.key(&name));
            let free = |y: &i32| {
                let block = self.loader.block(BlockPos::new(feet.x + x, *y, feet.z + z));
                block.is_some_and(|block| self.game.rules.shape(block).is_empty())
            };
            let ground = (feet.y - 6..feet.y + 6).find(free);
            if let (Some(block), Some(y)) = (block, ground) {
                self.loader
                    .set_block(BlockPos::new(feet.x + x, y, feet.z + z), block);
            }
        }
    }

    /// The same camp in a house of planks, its door shut.
    fn move_in(&mut self, content: &Content) {
        let id = "strata:oak_planks".parse().ok();
        let planks = id.and_then(|id| content.blocks.key(&id));
        let feet = self.game.player_body().map(|body| body.position.floor());
        let (Some(planks), Some(feet)) = (planks, feet) else {
            return;
        };
        let (feet, (side, height)) = (feet.as_ivec3(), HOUSE);
        for x in -side..=side {
            for z in -side..=side {
                for y in -1..=height {
                    let wall = x.abs() == side || z.abs() == side || y == -1 || y == height;
                    let at = BlockPos::new(feet.x + x, feet.y + y, feet.z + z);
                    let block = if wall { planks } else { BlockId::AIR };
                    self.loader.set_block(at, block);
                }
            }
        }
        for (up, half) in [(0, ""), (1, "_upper")] {
            let name = format!("strata:oak_door__west{half}").parse().ok();
            if let Some(half) = name.and_then(|name| content.blocks.key(&name)) {
                let at = BlockPos::new(feet.x + side, feet.y + up, feet.z);
                self.loader.set_block(at, half);
            }
        }
        self.settle_down(content);
    }

    /// Strikes the nearest monster it has noticed, as someone neither quick nor sure: it
    /// takes a moment to turn to another, and misses now and then.
    fn fight(&mut self, hands: &mut Hands, roams: bool) {
        let Some(eyes) = self.game.player_body().map(|body| body.eyes()) else {
            return;
        };
        let (tick, look) = (self.game.tick, self.game.look());
        let health = (self.game.ecs.healths.get(self.game.player)).map_or(0.0, |h| h.current);
        let struck = health < hands.health;
        hands.health = health;
        if struck {
            hands.angry = tick + ANGER;
        }
        let away = |entity: Entity| {
            let body = self.game.ecs.bodies.get(entity)?;
            let to = body.position + DVec3::Y - eyes;
            let known = hands.target == Some(entity) || struck || in_cone(to, look, SEEN);
            (known && to.length() < NOTICED).then_some((to, entity))
        };
        let monsters = self.game.ecs.mobs.iter();
        let nearest = monsters
            .filter(|(_, mob)| self.is_monster(mob))
            .filter_map(|(entity, _)| away(entity))
            .min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
        let Some((to, entity)) = nearest else {
            hands.target = None;
            // Looks around.
            if tick.is_multiple_of(GLANCE) {
                self.game.set_look([look[0] + 1.6, 0.0]);
            }
            return;
        };
        if hands.target != Some(entity) {
            hands.target = Some(entity);
            hands.ready = hands.ready.max(tick + REACTION);
        }
        let pitch = (to.y / to.length().max(0.1)).asin() as f32;
        let look = [to.x.atan2(-to.z) as f32, pitch];
        self.game.set_look(look);
        if roams && to.length() > ARM && tick < hands.angry {
            self.go_on(look);
        }
        if tick < hands.ready || to.length() > ARM {
            return;
        }
        hands.ready = tick + CHARGE;
        if hands.luck.unit() >= MISSED {
            self.game.attack_entity(&self.loader, entity.net());
        }
    }

    /// Ahead, over what stops it.
    fn go_on(&mut self, look: [f32; 2]) {
        let slow =
            (self.game.player_body()).is_some_and(|body| body.velocity.with_y(0.0).length() < 1.0);
        let input = MoveInput {
            wish: [0.0, 1.0],
            yaw: look[0],
            pitch: look[1],
            jump: slow,
            ..MoveInput::default()
        };
        self.game.queue_input(self.game.tick as u32, input);
    }

    fn eat(&mut self) {
        if let Some(needs) = self.game.ecs.needs.get_mut(self.game.player)
            && needs.food < MEAL.0
        {
            needs.food = MEAL.1;
        }
    }
}
