//! Неизменная смесь наружного воздуха, отдельная для каждого мирового Z карты.
//! Источник: Content.Server/Atmos/EntitySystems/AtmosphereSystem.{Map,GridAtmosphere}.cs
//! и MapAtmosphere в файлах Vicho, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: обновления от погоды и пересчёта уже поставленных смесей после переноса грида.

use std::collections::BTreeMap;

use astrocore_data::DataNode;
use astrocore_map::{Map, MapLoaded, MapPreserved, Transform, TransformWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};

use super::GasMixture;
use super::gas::{TCMB, TMAX};

#[derive(Clone)]
struct Layer {
    mixture: GasMixture,
    space: bool,
    source: Entity,
}

#[derive(Component, Default)]
struct MapAir(BTreeMap<i16, Layer>);

fn decode(node: &DataNode, source: Entity) -> Option<Layer> {
    let space = !node.get("space").and_then(DataNode::as_str)
        .is_some_and(|value| value.eq_ignore_ascii_case("false"));
    let mut mixture = if let Some(raw) = node.get("mixture") {
        GasMixture::from_node(raw)?
    } else if space {
        GasMixture::space()
    } else {
        return None;
    };
    if !mixture.volume.is_finite() || mixture.volume <= 0.0
        || !(TCMB..=TMAX).contains(&mixture.temperature())
        || !mixture.moles.iter().all(|moles| moles.is_finite() && *moles >= 0.0)
    {
        return None;
    }
    mixture.immutable = true;
    Some(Layer { mixture, space, source })
}

pub(super) fn adopt(world: &mut World, loaded: &MapLoaded) {
    // При load_floor исходный Map остаётся корневым гридом этажа. Сам компонент
    // MapAtmosphere не регистрируем: загрузчик/сохранение сохраняют оригинальный YAML.
    for &source in loaded.maps.iter().chain(loaded.grids.iter().filter(|e| !loaded.maps.contains(e))) {
        let Some(node) = world.get::<MapPreserved>(source)
            .and_then(|raw| raw.components.iter().find(|n| n.type_name() == Some("MapAtmosphere")))
        else {
            continue;
        };
        let Some(layer) = decode(node, source) else { continue; };
        let map = if world.get::<Map>(source).is_some() {
            Some(source)
        } else {
            world.get::<Transform>(source).and_then(Transform::map)
        };
        let (Some(map), Some(pose)) = (map, world.world_transform(source)) else { continue; };
        if world.get::<MapAir>(map).is_none() {
            world.entity_mut(map).insert(MapAir::default());
        }
        if let Some(mut air) = world.get_mut::<MapAir>(map) {
            air.0.insert(pose.level, layer);
        }
    }
}

fn layer_at(world: &World, map: Entity, z: i16) -> Option<&Layer> {
    let layer = world.get::<MapAir>(map)?.0.get(&z)?;
    if layer.source != map
        && (world.get::<Transform>(layer.source).and_then(Transform::map) != Some(map)
            || world.world_transform(layer.source)?.level != z)
    {
        return None;
    }
    Some(layer)
}

pub(super) fn sample(world: &World, grid: Entity, local_z: i16) -> (GasMixture, bool) {
    let layer = (|| {
        let map = world.get::<Transform>(grid)?.map()?;
        let z = world.world_transform(grid)?.level.checked_add(local_z)?;
        layer_at(world, map, z)
    })();
    layer.map_or_else(|| (GasMixture::space(), true), |l| (l.mixture.clone(), l.space))
}

#[cfg(test)]
mod tests;
