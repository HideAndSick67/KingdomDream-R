//! Расходуемый свет: розжиг, горение, выгорание и заправка.
//! Источник: `Content.Server/Light/{Components/ExpendableLightComponent.cs,EntitySystems/ExpendableLightSystem.cs}`,
//! `Content.Shared/Light/Components/SharedExpendableLightComponent.cs` @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: зацикленный звук, мерцание и смена префикса надетой одежды.

use astrocore_audio::{AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{
    EventWorldExt, GameTime, GameWorldExt, MapInit, MetaData, Paused, RegistryWorldExt, Update,
};
use astrocore_light::PointLight;
use astrocore_math::Color;
use astrocore_net::AppearanceWorldExt;
use bevy_ecs::{component::Component, entity::Entity, query::Without, world::World};
use serde::{Deserialize, Serialize};

use crate::{
    Side, examine::loc, flammable::set_ignited,
    interaction::{InteractUsing, UseInHand},
    item::set_held_prefix,
    name_modifier::{RefreshNameModifiers, refresh_name_modifiers},
    stack::{Stack, StackWorldExt},
    tag::TagWorldExt,
    verbs::{GetVerbs, Verb, VerbKind},
};

mod fade;
#[cfg(feature = "client")]
mod visuals;

const STATE: &str = "enum.ExpendableLightVisuals.State";
const BEHAVIOR: &str = "enum.ExpendableLightVisuals.Behavior";

#[derive(Component, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ExpendableLight {
    #[serde(rename = "turnOnBehaviourID")]
    turn_on_behaviour: String,
    #[serde(rename = "fadeOutBehaviourID")]
    fade_out_behaviour: String,
    glow_duration: f32,
    fade_out_duration: f32,
    #[serde(rename = "refuelMaterialID")]
    refuel_material: Option<String>,
    refuel_material_time: f32,
    refuel_maximum_duration: f32,
    lit_sound: Option<SoundSpecifier>,
    die_sound: Option<SoundSpecifier>,
    icon_state_lit: Option<String>,
    icon_state_spent: Option<String>,
    sprite_shader_lit: Option<String>,
    sprite_shader_spent: Option<String>,
    glow_color_lit: Option<Color>,
}

impl Default for ExpendableLight {
    fn default() -> Self {
        Self {
            turn_on_behaviour: String::new(),
            fade_out_behaviour: String::new(),
            glow_duration: 900.0,
            fade_out_duration: 300.0,
            refuel_material: None,
            refuel_material_time: 15.0,
            refuel_maximum_duration: 1800.0,
            lit_sound: None,
            die_sound: None,
            icon_state_lit: None,
            icon_state_spent: None,
            sprite_shader_lit: None,
            sprite_shader_spent: None,
            glow_color_lit: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    BrandNew,
    Lit,
    Fading,
    Dead,
}

impl State {
    fn active(self) -> bool {
        matches!(self, Self::Lit | Self::Fading)
    }

    fn appearance(self) -> &'static str {
        match self {
            Self::BrandNew => "BrandNew",
            Self::Lit => "Lit",
            Self::Fading => "Fading",
            Self::Dead => "Dead",
        }
    }
}

#[derive(Component)]
struct Burn {
    state: State,
    remaining: f32,
    elapsed: f32,
    tracks: Vec<fade::Track>,
}

pub(super) fn permits_heat(world: &World, entity: Entity) -> bool {
    world.get::<ExpendableLight>(entity).is_none()
        || world.get::<Burn>(entity).is_some_and(|burn| burn.state.active())
}

fn on_init(world: &mut World, entity: Entity) {
    let Some(light) = world.get::<ExpendableLight>(entity) else {
        return;
    };
    let remaining = light.glow_duration.max(0.0);
    if world.get::<PointLight>(entity).is_none() {
        world.entity_mut(entity).insert(PointLight::default());
    }
    world.entity_mut(entity).insert(Burn {
        state: State::BrandNew,
        remaining,
        elapsed: 0.0,
        tracks: Vec::new(),
    });
    update_state(world, entity, State::BrandNew);
}

fn update_state(world: &mut World, entity: Entity, state: State) {
    let Some(config) = world.get::<ExpendableLight>(entity) else {
        return;
    };
    let behavior = match state {
        State::Lit => config.turn_on_behaviour.as_str(),
        State::Fading => config.fade_out_behaviour.as_str(),
        _ => "",
    }.to_owned();
    let sound = match state {
        State::Lit => config.lit_sound.clone(),
        State::Dead => config.die_sound.clone(),
        _ => None,
    };
    let tracks = fade::tracks(world, entity, &behavior);
    let Some(mut burn) = world.get_mut::<Burn>(entity) else {
        return;
    };
    burn.state = state;
    burn.elapsed = 0.0;
    burn.tracks = tracks;
    if let Some(mut point) = world.get_mut::<PointLight>(entity) {
        point.enabled = state.active();
    }
    if state.active() {
        apply_fade(world, entity);
    }
    world.set_appearance(entity, STATE, state.appearance().to_owned());
    world.set_appearance(entity, BEHAVIOR, behavior);
    set_ignited(world, entity, state.active());
    match state {
        State::Lit => set_held_prefix(world, entity, Some("lit".to_owned())),
        State::BrandNew | State::Dead => set_held_prefix(world, entity, Some("unlit".to_owned())),
        State::Fading => {}
    }
    if state == State::Dead {
        world.add_tag(entity, "Trash");
    }
    if matches!(state, State::BrandNew | State::Dead) {
        refresh_name_modifiers(world, entity);
    }
    if let Some(sound) = sound.as_ref() {
        world.play_entity(sound, entity, None);
    }
}

fn apply_fade(world: &mut World, entity: Entity) {
    let Some(burn) = world.get::<Burn>(entity) else { return; };
    let (mut radius, mut energy) = (None, None);
    for track in &burn.tracks {
        let value = Some(track.value_at(burn.elapsed));
        match track.property {
            fade::Property::Radius => radius = value,
            fade::Property::Energy => energy = value,
        }
    }
    if let Some(mut light) = world.get_mut::<PointLight>(entity) {
        if let Some(value) = radius && light.radius != value {
            light.radius = value;
        }
        if let Some(value) = energy && light.energy != value {
            light.energy = value;
        }
    }
}

fn ignite(world: &mut World, entity: Entity) {
    if world.get::<Burn>(entity).is_none_or(|burn| burn.state != State::BrandNew)
        || world.get::<Paused>(entity).is_some()
        || world.get::<MetaData>(entity).is_some_and(MetaData::terminating)
    {
        return;
    }
    update_state(world, entity, State::Lit);
}

fn refuel(world: &mut World, entity: Entity, event: &mut InteractUsing) {
    if event.handled {
        return;
    }
    let (Some(config), Some(burn), Some(stack)) = (
        world.get::<ExpendableLight>(entity),
        world.get::<Burn>(entity),
        world.get::<Stack>(event.used),
    ) else { return; };
    let added = config.refuel_material_time;
    let next = burn.remaining + added;
    if config.refuel_material.as_deref() != Some(stack.stack_type.as_str())
        || !added.is_finite() || added <= 0.0 || !next.is_finite()
        || next >= config.refuel_maximum_duration
    {
        return;
    }
    let spent = burn.state == State::Dead;
    if !world.try_use_stack(event.used, 1) {
        return;
    }
    if let Some(mut burn) = world.get_mut::<Burn>(entity) {
        burn.remaining = if spent { added } else { next };
    }
    if spent {
        update_state(world, entity, State::BrandNew);
    } else {
        event.handled = true;
    }
}

fn tick(world: &mut World) {
    let Some(dt) = world.get_resource::<GameTime>().map(GameTime::frame_time)
        .filter(|dt| dt.is_finite() && *dt > 0.0) else { return; };
    let mut query = world.query_filtered::<(Entity, &Burn), Without<Paused>>();
    let active: Vec<_> = query.iter(world)
        .filter_map(|(entity, burn)| burn.state.active().then_some(entity))
        .collect();
    for entity in active {
        if world.get::<MetaData>(entity).is_some_and(MetaData::terminating) {
            continue;
        }
        let Some(mut burn) = world.get_mut::<Burn>(entity) else { continue; };
        burn.remaining -= dt;
        burn.elapsed += dt;
        if burn.remaining > 0.0 {
            apply_fade(world, entity);
        } else if burn.state == State::Lit {
            let duration = world.get::<ExpendableLight>(entity)
                .map_or(0.0, |config| config.fade_out_duration.max(0.0));
            if let Some(mut burn) = world.get_mut::<Burn>(entity) {
                burn.remaining = duration;
            }
            update_state(world, entity, State::Fading);
        } else {
            if let Some(mut burn) = world.get_mut::<Burn>(entity) {
                burn.remaining = 0.0;
            }
            update_state(world, entity, State::Dead);
        }
    }
}

pub(super) fn install(world: &mut World, side: Side) {
    world.register_data_component::<ExpendableLight>();
    if !side.is_server() {
        #[cfg(feature = "client")]
        visuals::install(world);
        return;
    }
    world.subscribe::<ExpendableLight, MapInit>(|world, entity, _| on_init(world, entity));
    world.subscribe::<ExpendableLight, UseInHand>(|world, entity, event| {
        if !event.handled {
            ignite(world, entity);
            event.handled = true;
        }
    });
    world.subscribe::<ExpendableLight, InteractUsing>(refuel);
    world.subscribe::<ExpendableLight, GetVerbs>(|world, entity, event| {
        if event.kind == VerbKind::Activation && event.can_access && event.can_interact
            && world.get::<Burn>(entity).is_some_and(|burn| burn.state == State::BrandNew)
        {
            event.verbs.push(Verb::new(
                VerbKind::Activation, loc(world, "expendable-light-start-verb", &[]),
                move |world| ignite(world, entity),
            ));
        }
    });
    world.subscribe::<ExpendableLight, RefreshNameModifiers>(|world, entity, event| {
        if world.get::<Burn>(entity).is_some_and(|burn| burn.state == State::Dead) {
            event.add_modifier("expendable-light-spent-prefix", 0, Vec::new());
        }
    });
    world.add_game_systems(Update, tick);
}
