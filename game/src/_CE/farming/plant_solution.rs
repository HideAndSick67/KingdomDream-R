//! Подключение исходного именованного раствора растения к нативной химии Astrocore.
//! Источник: Content.Shared/_CE/Farming/Components/CEPlantMetabolizerComponent.cs,
//! Resources/Prototypes/_CE/Entities/Structures/Nature/Plants/Base/resource.yml
//! @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: общий адаптер старых контейнеров и их переопределений на карте.

use astrocore_data::from_node;
use astrocore_ecs::{LifecycleWorldExt, MetaData};
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, world::World};

use crate::{solution::Solution, solution_container::{SolutionComponent, SolutionManager}};

pub(super) fn initialize(world: &mut World, entity: Entity, name: &str) {
    // Если раствор уже создан или задан нативный менеджер, не заменяем их.
    if world.get::<SolutionComponent>(entity).is_some() || world.get::<SolutionManager>(entity).is_some() {
        return;
    }
    let Some(solution) = read_definition(world, entity, name) else { return; };
    world.add_comp(entity, SolutionComponent { id: name.to_owned(), solution });
}

fn read_definition(world: &World, entity: Entity, name: &str) -> Option<Solution> {
    let prototype = world.get::<MetaData>(entity)?.prototype.as_deref()?;
    let prototypes = world.get_resource::<Prototypes>()?;
    let component = prototypes.entity_or_abstract(prototype)?.component("SolutionContainerManager")?;
    let definition = component.node.get("solutions")?.get(name)?;
    from_node(definition).ok()
}
