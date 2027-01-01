use super::*;
use crate::Looks;
use strata_core::banner::{BannerLayer, BannerLayers};
use strata_core::content::EntityTypeId;

fn round_trip<T: Serialize + serde::de::DeserializeOwned>(value: &T) -> T {
    let bytes = postcard::to_stdvec(value).unwrap();
    postcard::from_bytes(&bytes).unwrap()
}

#[test]
fn the_day_cycle_survives_serialization() {
    let day = DayState {
        time: 123_456,
        flows: true,
        cycle: DayCycleDef {
            length: 30_000,
            day_share: 0.62,
            twilight: 0.04,
            night_light: 0.15,
        },
    };
    assert_eq!(round_trip(&day), day);
    let time = ServerMessage::DayTime {
        time: 9,
        cycle: false,
    };
    assert_eq!(round_trip(&time), time);
}

#[test]
fn columns_keep_their_biomes() {
    use strata_core::chunk::BiomeId;
    use strata_core::content::Tint;
    let pos = strata_core::coords::ColumnPos { x: -3, z: 7 };
    let mut column = Column::empty(pos);
    column.set(4, 130, 9, BlockId(5));
    let biomes = BiomeMap::from_fn(|x, z| BiomeId(if x + z < 12 { 3 } else { 300 }));
    let message = ServerMessage::Column {
        column: Box::new(column),
        biomes,
    };
    assert_eq!(round_trip(&message), message);
    let welcome_biomes = vec![BiomeInfo {
        id: "strata:plains".parse().unwrap(),
        tints: BiomeTints {
            kinds: [Tint([1, 2, 3]), Tint([4, 5, 6]), Tint([7, 8, 9])],
            fog: Tint([200, 100, 50]),
        },
    }];
    assert_eq!(round_trip(&welcome_biomes), welcome_biomes);
}

#[test]
fn entity_messages_survive_serialization() {
    let id = NetEntity(7 | (3 << 32));
    let state = EntityState {
        item: Some(ItemId(3)),
        posture: Posture::Airborne,
        scale: 0.5,
        looks: Looks {
            young: true,
            coat: Some(3),
            ..Looks::default()
        },
        ..EntityState::new(id, EntityTypeId(2), [12.5, 63.8125, -40.25], 1.5)
    };
    let server = [
        ServerMessage::EntitySpawned(state),
        ServerMessage::EntityMoved {
            id,
            position: [1.0, 2.0, 3.0],
            yaw: -0.5,
        },
        ServerMessage::EntityLooks {
            id,
            looks: state.looks,
        },
        ServerMessage::EntityRemoved(id),
        ServerMessage::EntityLooked {
            id,
            yaw: 3.0,
            pitch: -0.25,
        },
        ServerMessage::EntityPosed {
            id,
            posture: Posture::Swimming,
            scale: 1.0,
        },
        ServerMessage::EntityActed {
            id,
            action: EntityAction::Attack,
        },
        ServerMessage::EntityActed {
            id,
            action: EntityAction::Hurt,
        },
        ServerMessage::EntityActed {
            id,
            action: EntityAction::Die,
        },
        ServerMessage::Mounted(Some(MountView {
            entity: id,
            ride: None,
        })),
        ServerMessage::Mounted(None),
        ServerMessage::ActionDone(ActionId(u32::MAX)),
        ServerMessage::Cracking {
            breaker: id,
            pos: BlockPos::new(-4, 300, 9),
            progress: Some(200),
        },
    ];
    for message in &server {
        assert_eq!(&round_trip(message), message);
    }
    for message in [
        ClientMessage::Action {
            id: ActionId(3),
            action: WorldAction::Interact(id),
        },
        ClientMessage::Action {
            id: ActionId(4),
            action: WorldAction::Attack(id),
        },
        ClientMessage::Action {
            id: ActionId(5),
            action: WorldAction::StartBreak {
                pos: BlockPos::new(1, 2, 3),
                face: Face::East,
            },
        },
        ClientMessage::Action {
            id: ActionId(6),
            action: WorldAction::StopBreak,
        },
        ClientMessage::Action {
            id: ActionId(9),
            action: WorldAction::Place {
                against: BlockPos::new(1, 2, 3),
                face: Face::East,
                at: [16, 5, 11],
                block: BlockId(4),
            },
        },
    ] {
        assert_eq!(round_trip(&message), message);
    }
}

#[test]
fn inventory_messages_survive_serialization() {
    use crate::inventory::{CraftingView, InventoryRequest, OpenedContainer};
    use strata_core::inventory::{Area, Click, DataValue, ItemStack, SlotRef, SortOrder};
    let mut stack = ItemStack {
        item: ItemId(4),
        count: 12,
        durability: Some(7),
        data: Default::default(),
    };
    let parts = vec![
        DataValue::Id("strata:oak".parse().unwrap()),
        DataValue::Int(-3),
    ];
    stack
        .data
        .set("strata:parts".parse().unwrap(), DataValue::List(parts));
    let carried = DataValue::Stacks(vec![None, Some(stack.clone())]);
    stack
        .data
        .set("strata:bag_storage".parse().unwrap(), carried);
    let mut inventory = PlayerInventory::default();
    inventory.slots.slots[40] = Some(stack.clone());
    inventory.cursor = Some(stack.clone());
    let mut contents = Container::new(54);
    contents.slots[53] = Some(stack.clone());
    for message in [
        ServerMessage::Inventory(Box::new(inventory)),
        ServerMessage::ContainerOpened(Box::new(OpenedContainer {
            block: BlockId(9),
            pos: BlockPos::new(1, 2, 3),
            contents: contents.clone(),
            upgrades_at: 54,
            furnace: Some(FurnaceView::default()),
            bag: Some(ItemId(5)),
            mount: None,
            tank: Some(crate::TankView {
                bucket: Some(ItemId(6)),
                buckets: 3,
                capacity: 8,
            }),
        })),
        ServerMessage::ContainerUpgraded {
            block: BlockId(10),
            upgrades_at: 108,
        },
        ServerMessage::ContainerContents(Box::new(contents)),
        ServerMessage::ContainerClosed,
        ServerMessage::Crafting(Box::new(CraftingView {
            side: 3,
            grid: Container::new(9),
            result: None,
            hint: true,
            station: Some((BlockId(4), BlockPos::new(1, 2, 3))),
            cuts: vec![(3, stack.clone())],
            chosen: Some(3),
            cost: Some(2),
            study: None,
        })),
        ServerMessage::Furnace(FurnaceView {
            burn_left: 4,
            burn_total: 1600,
            progress: 7,
            cook_time: 200,
            seconds: 8.0,
            per_coal: Some(10.0),
        }),
        ServerMessage::Recipes {
            known: vec![RecipeId(2)],
            all: false,
        },
        ServerMessage::RecipeLearned(RecipeId(3)),
    ] {
        assert_eq!(round_trip(&message), message);
    }
    for request in [
        InventoryRequest::Click {
            slot: SlotRef::open(53),
            click: Click::HotbarSwap(8),
        },
        InventoryRequest::Sort {
            area: Area::Open,
            order: SortOrder::Name,
            language: "lol".into(),
        },
        InventoryRequest::CreativeSet {
            index: 3,
            stack: Some(stack),
        },
        InventoryRequest::DropSelected { whole: true },
        InventoryRequest::OpenBag(46),
        InventoryRequest::Tank,
    ] {
        let message = ClientMessage::Inventory(request);
        assert_eq!(round_trip(&message), message);
    }
}

#[test]
fn survival_messages_survive_serialization() {
    let vitals = ServerMessage::Vitals(Box::new(crate::VitalsView {
        health: 13.5,
        max_health: 24.0,
        food: Some(17.0),
        max_food: 20.0,
        saturation: 3.0,
        thirst: None,
        max_thirst: 20.0,
        stamina: Some(40.0),
        max_stamina: 80.0,
        breath: 120,
        max_breath: 400,
        can_sprint: false,
        effects: vec![crate::EffectView {
            effect: "strata:bleeding".parse().unwrap(),
            seconds_left: Some(12),
            harmful: true,
        }],
        using: Some((ItemId(2), 10)),
        temperature: Some(crate::TemperatureView {
            felt: -3.5,
            zone: strata_core::survival::temperature::TemperatureZone::Cold,
            wet: true,
        }),
        speed: 0.85,
        held: true,
        barred: (false, true),
        experience: crate::ExperienceView {
            level: 5,
            progress: 0.42,
            points: 63,
        },
        mount: Some(0.5),
    }));
    let hurt = ServerMessage::Hurt(crate::HurtView {
        kind: "strata:fall".parse().unwrap(),
        amount: 4.0,
        shakes: true,
    });
    let died = ServerMessage::Died(Box::new(crate::DeathView {
        message: "death-strata-fall-2".into(),
        cause: Some("strata:fall".parse().unwrap()),
        score: 42,
        position: [1.5, 60.0, -2.5],
        items: strata_core::survival::DeathItems::Tomb,
        tomb: Some(BlockPos::new(1, 60, -3)),
        hardcore: false,
    }));
    let notice = ServerMessage::Notice(crate::commands::Feedback::ok("bed-set", &[]));
    for message in [vitals, hurt, died, ServerMessage::Respawned, notice] {
        assert_eq!(round_trip(&message), message);
    }
    assert_eq!(round_trip(&ClientMessage::Respawn), ClientMessage::Respawn);
    let item = ItemId(7);
    let pos = BlockPos::new(1, 62, -3);
    for action in [
        WorldAction::StartUse { item, slot: 3 },
        WorldAction::StopUse,
        WorldAction::CancelUse,
        WorldAction::Fill { item, pos },
        WorldAction::Drink { pos },
    ] {
        let message = ClientMessage::Action {
            id: ActionId(9),
            action,
        };
        assert_eq!(round_trip(&message), message);
    }
}

#[test]
fn a_book_message_keeps_at_most_the_pages_a_book_holds() {
    let request = crate::InventoryRequest::WriteBook {
        slot: 0,
        pages: vec!["page".to_owned(); 500],
        sign: None,
    };
    let bytes = postcard::to_stdvec(&request).unwrap();
    let back: crate::InventoryRequest = postcard::from_bytes(&bytes).unwrap();
    let crate::InventoryRequest::WriteBook { pages, .. } = back else {
        panic!("{back:?}");
    };
    assert_eq!(pages.len(), strata_core::book::MAX_PAGES);
}

#[test]
fn signs_seats_and_displays_survive_serialization() {
    let pos = BlockPos::new(3, 64, -7);
    let text = SignText(["Ici", "", "{ $x }", ""].map(String::from));
    let shows = |display| ServerMessage::BlockShows { pos, display };
    for message in [
        shows(Some(BlockDisplay::Sign(text.clone()))),
        shows(Some(BlockDisplay::Items(vec![None, Some(ItemId(4)), None]))),
        shows(Some(BlockDisplay::Banner(BannerLayers(vec![
            BannerLayer {
                pattern: "strata:cross".parse().unwrap(),
                dye: "strata:red".parse().unwrap(),
            },
        ])))),
        shows(None),
        ServerMessage::Seated(Some(pos)),
        ServerMessage::SignOpened {
            pos,
            text: text.clone(),
        },
    ] {
        assert_eq!(round_trip(&message), message);
    }
    let written = ClientMessage::WriteSign { pos, text };
    assert_eq!(round_trip(&written), written);
}

#[test]
fn what_is_seen_of_a_player_survives_serialization() {
    use crate::{PlayerView, Posture, Task};
    let view = PlayerView {
        posture: Posture::Climbing,
        sneaking: true,
        held: [Some(ItemId(7)), None],
        task: Some(Task::Mining),
        worn: std::array::from_fn(|index| {
            (index % 2 == 0).then_some(strata_core::content::SeenItem {
                item: ItemId(index as u16),
                tint: Some([index as u8, 20, 30]),
            })
        }),
    };
    assert_eq!(round_trip(&view), view);
    let (slot, item) = view.worn_pieces()[1];
    assert_eq!(
        (slot, item.item),
        (strata_core::content::EquipSlot::Chest, ItemId(2))
    );
}
