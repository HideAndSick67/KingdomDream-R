//! План разрешает побег только из настоящего хранилища; не мутирует мир.

use std::sync::Arc;
use astrocore_data::parse_yaml;

use super::*;

fn primitive(yaml: &str) -> Primitive {
    Primitive { operator: parse_yaml(yaml).unwrap(), preconditions: Vec::new(), services: Vec::new(), apply_effects_on_startup: true }
}

#[test]
fn container_forecast_feeds_escape_without_opening_the_storage() {
    let mut world = World::new();
    let locker = world.spawn(EntityStorage::default()).id();
    let actor = world.spawn(InContainer { owner: locker, id: Arc::from("storage") }).id();
    let start = Blackboard::default();
    let container = primitive("!type:ContainerOperator { targetKey: Target }");
    let escape = primitive("!type:EscapeOperator { targetKey: Target }");
    let after = plan(&world, actor, &container, &start).unwrap();
    assert_eq!(after.values.get("Target"), Some(&Value::Entity(locker)));
    assert!(plan(&world, actor, &escape, &after).is_some());
    assert!(!world.is_open(locker));
    assert!(world.get::<InContainer>(actor).is_some());
}
