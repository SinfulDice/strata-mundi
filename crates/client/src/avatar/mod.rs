//! The player as they are seen: their body from outside, their arms from their eyes, and
//! what they hold. Driven by a `PlayerView`, a place and a look, whatever they come from.

mod portrait;
mod posture;
mod shot;
mod show;

pub use portrait::portrait;
pub use posture::{posture_of, stance_of};
pub use shot::{PlayerPose, PlayerShot};
pub use show::Surroundings;

use crate::creatures::{AnimationQuality, Outfit, Posing, Puppet, Worn};
use crate::entities::shortest_turn;
use crate::models::ModelPose;
use glam::DVec3;
use strata_core::content::{Content, EquipSlot, ItemId, RigId, SeenItem};
use strata_core::heads::Head;
use strata_core::rig::Rig;
use strata_protocol::{EntityAction, NetEntity, PlayerView, Posture, SeenWorn, Task};

/// The body turns toward where it goes, at most this far from the look (radians).
const MAX_TWIST: f32 = 0.9;
/// Standing still, the body follows once the head has turned this far.
const IDLE_TWIST: f32 = 0.75;
/// How fast it turns (per second).
const TURN_SPEED: f32 = 10.0;
/// Slower than this (blocks per second), it is not going anywhere.
const MOVING: f64 = 0.4;
/// Moved farther than this in an image, it was teleported.
const TELEPORT: f64 = 4.0;

/// One image of a player.
#[derive(Debug, Clone, Copy)]
pub struct PlayerFrame {
    pub view: PlayerView,
    pub feet: DVec3,
    /// Yaw and pitch, in radians.
    pub look: [f32; 2],
    /// Where the seat faces.
    pub seat_yaw: Option<f32>,
    /// The arms sway with the steps.
    pub sway: bool,
    /// Share the bow in hand is drawn.
    pub tension: Option<f32>,
}

pub struct Avatar {
    body: Puppet,
    hands: Puppet,
    /// What the body, then the arms wear, and what it was made from.
    outfits: [Outfit; 2],
    worn: SeenWorn,
    /// The head of a creature on theirs.
    head: Option<ItemId>,
    /// Other packs came since.
    outdated: bool,
    /// The body's yaw.
    facing: f32,
    feet: Option<DVec3>,
    /// What is seen in the hands, behind what they hold while they change.
    shown: [Option<ItemId>; 2],
    changing: bool,
    tension: Option<f32>,
    clock: f64,
}

impl Default for Avatar {
    fn default() -> Self {
        Self {
            body: Puppet::new(NetEntity(0)),
            hands: Puppet::new(NetEntity(0)),
            outfits: Default::default(),
            worn: Default::default(),
            head: None,
            outdated: false,
            facing: 0.0,
            feet: None,
            shown: [None; 2],
            changing: false,
            tension: None,
            clock: 0.0,
        }
    }
}

/// `BODY_RIG` or `HANDS_RIG`, if the packs have it.
fn rig_of<'a>(content: &'a Content, name: &str) -> Option<(RigId, &'a Rig)> {
    let id = content.rigs.key(&name.parse().ok()?)?;
    Some((id, content.rigs.get(id)?))
}

/// The head of a creature among the pieces worn, and its model.
fn head_of<'a>(
    worn: &[(EquipSlot, SeenItem)],
    content: &'a Content,
) -> Option<(&'a Head, &'a Rig)> {
    let (_, piece) = worn.iter().find(|(slot, _)| *slot == EquipSlot::Head)?;
    content.head_model(piece.item)
}

/// The body's model, if the packs have it.
pub fn body_rig(content: &Content) -> Option<&Rig> {
    Some(rig_of(content, BODY_RIG)?.1)
}

const BODY_RIG: &str = "strata:player";
const HANDS_RIG: &str = "strata:player_hands";

impl Avatar {
    /// A blow given or taken, death.
    pub fn act(&mut self, content: &Content, action: EntityAction) {
        for (puppet, name) in [(&mut self.body, BODY_RIG), (&mut self.hands, HANDS_RIG)] {
            if let Some((_, rig)) = rig_of(content, name) {
                puppet.act(action, rig, self.facing);
            }
        }
    }

    pub fn is_dead(&self) -> bool {
        self.body.is_dying()
    }

    /// The player now looks like `now`, `dt` seconds after the last image.
    /// The option that stills creatures is not for them: their moves tell what they do.
    pub fn advance(&mut self, content: &Content, now: &PlayerFrame, dt: f32) {
        let before = (self.feet)
            .filter(|before| before.distance(now.feet) < TELEPORT)
            .unwrap_or(now.feet);
        if self.feet.is_none() {
            self.facing = now.look[0];
            self.shown = now.view.held;
        }
        self.feet = Some(now.feet);
        self.turn(now, now.feet - before, dt);
        let posing = Posing {
            stance: posture::stance_of(now.view.posture),
            sneaking: now.view.sneaking && now.view.posture == Posture::Standing,
            working: now.view.task == Some(Task::Mining),
            consuming: now.view.task == Some(Task::Consuming),
            drawing: now.view.task == Some(Task::Drawing),
        };
        self.change_items(now.view.held);
        self.tension = now.tension;
        self.dress(content, &now.view);
        self.clock += f64::from(dt);
        let after = ModelPose {
            position: now.feet,
            yaw: self.facing,
            pitch: 0.0,
        };
        let from = ModelPose {
            position: before,
            ..after
        };
        let refresh = AnimationQuality::Full.refresh(0.0);
        let steady = if now.sway { from } else { after };
        for (puppet, name, from) in [
            (&mut self.body, BODY_RIG, from),
            (&mut self.hands, HANDS_RIG, steady),
        ] {
            let Some((_, rig)) = rig_of(content, name) else {
                continue;
            };
            puppet.face(now.look[0], now.look[1]);
            puppet.hold(posing);
            puppet.follow(from, after, f64::from(dt));
            puppet.refresh(rig, refresh, self.facing, self.clock);
        }
    }

    /// The packs changed: what is worn may look otherwise.
    pub fn forget_outfit(&mut self) {
        self.outdated = true;
    }

    fn dress(&mut self, content: &Content, view: &PlayerView) {
        // The dead lose their things before they have fallen.
        let worn = if self.is_dead() { self.worn } else { view.worn };
        if self.worn == worn && !self.outdated {
            return;
        }
        (self.worn, self.outdated) = (worn, false);
        let pieces = PlayerView { worn, ..*view }.worn_pieces();
        self.head = head_of(&pieces, content).map(|(head, _)| head.item);
        for (outfit, name) in self.outfits.iter_mut().zip([BODY_RIG, HANDS_RIG]) {
            if let Some((rig, _)) = rig_of(content, name) {
                let layers = content.worn_looks.over(&pieces, rig);
                outfit.wear(layers.map(Worn::from).collect(), 0.0, content, rig);
            }
        }
    }

    /// The body faces where it goes (backwards when going back), the look while it does
    /// something, or its seat.
    fn turn(&mut self, now: &PlayerFrame, moved: DVec3, dt: f32) {
        if self.is_dead() || dt <= 0.0 {
            return;
        }
        let look = now.look[0];
        if let Some(seat) = now.seat_yaw {
            self.facing = seat;
            return;
        }
        let speed = moved.with_y(0.0).length() / f64::from(dt);
        let busy = now.view.task.is_some() || now.view.posture == Posture::Climbing;
        let twist = if busy {
            0.0
        } else if speed > MOVING {
            let heading = shortest_turn(look, (moved.x as f32).atan2(-moved.z as f32));
            let back = heading.abs() > std::f32::consts::FRAC_PI_2 + 0.2;
            let along = if back {
                shortest_turn(std::f32::consts::PI, heading)
            } else {
                heading
            };
            along.clamp(-MAX_TWIST, MAX_TWIST)
        } else {
            shortest_turn(look, self.facing).clamp(-IDLE_TWIST, IDLE_TWIST)
        };
        let gap = shortest_turn(self.facing, look + twist);
        self.facing += gap * (1.0 - (-TURN_SPEED * dt).exp());
        // Never farther from the look than the neck can turn.
        let neck = shortest_turn(look, self.facing).clamp(-MAX_TWIST, MAX_TWIST);
        self.facing = look + neck;
    }

    /// The arm goes down with the old thing and comes back with the new one.
    fn change_items(&mut self, held: [Option<ItemId>; 2]) {
        self.shown[1] = held[1];
        if self.changing && self.hands.swapped() >= 0.5 {
            self.shown[0] = held[0];
            self.changing = false;
        }
        if self.shown[0] != held[0] && !self.changing && self.hands.swapped() >= 1.0 {
            self.hands.swap();
            self.changing = true;
        }
    }
}

#[cfg(test)]
mod tests;
