//! Теги YAML и OnEquip по `KDEnchantmentEntry.cs` @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use super::*;
use astrocore_data::{from_node, parse_yaml, to_node};

#[test]
fn mana_on_equip_defaults_and_other_effects_remain_in_data() {
    let input = parse_yaml(
        "enchantments:\n- effect: !type:KDEnchantManaRegenEffect {value: 2.5}\n- effect: !type:KDEnchantSpeedEffect {value: 10}\n- effect: !type:KDEnchantManaRegenEffect {value: 3}\n  trigger: InHand\n",
    ).unwrap();
    let component: Enchantments = from_node(&input).unwrap();
    assert_eq!(component.enchantments[0].equipped_mana(), Some(2.5));
    assert_eq!(component.enchantments[1].equipped_mana(), None);
    assert_eq!(component.enchantments[2].equipped_mana(), None);
    let saved = to_node(&component).unwrap();
    let restored: Enchantments = from_node(&saved).unwrap();
    assert_eq!(restored.enchantments[1].effect.tag.as_deref(), Some("type:KDEnchantSpeedEffect"));
}
