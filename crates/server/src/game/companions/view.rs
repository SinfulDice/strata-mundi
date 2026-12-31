//! What the client shows of the companions.

use super::{Game, away};
use strata_protocol::{CompanionKey, CompanionView, CompanionsView, ServerMessage, Whereabouts};

/// Told at once, at most: more than anyone feeds. Beyond, those left out wait here, where a
/// right click still reaches them.
const MOST: usize = 64;

impl Game {
    pub(super) fn report_companions(&mut self) {
        let view = self.companions_view();
        let any = !view.list.is_empty() || !self.companions.sent.list.is_empty();
        if any && view != self.companions.sent {
            self.companions.sent = view.clone();
            self.messages
                .push(ServerMessage::Companions(Box::new(view)));
        }
    }

    pub(super) fn companions_view(&self) -> CompanionsView {
        let here = (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.rearing.tame)
            .filter(|&(entity, _)| self.hears(entity))
            .filter_map(|(entity, mob)| {
                let health = self.ecs.healths.get(entity)?;
                Some(CompanionView {
                    key: CompanionKey::Here(entity.net()),
                    kind: mob.kind,
                    role: self.companion_def(entity)?.role,
                    health: percent(health.current, health.max),
                    order: match mob.rearing.target {
                        Some(_) => strata_core::companion::Order::Attack,
                        None => mob.rearing.order,
                    },
                    whereabouts: Whereabouts::Here,
                })
            });
        let away = self
            .companions
            .away
            .iter()
            .filter_map(|one| self.away_view(one));
        let mut list: Vec<CompanionView> = here.chain(away).collect();
        // Those that go along come first, then those only a whistle reaches; each always at
        // the same place.
        list.sort_by_key(|one| match one.is_active() {
            true => 0,
            false if one.whereabouts != Whereabouts::Here => 1,
            false => 2,
        });
        list.truncate(MOST);
        CompanionsView {
            list,
            limit: self.companion_limit(),
        }
    }

    fn away_view(&self, one: &away::Away) -> Option<CompanionView> {
        let kind = self.rules.entities.key(&one.mob.kind)?;
        let role = (self
            .rules
            .husbandry
            .livestock(kind)?
            .taming
            .as_ref()?
            .companion
            .as_ref())?
        .role;
        let max = self.full_health_away(kind, &one.mob);
        Some(CompanionView {
            key: CompanionKey::Away(one.id),
            kind,
            role,
            health: percent(one.mob.health, max),
            order: Default::default(),
            whereabouts: match one.absence {
                away::Absence::Lost => Whereabouts::Coming,
                away::Absence::PutAway => Whereabouts::PutAway,
                away::Absence::Resting(_) => Whereabouts::Resting,
            },
        })
    }
}

fn percent(health: f32, max: f32) -> u8 {
    (health / max.max(1.0) * 100.0).ceil().clamp(0.0, 100.0) as u8
}
