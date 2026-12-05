//! Два исходных состояния слоя из Resources/Prototypes/_CE/Entities/Effects/misc.yml,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_client::Sprite;
use astrocore_ecs::{ComponentStartup, EventWorldExt};
use bevy_ecs::world::World;

use super::CEMagicSparkVariant;

pub(super) fn install(world: &mut World) {
    world.subscribe::<CEMagicSparkVariant, ComponentStartup>(|world, entity, _| {
        let diagonal = crate::random::random(world).prob(0.5);
        if let Some(mut sprite) = world.get_mut::<Sprite>(entity)
            && let Some(index) = sprite.layer_index("random")
        {
            sprite.layers[index].state = Some(if diagonal { "electrified_diagonal" } else { "electrified" }.into());
        }
    });
}
