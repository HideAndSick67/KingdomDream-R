//! Правило CEIronGateRepairSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use super::*;

#[test]
fn only_nonempty_iron_bars_can_repair_gate() {
    let mut bar = Stack {
        stack_type: IRON_BAR.into(), count: 1, max_count_override: None,
        unlimited: false, throw_individually: false, base_layer: String::new(),
        is_composite: false, layer_states: Vec::new(), layer_function: Default::default(),
        half_on_alt_interact: true, animate_pickup: true,
    };
    assert!(is_bar(&bar));
    bar.count = 0;
    assert!(!is_bar(&bar));
    bar.stack_type = "CEBrassBar".into();
    bar.count = 2;
    assert!(!is_bar(&bar));
}
