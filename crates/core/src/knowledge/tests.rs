use super::*;

fn rules(uses: u16) -> KnowledgeRules {
    KnowledgeRules {
        uses_to_learn: uses,
        ..KnowledgeRules::default()
    }
}

#[test]
fn an_item_is_understood_at_the_exact_number_of_uses() {
    let rules = rules(3);
    let mut studies = Studies::default();
    let sword = ItemId(4);
    assert!(!studies.count_use(sword, &rules));
    assert!(!studies.count_use(sword, &rules));
    assert_eq!(studies.uses(sword), 2);
    assert!(studies.count_use(sword, &rules), "the third use teaches");
    assert!(studies.studied.contains(&sword));
    assert_eq!(studies.uses(sword), 0, "nothing left to count");
    assert!(!studies.count_use(sword, &rules), "told once only");
}

#[test]
fn an_item_may_need_its_own_number_of_uses() {
    let mut rules = rules(20);
    rules.item_uses.insert(ItemId(1), 2);
    let mut studies = Studies::default();
    assert!(!studies.count_use(ItemId(1), &rules));
    assert!(studies.count_use(ItemId(1), &rules));
    assert_eq!(rules.uses_needed(ItemId(2)), 20);
}

#[test]
fn stats_show_when_studied_or_all_known() {
    let mut knowledge = ItemKnowledge::default();
    assert!(!knowledge.stats_known(ItemId(1)));
    knowledge.studied.insert(ItemId(1));
    assert!(knowledge.stats_known(ItemId(1)));
    knowledge.all = true;
    assert!(knowledge.stats_known(ItemId(2)));
}

#[test]
fn studying_again_tells_nothing_new() {
    let mut studies = Studies::default();
    assert!(studies.study(ItemId(3)));
    assert!(!studies.study(ItemId(3)));
}
