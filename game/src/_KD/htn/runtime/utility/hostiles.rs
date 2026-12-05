//! NearbyHostilesQuery, NpcFactionSystem.GetNearbyHostiles и условия NearbyMeleeTargets.
//! Кандидаты одного этажа; фракции и видимость используют штатные компоненты Astrocore.

use std::collections::HashMap;

use astrocore_data::DataNode;
use astrocore_map::{InContainer, MapCoordinates, MapId, TransformWorldExt};
use bevy_ecs::{entity::Entity, world::World};

use crate::{
    damage::Damageable, entity_effects::{number, tag, text}, entity_storage::EntityStorage,
    examine::entities_in_range_unoccluded, mobs::{MobState, MobStateWorldExt},
    npc_faction::NpcFactionMember, weldable::is_welded,
};

use super::Blackboard;

#[derive(Default)]
pub(in crate::htn::runtime) struct Candidates(HashMap<(MapId, i16), Vec<Entity>>);

impl Candidates {
    pub(in crate::htn::runtime) fn snapshot(world: &mut World) -> Self {
        let mut decks = HashMap::<_, Vec<_>>::new();
        for (entity, _) in world.query::<(Entity, &NpcFactionMember)>().iter(world) {
            if let Some(at) = world.map_coordinates(entity) {
                decks.entry((at.map, at.z)).or_default().push(entity);
            }
        }
        for entities in decks.values_mut() {
            entities.sort_unstable_by_key(|entity| entity.to_bits());
        }
        Self(decks)
    }

    pub(super) fn on_level(&self, at: MapCoordinates) -> &[Entity] {
        self.0.get(&(at.map, at.z)).map_or(&[], Vec::as_slice)
    }
}

pub(super) struct Context<'w> {
    actor: Entity,
    current: Option<Entity>,
    pub(super) origin: MapCoordinates,
    vision: f32,
    faction: &'w NpcFactionMember,
}

pub(super) struct Target {
    entity: Entity,
    distance: f32,
}

impl<'w> Context<'w> {
    pub(super) fn new(world: &'w World, actor: Entity, current: Option<Entity>, vision: f32) -> Option<Self> {
        if !vision.is_finite() || vision <= 0.0 { return None; }
        let origin = world.map_coordinates(actor)?;
        if !origin.position.is_finite() { return None; }
        Some(Self { actor, current, origin, vision, faction: world.get::<NpcFactionMember>(actor)? })
    }

    pub(super) fn hostile(&self, world: &World, entity: Entity) -> Option<Target> {
        let at = world.map_coordinates(entity)?;
        if entity == self.actor || !self.origin.in_range(&at, self.vision) { return None; }
        let target = world.get::<NpcFactionMember>(entity)?;
        if self.faction.hostile_factions.is_disjoint(&target.factions)
            || !self.faction.friendly_factions.is_disjoint(&target.factions)
            || !self.faction.factions.is_disjoint(&target.factions)
        {
            return None;
        }
        let distance = self.origin.position.distance(at.position);
        Some(Target { entity, distance })
    }
}

pub(super) enum Rule {
    Alive, Critical, Dead, Accessible,
    Los { allow_current: bool },
    Distance(f32),
    Health(Option<MobState>),
}

impl Rule {
    pub(super) fn read(node: &DataNode, board: &Blackboard) -> Option<Self> {
        Some(match tag(node) {
            "TargetIsAliveCon" => Self::Alive,
            "TargetIsCritCon" => Self::Critical,
            "TargetIsDeadCon" => Self::Dead,
            "TargetAccessibleCon" => Self::Accessible,
            "TargetInLOSCon" => Self::Los { allow_current: false },
            "TargetInLOSOrCurrentCon" => Self::Los { allow_current: true },
            "TargetDistanceCon" => {
                let max = text(node, "maxDistanceKey").and_then(|key| board.number(&key))
                    .or_else(|| number(node, "maxDistance")).unwrap_or(0.0);
                Self::Distance(max)
            }
            "TargetHealthCon" => Self::Health(match text(node, "targetState").as_deref() {
                Some("Alive") => Some(MobState::Alive),
                Some("Critical") => Some(MobState::Critical),
                Some("Dead") => Some(MobState::Dead),
                None | Some("Invalid") => None,
                _ => return None,
            }),
            _ => return None,
        })
    }

    pub(super) fn score(&self, world: &World, context: &Context<'_>, target: &Target) -> f32 {
        let entity = target.entity;
        let yes = |value: bool| if value { 1.0 } else { 0.0 };
        match *self {
            Self::Alive => yes(world.is_mob_alive(entity)),
            Self::Critical => yes(world.is_mob_critical(entity)),
            Self::Dead => yes(world.is_mob_dead(entity)),
            Self::Accessible => yes(world.get::<InContainer>(entity).is_none_or(|container| {
                container.owner != context.actor
                    && world.get::<EntityStorage>(container.owner).is_some_and(|storage| {
                        storage.open || !is_welded(world, container.owner)
                    })
            })),
            Self::Los { allow_current } => yes(
                (allow_current && context.current == Some(entity) && target.distance <= context.vision + 0.5)
                    || entities_in_range_unoccluded(world, context.actor, entity, context.vision + 0.5),
            ),
            Self::Distance(max) => {
                let limit = if max > 0.0 { max.min(context.vision) } else { context.vision };
                (target.distance / limit).clamp(0.0, 1.0)
            }
            Self::Health(state) => {
                let Some(damage) = world.get::<Damageable>(entity) else { return 0.0 };
                let Some(threshold) = state.and_then(|s| world.threshold_for_state(entity, s))
                    .or_else(|| world.incap_threshold(entity))
                else { return 0.0 };
                if threshold.float() <= 0.0 { return 0.0; }
                (1.0 - (damage.total_damage / threshold).float()).clamp(0.0, 1.0)
            }
        }
    }
}
