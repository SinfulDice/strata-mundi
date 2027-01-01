//! A very simple player: it stands where it is and strikes who is within reach, or shoots
//! from afar if it has a bow. Neither quick nor sure, it never dodges nor draws back; away
//! from home, it goes to who hurts it from afar.

use super::Wilds;
use crate::ecs::Entity;
use glam::DVec3;
use strata_core::content::{Content, ItemId};
use strata_core::inventory::{ARMOR, ItemStack};
use strata_core::mind::{Noise, in_cone};
use strata_core::physics::{GRAVITY, MoveInput};
use strata_core::rng::Rng;
use strata_core::survival::engine;

const SWORD: &str = "strata:iron_sword";
const BOW: &str = "strata:bow";
const ARROWS: (&str, u16) = ("strata:arrow", 64);
const QUIVER: std::ops::Range<usize> = 9..13;
/// Slots of the sword and the bow.
const HANDS: (usize, usize) = (0, 1);
const PLATES: [&str; 4] = ["helmet", "chestplate", "leggings", "boots"];
/// Between two blows, in ticks: the sword is at full strength after 13.
const CHARGE: u64 = 16;
/// Ticks a bow is drawn, a little more than it needs, and rest before the next arrow.
const DRAWN: u64 = 25;
const NOCKED: u64 = 8;
/// What the speed and the weight of an arrow are to who aims, and by how much they miss, in
/// radians.
const ARROW: (f64, f64) = (42.0, GRAVITY * 0.5);
const UNSURE: f32 = 0.05;
/// Ticks to turn to another monster.
const REACTION: u64 = 12;
/// Share of the blows that miss.
const MISSED: f32 = 0.35;
/// How far it strikes, notices a monster with a sword, then with a bow (in blocks), and what
/// it sees (in degrees).
const ARM: f64 = 3.0;
const NOTICED: (f64, f64) = (14.0, 20.0);
const SEEN: f64 = 100.0;
/// Between two looks around, and two blocks it mines, in ticks.
const GLANCE: u64 = 40;
const MINED: u64 = 30;
/// What is eaten when hungry enough to stop healing: some bread.
const MEAL: (f32, f32) = (18.0, 20.0);
/// Ticks it goes after a monster out of reach once hurt.
const ANGER: u64 = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Armour {
    None,
    Iron,
    Diamond,
}

/// Without any, the player does nothing at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arms {
    None,
    /// Of iron.
    Sword,
    /// From afar, and the same sword at arm's length.
    Bow,
}

/// What the player is doing with its hands.
pub(super) struct Hands {
    arms: Arms,
    /// It goes to who hurts it from afar.
    roams: bool,
    /// It breaks blocks when nobody is there.
    mines: bool,
    target: Option<Entity>,
    /// The tick of the next blow, or of the next arrow drawn.
    ready: u64,
    drawn: Option<u64>,
    health: f32,
    /// Until this tick, it goes after who it can not reach.
    angry: u64,
    luck: Rng,
}

impl Hands {
    pub fn new(arms: Arms, (roams, mines): (bool, bool), seed: u64) -> Self {
        Self {
            arms,
            roams,
            mines,
            target: None,
            ready: 0,
            drawn: None,
            health: 0.0,
            angry: 0,
            luck: Rng::new(seed),
        }
    }
}

fn armour(armour: Armour) -> Option<[String; 4]> {
    let metal = match armour {
        Armour::None => return None,
        Armour::Iron => "iron",
        Armour::Diamond => "diamond",
    };
    Some(PLATES.map(|piece| format!("strata:{metal}_plate_{piece}")))
}

impl Wilds {
    pub(super) fn equip(&mut self, content: &Content, worn: Armour, arms: Arms) {
        let item = |name: &str| -> Option<ItemId> { content.items.key(&name.parse().ok()?) };
        let mut inventory = self.game.inventory();
        let mut put = |index: usize, name: &str, count: u16| {
            let stack = item(name).map(|item| ItemStack::new(item, count, &content.items));
            if let Some(slot) = inventory.slots.slots.get_mut(index) {
                *slot = stack;
            }
        };
        if arms != Arms::None {
            put(HANDS.0, SWORD, 1);
        }
        if arms == Arms::Bow {
            put(HANDS.1, BOW, 1);
            QUIVER.for_each(|slot| put(slot, ARROWS.0, ARROWS.1));
        }
        if let Some(pieces) = armour(worn) {
            (ARMOR.zip(pieces)).for_each(|(index, name)| put(index, &name, 1));
        }
        inventory.selected = 0;
        self.game.set_inventory(inventory);
    }

    pub(super) fn act(&mut self, hands: &mut Hands) {
        if hands.arms == Arms::None {
            return;
        }
        self.eat();
        if self.game.is_under_water(&self.loader) {
            return self.swim_up();
        }
        self.fight(hands);
    }

    fn fight(&mut self, hands: &mut Hands) {
        let Some(eyes) = self.game.player_body().map(|body| body.eyes()) else {
            return;
        };
        let (tick, look) = (self.game.tick, self.game.look());
        let health = self.health();
        let struck = health < hands.health;
        hands.health = health;
        if struck {
            hands.angry = tick + ANGER;
        }
        let noticed = match hands.arms {
            Arms::Bow => NOTICED.1,
            _ => NOTICED.0,
        };
        let away = |entity: Entity| {
            let body = self.game.ecs.bodies.get(entity)?;
            let to = body.position + DVec3::Y * (body.stature.height / 2.0) - eyes;
            let known = hands.target == Some(entity) || struck || in_cone(to, look, SEEN);
            (known && to.length() < noticed).then_some((to, entity))
        };
        let monsters = self.game.ecs.mobs.iter();
        let nearest = monsters
            .filter(|(_, mob)| self.is_monster(mob))
            .filter_map(|(entity, _)| away(entity))
            .min_by(|a, b| a.0.length().total_cmp(&b.0.length()));
        let Some((to, entity)) = nearest else {
            return self.idle(hands, look);
        };
        if hands.target != Some(entity) {
            hands.target = Some(entity);
            hands.ready = hands.ready.max(tick + REACTION);
        }
        let pitch = (to.y / to.length().max(0.1)).asin() as f32;
        let look = [to.x.atan2(-to.z) as f32, pitch];
        if to.length() > ARM && hands.arms == Arms::Bow && self.sees(eyes, entity) {
            return self.shoot(hands, to, look);
        }
        self.game.take_in_hand(HANDS.0);
        hands.drawn = None;
        self.game.set_look(look);
        if hands.roams && to.length() > ARM && tick < hands.angry {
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

    /// Looks around; in a cave, mines.
    fn idle(&mut self, hands: &mut Hands, look: [f32; 2]) {
        (hands.target, hands.drawn) = (None, None);
        let tick = self.game.tick;
        if tick.is_multiple_of(GLANCE) {
            self.game.set_look([look[0] + 1.6, 0.0]);
        }
        if hands.mines
            && tick.is_multiple_of(MINED)
            && let Some(at) = self.place(self.game.player)
        {
            self.game.make_noise(Noise::Break, at, self.game.player);
        }
    }

    fn sees(&self, eyes: DVec3, entity: Entity) -> bool {
        (self.game.ecs.bodies.get(entity))
            .is_some_and(|body| self.game.spots(&self.loader, eyes, body))
    }

    /// Draws, aims over the target for the weight of the arrow, and lets go.
    fn shoot(&mut self, hands: &mut Hands, to: DVec3, look: [f32; 2]) {
        let tick = self.game.tick;
        self.game.take_in_hand(HANDS.1);
        let Some(since) = hands.drawn else {
            self.game.set_look(look);
            if tick >= hands.ready
                && let Some(bow) = self.game.in_hand()
            {
                self.game.draw_bow(bow, HANDS.1);
                hands.drawn = Some(tick);
            }
            return;
        };
        if tick < since + DRAWN {
            return self.game.set_look(look);
        }
        let (speed, weight) = ARROW;
        let drop = weight * (to.length() / speed).powi(2) / 2.0;
        let up = ((to.y + drop) / to.length().max(0.1)).clamp(-1.0, 1.0);
        let mut aside = || hands.luck.signed() * UNSURE;
        let aimed = [look[0] + aside(), up.asin() as f32 + aside()];
        self.game.set_look(aimed);
        self.game.loose();
        (hands.drawn, hands.ready) = (None, tick + NOCKED);
    }

    pub(super) fn health(&self) -> f32 {
        let health = self.game.ecs.healths.get(self.game.player);
        health.map_or(0.0, |health| health.current)
    }

    pub(super) fn told(&self, statistic: &'static str) -> u64 {
        (self.game.statistics()).get(&engine(statistic))
    }

    fn swim_up(&mut self) {
        let input = MoveInput {
            jump: true,
            ..MoveInput::default()
        };
        self.game.queue_input(self.game.tick as u32, input);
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
