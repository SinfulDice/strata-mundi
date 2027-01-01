use super::*;
use crate::content::Content;
use crate::survival::{Defences, Health, Inflict, take_hit};

fn id(name: &str) -> Identifier {
    name.parse().unwrap()
}

fn game() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, errors) = Content::load(&packs, &PackSet::default());
    assert!(errors.is_empty(), "{errors:?}");
    content
}

fn checked(nature: Nature) -> (Nature, usize) {
    let names = NatureNames {
        elements: [id("t:fire"), id("t:stone")].into(),
        kinds: [id("t:arrow")].into(),
        effects: [id("t:poison")].into(),
        biomes: [id("t:woods")].into(),
    };
    let mut errors = Vec::new();
    let nature = names.checked(nature, Path::new("wolf.ron"), &mut errors);
    (nature, errors.len())
}

#[test]
fn one_kind_of_harm_counts_before_its_element() {
    let nature = Nature {
        elements: [(id("t:fire"), 1.5), (id("t:stone"), 1.0)].into(),
        kinds: [(id("t:lava"), 0.5)].into(),
        ..Nature::default()
    };
    let fire = id("t:fire");
    let answer = |kind: &str, element: &Identifier| nature.answer(&id(kind), element);
    assert_eq!(
        answer("t:flames", &fire),
        (1.5, Some(Trait::Element(fire.clone())))
    );
    assert_eq!(
        answer("t:lava", &fire),
        (0.5, Some(Trait::Kind(id("t:lava"))))
    );
    assert_eq!(answer("t:rock", &id("t:stone")), (1.0, None), "ordinary");
    assert_eq!(answer("t:fall", &physical()), (1.0, None));
}

fn inflict(effect: &str, chance: f32) -> Inflict {
    Inflict {
        effect: id(effect),
        seconds: 1.0,
        strength: 1.0,
        chance,
    }
}

#[test]
fn what_packs_get_wrong_is_told_and_left_out() {
    let (nature, errors) = checked(Nature {
        elements: [
            (id("t:fire"), 9.0),
            (id("t:void"), 0.5),
            (id("t:stone"), 0.0),
        ]
        .into(),
        kinds: [(id("t:arrow"), 0.5), (id("t:sword"), 0.5)].into(),
        unaffected: [id("t:poison"), id("t:nothing")].into(),
        inflicts: [("t:poison", 10.0), ("t:poison", 101.0), ("t:nothing", 10.0)]
            .map(|(effect, chance)| inflict(effect, chance))
            .into(),
        home: Some(Home {
            biomes: [id("t:woods"), id("t:moon")].into(),
            damage: 0.5,
            ..Home::default()
        }),
    });
    assert_eq!(errors, 8);
    assert_eq!(nature.elements, [(id("t:stone"), 0.0)].into());
    assert_eq!(nature.kinds, [(id("t:arrow"), 0.5)].into());
    assert_eq!(nature.unaffected, [id("t:poison")].into());
    assert_eq!(nature.inflicts, [inflict("t:poison", 10.0)]);
    assert_eq!(nature.home, None, "nobody is weaker at home");
}

#[test]
fn every_species_says_what_it_fears_and_what_it_shrugs_off() {
    let content = game();
    let mut count = 0;
    for (_, name, species) in content.entities.iter() {
        let Some(mob) = species.mob else {
            continue;
        };
        count += 1;
        let nature = species.nature.as_ref();
        let nature = nature.unwrap_or_else(|| panic!("{name} has no `nature`"));
        let shares = || nature.elements.values().chain(nature.kinds.values());
        assert!(shares().any(|&share| share > 1.0), "{name} fears nothing");
        assert!(shares().any(|&share| share < 1.0), "{name} resists nothing");
        assert!(!mob.hostile || nature.home.is_some(), "{name} has no home");
    }
    assert!(count >= 21, "{count} species");
}

#[test]
fn there_is_physical_harm_and_an_element_for_each_school() {
    let survival = game().survival;
    let names: Vec<&str> = survival.elements.keys().map(Identifier::name).collect();
    let schools = [
        "air",
        "earth",
        "fire",
        "ice",
        "life",
        "lightning",
        "spirit",
        "water",
    ];
    assert!(schools.iter().all(|school| names.contains(school)));
    assert_eq!(names.len(), 9);
    for (kind, element) in [
        ("attack", "physical"),
        ("arrow", "physical"),
        ("explosion", "physical"),
        ("fall", "physical"),
        ("bleeding", "physical"),
        ("void", "physical"),
        ("starvation", "physical"),
        ("dehydration", "physical"),
        ("fire", "fire"),
        ("lava", "fire"),
        ("burning", "fire"),
        ("overheating", "fire"),
        ("freezing", "ice"),
        ("drowning", "water"),
        ("suffocation", "air"),
    ] {
        let found = &survival.damage[&id(&format!("strata:{kind}"))].element;
        assert_eq!(found.name(), element, "{kind}");
    }
}

/// The values of before the elements (v0.3).
#[test]
fn resistances_of_the_equipment_still_take_the_same_share() {
    let survival = game().survival;
    let worn = [
        (id("strata:fire_resistance"), 40.0),
        (id("strata:cold_resistance"), 25.0),
    ]
    .into();
    let defences = Defences {
        protection: 10,
        worn: Some(&worn),
        effects: None,
    };
    let hit = |kind: &str| {
        let mut health = Health::full(20.0);
        let def = survival.damage.get(&id(kind));
        let rules = (&survival.rules, &survival.effects);
        take_hit(&mut health, def, 10.0, &defences, rules)
    };
    for (kind, dealt) in [
        ("strata:fire", 6.0),
        ("strata:lava", 6.0),
        ("strata:burning", 6.0),
        ("strata:overheating", 6.0),
        ("strata:freezing", 7.5),
        ("strata:attack", 7.0),
        ("strata:explosion", 7.0),
        ("strata:fall", 7.0),
        ("strata:drowning", 10.0),
        ("strata:bleeding", 10.0),
        ("strata:void", 10.0),
    ] {
        assert!((hit(kind) - dealt).abs() < 1e-4, "{kind}: {}", hit(kind));
    }
}
