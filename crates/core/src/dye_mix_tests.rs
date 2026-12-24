use super::*;
use crate::families::tests::base as content;
use crate::inventory::ItemRules;

fn id(name: &str) -> Identifier {
    format!("strata:{name}").parse().unwrap()
}

fn mix(names: &[&str]) -> DyeMix {
    DyeMix::new(names.iter().map(|name| id(name)))
}

fn cap(dyes: &[&str]) -> ItemStack {
    let content = content();
    let item = content.items.key(&id("leather_cap")).unwrap();
    let mut stack = ItemStack::new(item, 1, &content.items);
    mix(dyes).write_to(&mut stack.data);
    stack
}

#[test]
fn a_mix_does_not_depend_on_the_order_and_survives_a_save() {
    assert_eq!(cap(&["red", "blue"]), cap(&["blue", "red"]));
    assert_eq!(cap(&["red", "red"]), cap(&["red"]));
    assert_ne!(cap(&["red"]), cap(&["blue"]));
    assert_eq!(cap(&[]).data, ItemData::default());
    let text = ron::to_string(&cap(&["red", "blue"]).data).unwrap();
    let read: ItemData = ron::from_str(&text).unwrap();
    assert_eq!(DyeMix::read_from(&read), mix(&["blue", "red"]));
}

#[test]
fn two_colours_never_share_a_slot() {
    let red = cap(&["red"]);
    assert!(red.stacks_with(&cap(&["red"])));
    assert!(!red.stacks_with(&cap(&["blue"])) && !red.stacks_with(&cap(&[])));
    assert!(content().items.max_stack(red.item) >= 1);
}

#[test]
fn the_colour_lies_between_its_dyes() {
    let content = content();
    let color = |dyes: &[&str]| content.dyed_color(&cap(dyes)).map(|color| color.0);
    let (red, blue) = (color(&["red"]).unwrap(), color(&["blue"]).unwrap());
    let mixed = color(&["red", "blue"]).unwrap();
    for i in 0..3 {
        let (low, high) = (red[i].min(blue[i]), red[i].max(blue[i]));
        assert!((low..=high).contains(&mixed[i]), "{mixed:?}");
    }
    assert_eq!(color(&[]), None);
    assert_eq!(color(&["nope"]), None);
    assert_eq!(color(&["nope", "red"]), Some(red));
    let line = |dyes: &[&str]| content.dye_stack_line(&cap(dyes), "en");
    assert_eq!(line(&["red", "blue"]).unwrap(), "Dye: Blue and Red");
    assert_eq!(line(&[]), None);
}

#[test]
fn only_what_the_loom_writes_is_sound() {
    let known = |dye: &Identifier| content().dyes.get(dye).is_some();
    let sound = |stack: &ItemStack| DyeMix::is_sound(&stack.data, known);
    assert!(sound(&cap(&[])) && sound(&cap(&["red"])) && sound(&cap(&["red", "blue"])));
    assert!(!sound(&cap(&["nope"])));
    let list = |names: &[&str]| {
        DataValue::List(names.iter().map(|name| DataValue::Id(id(name))).collect())
    };
    let forged = [
        list(&["red", "blue"]),
        list(&["blue", "red", "white"]),
        list(&["red", "red"]),
        list(&[]),
        DataValue::Id(id("red")),
    ];
    for value in forged {
        let mut stack = cap(&[]);
        stack.data.set(KEY.clone().unwrap(), value.clone());
        assert!(!sound(&stack), "{value:?}");
    }
}
