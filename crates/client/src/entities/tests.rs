use super::*;

fn state(x: f64, yaw: f32) -> EntityState {
    EntityState {
        id: NetEntity(1),
        kind: EntityTypeId(0),
        position: [x, 64.0, 0.0],
        yaw,
        item: None,
    }
}

#[test]
fn moves_are_spread_over_one_tick() {
    let mut entities = ClientEntities::default();
    entities.spawn_as(state(0.0, 0.0), false);
    entities.moved(NetEntity(1), [1.0, 64.0, 0.0], 0.5);
    entities.advance(TICK / 2.0);
    let halfway = entities.pose(NetEntity(1)).unwrap();
    assert!((halfway.position.x - 0.5).abs() < 1e-9);
    assert!((halfway.yaw - 0.25).abs() < 1e-6);
    entities.advance(TICK);
    assert_eq!(entities.pose(NetEntity(1)).unwrap().position.x, 1.0);
    entities.remove(NetEntity(1));
    assert!(entities.pose(NetEntity(1)).is_none());
}

#[test]
fn orbs_bob_and_twinkle() {
    let mut entities = ClientEntities::default();
    entities.spawn_as(state(0.0, 0.0), true);
    let glows: Vec<u8> = (0..8)
        .map(|_| {
            entities.advance(0.1);
            entities.models().next().unwrap().2.unwrap()
        })
        .collect();
    assert!(glows.iter().all(|g| (10..=15).contains(g)));
    assert!(glows.iter().min() < glows.iter().max(), "it twinkles");
    let heights: Vec<f64> = (0..4)
        .map(|_| {
            entities.advance(0.3);
            entities.pose(NetEntity(1)).unwrap().position.y
        })
        .collect();
    assert!(heights.iter().any(|&y| y > 64.0), "it bobs");
    entities.spawn_as(state(1.0, 0.0), false);
    assert!(
        entities.models().next().unwrap().2.is_none(),
        "a boat does not glow"
    );
}

#[test]
fn turning_past_north_takes_the_short_way() {
    let turn = shortest_turn(6.2, 0.1);
    assert!((turn - (0.1 + std::f32::consts::TAU - 6.2)).abs() < 1e-5);
}
