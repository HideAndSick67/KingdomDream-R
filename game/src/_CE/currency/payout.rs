//! Content.Server/_CE/Currency/CECurrencySystem.Converter.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Выдача суммы от платины к меди, стопками по ограничениям исходных прототипов.
//! При недоступном номинале сохраняется остаток; работа за одну операцию ограничена.

use astrocore_map::{EntityCoordinates, SpawnWorldExt};
use bevy_ecs::world::World;
use crate::stack::StackWorldExt;
use super::DENOMINATIONS;

const MAX_STACKS_PER_PAYOUT: usize = 128;

pub(crate) fn generate_money(world: &mut World, mut unpaid: i32, at: EntityCoordinates) -> i32 {
    let mut stacks = 0;
    for coin in DENOMINATIONS.into_iter().rev() {
        while unpaid >= coin.value {
            if stacks == MAX_STACKS_PER_PAYOUT { return unpaid; }
            let Ok(item) = world.spawn_attached(coin.id, at) else { break; };
            let size = (unpaid / coin.value).min(world.stack_max_count(item).max(1));
            world.set_stack_count(item, size);
            unpaid -= size * coin.value;
            stacks += 1;
        }
    }
    unpaid
}
