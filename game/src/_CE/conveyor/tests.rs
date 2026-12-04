//! Выбор режима ленты при питании из CEConveyorSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: проверки физического движения ленты в игре.

use astrocore_data::{from_node, parse_yaml};

use super::*;

#[test]
fn ce_conveyor_switches_from_forward_to_off() {
    let mut world = World::new();
    let initial: Conveyor = from_node(&parse_yaml("{}").unwrap()).unwrap();
    let belt = world.spawn(initial).id();
    on_power(&mut world, belt, &mut PowerChanged { powered: true, receiving: 0.1 });
    let conveyor = world.get::<Conveyor>(belt).unwrap();
    assert!(conveyor.powered);
    assert_eq!(conveyor.state, ConveyorState::Forward);
    on_power(&mut world, belt, &mut PowerChanged { powered: false, receiving: 0.0 });
    let conveyor = world.get::<Conveyor>(belt).unwrap();
    assert!(!conveyor.powered);
    assert_eq!(conveyor.state, ConveyorState::Off);
}
