//! Reading `status_effects/` and `weapon_effects/`, and checking what they name.

use super::load::{Checker, Known};
use super::status::{ControlRules, Inflict, Remedy, StatusEffectDef, WeaponEffectsDef};
use super::{DamageType, EffectDefs};
use crate::content::ItemId;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use std::collections::BTreeMap;
use std::path::Path;

const MAX_SHARE: f32 = 4.0;

pub(super) fn load_effects(
    packs: &PackSet,
    known: &Known<'_>,
    damage: &BTreeMap<Identifier, DamageType>,
    errors: &mut Vec<PackError>,
) -> EffectDefs {
    let layered = packs.layered::<StatusEffectDef>("status_effects", errors);
    let particles = crate::advancement::pack_names(packs, "particles");
    let names: Vec<Identifier> = layered.keys().cloned().collect();
    (layered.into_iter())
        .map(|(id, Sourced { mut value, source })| {
            let mut wrong = |message: String| errors.push(PackError::invalid(&source, message));
            if let Some(sign) = value.sign.take_if(|sign| !particles.contains(sign)) {
                wrong(format!("unknown particle `{sign}`"));
            }
            (id, checked(value, known, (damage, &names), &mut wrong))
        })
        .collect()
}

/// Without what is wrong in it.
fn checked(
    mut def: StatusEffectDef,
    known: &Known<'_>,
    (damage, names): (&BTreeMap<Identifier, DamageType>, &[Identifier]),
    wrong: &mut impl FnMut(String),
) -> StatusEffectDef {
    if let Some(hurt) = (def.damage).take_if(|hurt| !damage.contains_key(&hurt.kind)) {
        wrong(format!("unknown damage `{}`", hurt.kind));
    }
    def.stats.retain(|(stat, _)| {
        let is_known = known.stats.contains_key(stat);
        if !is_known {
            wrong(format!("unknown stat `{stat}`"));
        }
        is_known
    });
    for (_, value) in &mut def.stats {
        *value = if value.is_finite() { *value } else { 0.0 };
    }
    def.ousts.retain(|ousted| {
        let is_known = names.contains(ousted);
        if !is_known {
            wrong(format!("unknown status effect `{ousted}`"));
        }
        is_known
    });
    let is_share = |share: &f32| (0.0..=MAX_SHARE).contains(share);
    for share in [&mut def.speed, &mut def.healing, &mut def.noticed] {
        if share.take_if(|share| !is_share(share)).is_some() {
            wrong(format!("shares between 0 and {MAX_SHARE}"));
        }
    }
    if (def
        .shield
        .take_if(|points| !(*points > 0.0 && points.is_finite())))
    .is_some()
    {
        wrong("shield above 0".to_owned());
    }
    if let Some(remedies) = &mut def.curse {
        remedies.retain(|remedy| match remedy {
            Remedy::Night => true,
            Remedy::Warmth { seconds, .. } | Remedy::Bath(seconds) => {
                let is_right = (0.0..=3600.0).contains(seconds);
                if !is_right {
                    wrong("curse: seconds between 0 and 3600".to_owned());
                }
                is_right
            }
        });
    }
    if let Some(heal) = &mut def.heal {
        heal.every = heal.every.max(1);
    }
    if let Some(hurt) = &mut def.damage {
        hurt.every = hurt.every.max(1);
    }
    def
}

pub(super) fn load_weapon_effects(
    packs: &PackSet,
    check: &Checker<'_>,
    errors: &mut Vec<PackError>,
) -> BTreeMap<ItemId, Vec<Inflict>> {
    let mut effects: BTreeMap<ItemId, Vec<Inflict>> = BTreeMap::new();
    for (_, sourced) in packs.layered::<WeaponEffectsDef>("weapon_effects", errors) {
        let Sourced { value, source } = sourced;
        let inflicts: Vec<Inflict> = (value.inflicts.into_iter())
            .filter(|inflict| check.grant(inflict.grant(), &source, errors).is_some())
            .filter(Inflict::is_right)
            .collect();
        for item in &value.items {
            if let Some(item) = check.item(item, &source, errors) {
                (effects.entry(item).or_default()).extend(inflicts.iter().cloned());
            }
        }
    }
    effects
}

pub(super) fn check_control(
    rules: &ControlRules,
    effects: &EffectDefs,
    path: &Path,
    errors: &mut Vec<PackError>,
) {
    if let Some((steadied, _)) = &rules.steadied
        && !effects.contains_key(steadied)
    {
        let message = format!("control: unknown status effect `{steadied}`");
        errors.push(PackError::invalid(path, message));
    }
}
