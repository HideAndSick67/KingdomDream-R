//! KDFirepitSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
use astrocore_audio::{AmbientSound, SoundSpecifier};
use astrocore_map::MapId;
use astrocore_math::Vec2;
use astrocore_net::{Appearance, AppearanceValue};

use super::*;

#[test]
fn ignition_and_extinguishing_keep_identity_and_synchronize_components() {
    let mut world = crate::testing::world_with("");
    let pit = world.spawn((
        KDFirepit::default(),
        Appearance::default(),
        PointLight::default(),
        AmbientSound { enabled: false, range: 5.0, volume: -5.0, sound: SoundSpecifier::path("/Audio/Ambience/Objects/fireplace.ogg") },
        crate::flammable::IgnitionSource::default(),
    )).id();

    set_burning(&mut world, pit, true);
    assert!(world.get::<PointLight>(pit).unwrap().enabled);
    assert!(world.get::<AmbientSound>(pit).unwrap().enabled);
    assert!(world.get::<crate::flammable::IgnitionSource>(pit).unwrap().ignited);
    assert_eq!(world.appearance(pit, VISUAL), Some(&AppearanceValue::Bool(true)));

    ExtinguishFirepit(-1.5).apply(&mut world, pit, 5.0, None);
    assert!(!burning(&world, pit));
    assert!(!world.get::<PointLight>(pit).unwrap().enabled);
    assert!(!world.get::<AmbientSound>(pit).unwrap().enabled);
    assert!(!world.get::<crate::flammable::IgnitionSource>(pit).unwrap().ignited);
    assert_eq!(world.appearance(pit, VISUAL), Some(&AppearanceValue::Bool(false)));
}

#[test]
fn heat_radius_does_not_cross_decks() {
    let map = MapId(1);
    let pit = MapCoordinates::on_level(map, Vec2::ZERO, -1);
    let offset = Vec2::new(0.6, 0.0);
    assert!(near(pit, MapCoordinates::on_level(map, offset, -1), 0.65));
    assert!(!near(pit, MapCoordinates::on_level(map, offset, 0), 0.65));
    assert!(!near(pit, MapCoordinates::on_level(map, Vec2::X, -1), 0.65));
}
