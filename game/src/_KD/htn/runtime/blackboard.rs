//! Живые значения и эффекты планирования. YAML не содержит идентификаторов ECS или путей.

use std::collections::BTreeMap;

use astrocore_data::DataNode;
use astrocore_map::{EntityCoordinates, MapCoordinates};
use astrocore_math::Angle;
use bevy_ecs::entity::Entity;

use crate::htn::nav::Route;

#[derive(Clone, Debug, PartialEq)]
pub struct PreparedRoute {
    pub(super) origin: MapCoordinates,
    pub(super) goal: MapCoordinates,
    pub(super) grid: Entity,
    pub(super) range: f32,
    pub(super) route: Route,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Entity(Entity),
    ParentCoordinates(EntityCoordinates),
    Coordinates(MapCoordinates),
    Range(f32),
    Rotation(Angle),
    Route(PreparedRoute),
}

#[derive(Clone, Debug, Default)]
pub struct Blackboard {
    pub data: BTreeMap<String, DataNode>,
    pub values: BTreeMap<String, Value>,
}

pub(super) type Effect = (String, Option<Value>);

impl Blackboard {
    pub(super) fn number(&self, key: &str) -> Option<f32> {
        match self.values.get(key) {
            Some(Value::Range(value)) => Some(*value),
            Some(_) => None,
            None => self.data.get(key)?.as_str()?.trim().parse().ok(),
        }
    }

    pub(super) fn effects_to(&self, after: &Self) -> Vec<Effect> {
        let changed = after.values.iter().filter(|(key, value)| self.values.get(*key) != Some(*value))
            .map(|(key, value)| (key.clone(), Some(value.clone())));
        let removed = self.values.keys().filter(|key| !after.values.contains_key(*key))
            .map(|key| (key.clone(), None));
        changed.chain(removed).collect()
    }

    pub(super) fn apply(&mut self, effects: &[Effect]) {
        for (key, value) in effects {
            if let Some(value) = value {
                self.values.insert(key.clone(), value.clone());
            } else {
                self.values.remove(key);
            }
        }
    }
}
