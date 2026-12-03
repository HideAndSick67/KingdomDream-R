//! Юнит-тесты модуля inventory_flags для переноса КД.

use super::*;
use crate::inventory::SlotFlags;
use astrocore_data::{from_node, parse_yaml};

fn decode(value: &str) -> SlotFlags {
    from_node(&parse_yaml(value).unwrap()).unwrap()
}

#[test]
fn ce_flags_keep_original_wire_bits() {
    for (i, flag) in [
        "ring",
        "pants",
        "shirt",
        "cloak",
        "underclothing",
        "back2",
        "wristRight",
        "wristLeft",
        "crause",
    ]
    .into_iter()
    .enumerate()
    {
        let decoded: SlotFlags = decode(flag);
        assert_eq!(decoded, SlotFlags(1 << (16 + i)));
        assert_eq!(named(flag), Some(decoded.0));
    }
}

#[test]
fn cloak_does_not_replace_vanilla_neck() {
    let cloak: SlotFlags = decode("cloak");
    let neck: SlotFlags = decode("neck");
    let combined: SlotFlags = decode("[Cloak, Neck]");
    assert_eq!(neck, SlotFlags(1 << 7));
    assert!(!cloak.intersects(neck));
    assert_eq!(combined, SlotFlags(cloak.0 | neck.0));
    assert!(from_node::<SlotFlags>(&parse_yaml("not_a_slot").unwrap()).is_err());
}
