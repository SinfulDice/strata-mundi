//! Reading `experience.ron` and checking its curve.

use super::ExperienceRules;
use crate::pack::{PackError, PackSet, last_file};

pub(crate) fn load_experience(packs: &PackSet, errors: &mut Vec<PackError>) -> ExperienceRules {
    let Some((rules, path)) = last_file::<ExperienceRules>(packs, "experience.ron", errors) else {
        return ExperienceRules::default();
    };
    if rules.curve.iter().all(|step| step.from != 0) {
        errors.push(PackError::invalid(
            &path,
            "the experience curve starts with a step `from: 0`",
        ));
    }
    if !rules.orb_values.contains(&1) {
        errors.push(PackError::invalid(&path, "orb values include 1"));
    }
    rules.clamped()
}
