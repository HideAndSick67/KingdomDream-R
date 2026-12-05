//! Content.{Shared,Server}/_CE/Currency @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Имперские номиналы, оценка монет и обменник.
//! Нет пока: выброса при разрушении.

mod payout;
pub(super) use payout::generate_money;

use astrocore_audio::{AudioParams, AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{EventWorldExt, LifecycleWorldExt, RegistryWorldExt};
use astrocore_map::{SpawnWorldExt, Transform, TransformWorldExt};
use astrocore_math::Vec2;
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Serialize};

use crate::{Side, examine::{Examined, loc}, interaction::InteractUsing,
    popups::{PopupType, PopupWorldExt}, pricing::get_price, stack, tag::TagWorldExt,
    verbs::{GetVerbs, Verb, VerbKind}, whitelist::EntityWhitelist};

#[derive(Debug, Clone, Copy)]
struct Coin {
    id: &'static str,
    value: i32,
    short: &'static str,
    pitch: f32,
}

const COPPER: Coin = Coin { id: "CECoinCopper1", value: 1, short: "cp", pitch: 0.9 };
const SILVER: Coin = Coin { id: "CECoinSilver1", value: 10, short: "sp", pitch: 1.1 };
const GOLD: Coin = Coin { id: "CECoinGold1", value: 100, short: "gp", pitch: 1.3 };
const PLATINUM: Coin = Coin { id: "CECoinPlatinum1", value: 1000, short: "pp", pitch: 1.5 };
const DENOMINATIONS: [Coin; 4] = [COPPER, SILVER, GOLD, PLATINUM];

#[derive(Component, Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct CECurrencyConverter {
    balance: i32,
    whitelist: Option<EntityWhitelist>,
    spawn_offset: Vec2,
    insert_sound: SoundSpecifier,
    coin_tag: String,
}

impl Default for CECurrencyConverter {
    fn default() -> Self {
        Self { balance: 0, whitelist: None, spawn_offset: Vec2::new(0.0, -0.4),
            insert_sound: SoundSpecifier::collection("CECoins"), coin_tag: "CECoin".into() }
    }
}

#[derive(Component, Debug, Default, Deserialize, Serialize)]
struct CECurrencyExaminable;

/// Монета уже принята; удаление сущности выполняется в конце такта.
#[derive(Component)]
struct Deposited;

fn display_values(amount: i32) -> [(Coin, i32); 3] {
    let amount = amount.max(0);
    [(GOLD, amount / GOLD.value),
     (SILVER, amount % GOLD.value / SILVER.value),
     (COPPER, amount % SILVER.value)]
}

pub(super) fn format_amount(world: &World, amount: i32) -> String {
    let values = display_values(amount);
    if values.iter().all(|(_, count)| *count == 0) {
        return format!(" {}", loc(world, "ce-trading-empty-price", &[]));
    }
    let mut result = String::new();
    for (coin, count) in values {
        if count > 0 {
            result.push(' ');
            result.push_str(&loc(world, &format!("ce-currency-examine-{}", coin.short),
                &[("coin", count.into())]));
        }
    }
    result
}

fn sound(world: &mut World, machine: Entity, spec: SoundSpecifier, pitch: f32) {
    let spec = spec.with_params(AudioParams { max_distance: 3.0, pitch, ..Default::default() });
    world.play_entity(&spec, machine, None);
}

fn insert(world: &mut World, machine: Entity, ev: &mut InteractUsing) {
    if ev.handled || world.get::<Deposited>(ev.used).is_some() { return; }
    let Some(data) = world.get::<CECurrencyConverter>(machine).cloned() else { return; };
    if !world.has_tag(ev.used, &data.coin_tag)
        || data.whitelist.as_ref().is_some_and(|filter| !filter.is_valid(world, ev.used))
    { return; }
    let price = get_price(world, ev.used, true);
    if !price.is_finite() || price < 1.0 || price > f64::from(i32::MAX) { return; }
    let Some(new_balance) = data.balance.checked_add(price as i32) else { return; };
    let Some(mut converter) = world.get_mut::<CECurrencyConverter>(machine) else { return; };
    converter.balance = new_balance;
    world.entity_mut(ev.used).insert(Deposited);
    world.queue_delete(ev.used);
    ev.handled = true;
    let text = loc(world, "ce-currency-converter-insert", &[("cash", price.into())]);
    world.popup_entity_for(&text, machine, ev.user, PopupType::Small);
    sound(world, machine, data.insert_sound, 1.0);
}

fn withdraw(world: &mut World, machine: Entity, coin: Coin) {
    let Some(data) = world.get::<CECurrencyConverter>(machine).cloned() else { return; };
    if data.balance < coin.value { return; }
    let (Some(mut at), Some(transform)) = (world.coordinates(machine), world.get::<Transform>(machine))
        else { return; };
    at.position += transform.local_rotation().rotate(data.spawn_offset);
    let Ok(created) = world.spawn_attached(coin.id, at) else { return; };
    let Some(mut config) = world.get_mut::<CECurrencyConverter>(machine) else {
        world.queue_delete(created);
        return;
    };
    config.balance -= coin.value;
    stack::try_merge_to_contacts(world, created);
    sound(world, machine, data.insert_sound, coin.pitch);
}

fn verbs(world: &mut World, machine: Entity, ev: &mut GetVerbs) {
    if ev.kind != VerbKind::Other || !ev.can_access || !ev.can_interact { return; }
    let category = loc(world, "ce-verb-categories-currency-converter", &[]);
    for (n, coin) in DENOMINATIONS.into_iter().enumerate() {
        let mut verb = Verb::new(VerbKind::Other,
            loc(world, &format!("ce-currency-converter-get-{}", coin.short), &[]),
            move |world| withdraw(world, machine, coin));
        verb.category = Some(category.clone());
        verb.priority = (n + 1) as i32;
        verb.close_menu = Some(false);
        verb.icon = Some(format!("/Textures/_CE/Objects/Materials/Currency/coin_{}.rsi/coin10.png", coin.short));
        ev.verbs.push(verb);
    }
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CECurrencyConverter>();
    world.register_data_component::<CECurrencyExaminable>();
    if !side.is_server() { return; }
    world.subscribe::<CECurrencyConverter, InteractUsing>(insert);
    world.subscribe::<CECurrencyConverter, GetVerbs>(verbs);
    world.subscribe::<CECurrencyConverter, Examined>(|world, machine, ev| {
        if let Some(state) = world.get::<CECurrencyConverter>(machine) {
            let title = loc(world, "ce-currency-converter-examine-title", &[]);
            ev.push_markup(title + &format_amount(world, state.balance), 0);
        }
    });
    world.subscribe::<CECurrencyExaminable, Examined>(|world, item, ev| {
        let amount = get_price(world, item, true) as i32;
        let title = loc(world, "ce-currency-examine-title", &[]);
        ev.push_markup(title + &format_amount(world, amount), 0);
    });
}

#[cfg(test)]
#[path = "currency_tests.rs"]
mod tests;
