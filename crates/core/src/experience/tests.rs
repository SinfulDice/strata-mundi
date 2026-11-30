use super::*;

fn rules() -> ExperienceRules {
    ExperienceRules::default().clamped()
}

#[test]
fn the_curve_is_minecrafts() {
    let rules = rules();
    assert_eq!(rules.needed(0), 7);
    assert_eq!(rules.needed(15), 37);
    assert_eq!(rules.needed(16), 42);
    assert_eq!(rules.needed(30), 112);
    assert_eq!(rules.needed(31), 121);
    assert_eq!(rules.points_for_level(1), 7);
    assert_eq!(rules.points_for_level(16), 352);
    assert_eq!(rules.points_for_level(30), 1395);
    assert_eq!(rules.points_for_level(31), 1507);
    let closed = |level: u32| {
        let l = f64::from(level);
        (4.5 * l * l - 162.5 * l + 2220.0) as u32
    };
    assert_eq!(rules.points_for_level(40), closed(40));
}

#[test]
fn points_give_a_level_and_a_bar() {
    let rules = rules();
    let at = |points| rules.progress(points);
    assert_eq!(at(0).level, 0);
    assert_eq!(at(6).level, 0);
    assert_eq!(at(7).level, 1);
    let between = at(352 + 21);
    assert_eq!((between.level, between.into, between.needed), (16, 21, 42));
    assert!((between.fraction() - 0.5).abs() < 1e-6);
    let top = at(u32::MAX);
    assert_eq!(top.level, rules.max_level());
}

#[test]
fn gains_and_levels_add_and_cap() {
    let rules = rules();
    let mut xp = Experience::default();
    xp.add_points(10, &rules);
    assert_eq!(xp.level(&rules), 1);
    xp.add_levels(4, &rules);
    assert_eq!(xp.level(&rules), 5);
    let fraction = xp.progress(&rules).fraction();
    assert!(
        (fraction - 3.0 / 9.0).abs() < 0.1,
        "the bar's share is kept"
    );
    xp.add_levels(-10, &rules);
    assert_eq!(xp.level(&rules), 0);
    xp.add_points(u32::MAX, &rules);
    assert_eq!(xp.points, rules.max_points());
}

#[test]
fn levels_and_points_are_paid_only_when_there_are_enough() {
    let rules = rules();
    let mut xp = Experience::default();
    xp.set_level(5, 0.5, &rules);
    assert!(!xp.pay(XpCost::Levels(6), &rules));
    assert_eq!(xp.level(&rules), 5, "nothing taken");
    assert!(xp.pay(XpCost::Levels(2), &rules));
    assert_eq!(xp.level(&rules), 3);
    assert!(xp.can_pay(XpCost::Levels(3), &rules));
    let points = xp.points;
    assert!(xp.pay(XpCost::Points(4), &rules));
    assert_eq!(xp.points, points - 4);
    assert!(!xp.pay(XpCost::Points(u32::MAX), &rules));
}

#[test]
fn points_split_into_the_biggest_orbs() {
    let rules = rules();
    assert_eq!(rules.split_orbs(0), Vec::<u32>::new());
    assert_eq!(rules.split_orbs(11), vec![7, 3, 1]);
    assert_eq!(rules.split_orbs(40), vec![37, 3]);
    let many = rules.split_orbs(u32::MAX);
    assert!(many.len() <= 16);
    assert_eq!(
        many.iter().map(|&v| u64::from(v)).sum::<u64>(),
        u64::from(u32::MAX)
    );
}

#[test]
fn fractions_count_as_chances() {
    assert_eq!(whole_points(0.7, 0.5), 1);
    assert_eq!(whole_points(0.7, 0.8), 0);
    assert_eq!(whole_points(2.0, 0.0), 2);
    assert_eq!(whole_points(f32::NAN, 0.0), 0);
    assert_eq!(whole_points(-1.0, 0.0), 0);
}

#[test]
fn death_leaves_some_points_per_level_capped() {
    let rules = rules();
    let mut xp = Experience::default();
    xp.set_level(3, 0.0, &rules);
    assert_eq!(xp.death_drop(&rules), 21);
    xp.set_level(30, 0.0, &rules);
    assert_eq!(xp.death_drop(&rules), 100);
}

#[test]
fn a_broken_curve_still_counts() {
    let rules = ExperienceRules {
        curve: vec![CurveStep {
            from: 5,
            base: -100,
            per_level: 0,
        }],
        orb_values: vec![0, 5],
        ..ExperienceRules::default()
    }
    .clamped();
    assert_eq!(rules.needed(0), 1);
    assert_eq!(rules.needed(10), 1, "never below one point");
    assert_eq!(rules.orb_values, vec![1, 5]);
    assert!(rules.max_points() > 0);
}
