//! Контракт линейного затухания из FadeBehaviour @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_data::parse_yaml;

use super::{Property, track};

#[test]
fn torch_fade_uses_its_yaml_radius_and_duration() {
    let yaml = "- !type:FadeBehaviour\n  id: fade_out\n  maxDuration: 4.0\n  startValue: 6.0\n  endValue: 1.0\n";
    let data = parse_yaml(yaml).unwrap();
    let node = &data.as_seq().unwrap()[0];
    assert!(track(node, "turn_on").is_none());
    let parsed = track(node, "fade_out").unwrap();
    assert!(matches!(parsed.property, Property::Radius));
    assert_eq!(parsed.value_at(0.0), 6.0);
    assert_eq!(parsed.value_at(2.0), 3.5);
    assert_eq!(parsed.value_at(5.0), 1.0);
}
