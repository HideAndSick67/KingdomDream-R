//! OnEssenceStartup, OnMagicScanAttempt и OnExamine из CP14MagicEssenceSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: переносов и извлечения из хранилища.

use astrocore_ecs::{
    ComponentStartup, EventWorldExt, LifecycleWorldExt, MetaData, RegistryWorldExt,
};
use astrocore_net::NetRegistryWorldExt;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, world::World};

use crate::{
    Side,
    examine::{Examined, loc},
    inventory::InventoryWorldExt,
    stack::Stack,
};

use super::components::{EssenceContainer, EssenceScanner};

#[derive(Default)]
struct Scan {
    can_scan: bool,
}

pub(in crate::kd) fn install(world: &mut World, side: Side) {
    world.register_data_component_as::<EssenceContainer>("CP14MagicEssenceContainer");
    world.register_data_component_as::<EssenceScanner>("CP14MagicEssenceScanner");
    world.register_net_serde::<EssenceContainer>();
    world.subscribe::<EssenceScanner, Scan>(|_, _, scan| scan.can_scan = true);
    world.subscribe::<EssenceContainer, Examined>(examine);
    if side.is_server() {
        world.subscribe::<EssenceContainer, ComponentStartup>(|world, item, _| {
            if world.get::<MetaData>(item).and_then(|meta| meta.prototype.as_deref()) == Some("CEWoodLog") {
                world.remove_comp::<EssenceContainer>(item);
            }
        });
    }
}

fn examine(world: &mut World, item: Entity, event: &mut Examined) {
    let Some(scanner) = world.slot_entity(event.examiner, "eyes") else {
        return;
    };
    let mut scan = Scan::default();
    world.raise(scanner, &mut scan);
    if !scan.can_scan {
        return;
    }
    let (Some(container), Some(prototypes)) = (
        world.get::<EssenceContainer>(item),
        world.get_resource::<Prototypes>(),
    ) else {
        return;
    };
    let stack = world.get::<Stack>(item).map_or(1, |stack| stack.count);
    let mut description = loc(world, "cp14-magic-essence-title", &[]);
    for (kind, amount) in &container.essences {
        let Some(data) = prototypes.resolved_node("magicType", kind) else {
            continue;
        };
        let name = data.get("name").and_then(|node| node.as_str()).unwrap_or(kind);
        let color = data.get("color").and_then(|node| node.as_str()).unwrap_or("#ffffff");
        let count = i64::from(*amount) * i64::from(stack);
        description.push_str(&format!("\n[color={color}]{}[/color]: x{count}", loc(world, name, &[])));
    }
    event.push_markup(description, 0);
}
