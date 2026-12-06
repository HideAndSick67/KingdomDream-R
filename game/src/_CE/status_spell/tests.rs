//! Принимает вложенный оригинальный тег CESpellApplyEntityEffect.

use std::sync::Arc;

use super::*;
use crate::entity_effects::{EffectKind, EffectsWorldExt};

#[derive(Debug)]
struct Dummy;

impl EffectKind for Dummy {
    fn apply(&self, _: &mut World, _: Entity, _: f32, _: Option<Entity>) {}
}

#[test]
fn parses_only_supported_wrapper_and_preserves_effect_order() {
    let mut world = World::new();
    world.register_effect("First", |_| Some(Arc::new(Dummy)));
    world.register_effect("Second", |_| Some(Arc::new(Dummy)));
    let mut fields = astrocore_data::DataMap::new();
    fields.insert("effects", DataNode::seq(vec![
        DataNode::null().with_tag("type:First"),
        DataNode::null().with_tag("type:Second"),
    ]));
    let supported = DataNode::map(fields.clone()).with_tag("type:CESpellApplyEntityEffect");
    let unsupported = DataNode::map(fields).with_tag("type:CESpellOther");
    let parsed = parse_wrappers(&mut world, &[unsupported, supported]);
    assert_eq!(parsed.iter().map(|v| v.name.as_str()).collect::<Vec<_>>(), vec!["First", "Second"]);
}
