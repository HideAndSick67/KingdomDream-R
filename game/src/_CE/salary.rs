//! Content.Server/_CE/Salary/{CESalarySystem,CESalaryPayrollComponent,CESalaryCounterComponent}.cs
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Жалованье только должностям с исходным CESalaryCounter, выдача с платформы при питании.

use std::time::Duration;
use astrocore_audio::{AudioParams, AudioWorldExt, SoundSpecifier};
use astrocore_ecs::{ComponentInit, EntityUnpaused, EventWorldExt, GameTime, MapInit, RegistryWorldExt};
use astrocore_map::{SpawnWorldExt, TransformWorldExt};
use bevy_ecs::{component::Component, entity::Entity, world::World};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{Side, examine::{Examined, loc}, interaction::InteractHand,
    popups::{PopupType, PopupWorldExt}, power};
use super::currency::{format_amount, generate_money};

#[derive(Component, Debug, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct CESalaryCounter {
    #[serde(deserialize_with = "seconds")]
    next_salary_time: Duration,
    #[serde(deserialize_with = "seconds")]
    frequency: Duration,
    salary: i32,
    unpaid_salary: i32,
}

impl Default for CESalaryCounter {
    fn default() -> Self {
        Self { next_salary_time: Duration::ZERO, frequency: Duration::from_secs(12 * 60),
            salary: 100, unpaid_salary: 0 }
    }
}

fn seconds<'de, D: Deserializer<'de>>(de: D) -> Result<Duration, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Value { Seconds(f64), Text(String), Serialized { secs: u64, nanos: u32 } }
    match Value::deserialize(de)? {
        Value::Seconds(n) => Duration::try_from_secs_f64(n).map_err(serde::de::Error::custom),
        Value::Serialized { secs, nanos } => Ok(Duration::new(secs, nanos)),
        Value::Text(text) => {
            let text = text.trim();
            let (raw, mul) = if let Some(n) = text.strip_suffix('m') { (n, 60.0) }
                else if let Some(n) = text.strip_suffix('h') { (n, 3600.0) }
                else { (text.strip_suffix('s').unwrap_or(text), 1.0) };
            let number = raw.trim().parse::<f64>().map_err(serde::de::Error::custom)?;
            Duration::try_from_secs_f64(number * mul).map_err(serde::de::Error::custom)
        }
    }
}

impl CESalaryCounter {
    fn update(&mut self, now: Duration) {
        if self.frequency.is_zero() { return; }
        if self.next_salary_time.is_zero() {
            self.next_salary_time = now.saturating_add(self.frequency);
            return;
        }
        if now < self.next_salary_time { return; }
        let elapsed = now.saturating_sub(self.next_salary_time);
        let periods = 1 + elapsed.as_nanos() / self.frequency.as_nanos();
        let increase = i32::try_from(periods).unwrap_or(i32::MAX).saturating_mul(self.salary);
        self.unpaid_salary = self.unpaid_salary.saturating_add(increase);
        let rem = elapsed.as_nanos() % self.frequency.as_nanos();
        let remainder = Duration::new((rem / 1_000_000_000) as u64, (rem % 1_000_000_000) as u32);
        self.next_salary_time = now.saturating_add(self.frequency - remainder);
    }
}

#[derive(Component, Debug, Clone, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
struct CESalaryPayroll {
    buy_sound: SoundSpecifier,
    buy_visual: String,
}

impl Default for CESalaryPayroll {
    fn default() -> Self {
        Self { buy_sound: SoundSpecifier::path("/Audio/_CE/Effects/cash.ogg").with_params(
            AudioParams { variation: Some(0.1), ..Default::default() }),
            buy_visual: "CECashImpact".into() }
    }
}

fn now(world: &World) -> Duration {
    world.get_resource::<GameTime>().map(GameTime::cur_time).unwrap_or_default()
}

fn init(world: &mut World, uid: Entity) {
    let time = now(world);
    if let Some(mut counter) = world.get_mut::<CESalaryCounter>(uid)
        && counter.next_salary_time.is_zero()
    { counter.update(time); }
}

fn update(world: &mut World, uid: Entity) -> Option<(i32, Duration)> {
    let time = now(world);
    let mut counter = world.get_mut::<CESalaryCounter>(uid)?;
    counter.update(time);
    Some((counter.unpaid_salary, counter.next_salary_time.saturating_sub(time)))
}

fn examined(world: &mut World, _: Entity, ev: &mut Examined) {
    let Some((unpaid, remaining)) = update(world, ev.examiner) else {
        ev.push_markup(loc(world, "ce-salary-payroll-examine-unsupported-job", &[]), 0);
        return;
    };
    if unpaid <= 0 {
        ev.push_markup(loc(world, "ce-salary-payroll-examine-empty", &[]), 0);
    } else {
        ev.push_markup(loc(world, "ce-salary-payroll-examine",
            &[("count", format_amount(world, unpaid).into())]), 0);
    }
    let time = format!("{:02}:{:02}", remaining.as_secs() / 60, remaining.as_secs() % 60);
    ev.push_markup(loc(world, "ce-salary-payroll-examine-timer", &[("time", time.into())]), 0);
}

fn clicked(world: &mut World, platform: Entity, ev: &mut InteractHand) {
    if ev.handled || !power::is_powered(world, platform) { return; }
    let user = ev.user;
    let amount = update(world, user).map(|(unpaid, _)| unpaid);
    let unpaid = match amount {
        Some(value) if value > 0 => value,
        other => {
            let key = if other.is_none() { "ce-salary-payroll-examine-unsupported-job" }
                else { "ce-salary-payroll-examine-empty" };
            let text = loc(world, key, &[]);
            world.popup_entity_for(&text, user, user, PopupType::Small);
            return;
        }
    };
    let (Some(at), Some(payroll)) = (world.coordinates(platform), world.get::<CESalaryPayroll>(platform).cloned())
        else { return; };
    let remaining = generate_money(world, unpaid, at);
    if remaining == unpaid { return; }
    if let Some(mut counter) = world.get_mut::<CESalaryCounter>(user) { counter.unpaid_salary = remaining; }
    if let Some(point) = world.map_coordinates(platform) { world.play_at(&payroll.buy_sound, point, None); }
    let _ = world.spawn_attached(&payroll.buy_visual, at);
}

pub(crate) fn install(world: &mut World, side: Side) {
    world.register_data_component::<CESalaryCounter>();
    world.register_data_component::<CESalaryPayroll>();
    if !side.is_server() { return; }
    world.subscribe::<CESalaryCounter, ComponentInit>(|world, uid, _| init(world, uid));
    world.subscribe::<CESalaryCounter, MapInit>(|world, uid, _| init(world, uid));
    world.subscribe::<CESalaryCounter, EntityUnpaused>(|world, uid, event| {
        if let Some(mut counter) = world.get_mut::<CESalaryCounter>(uid)
            && !counter.next_salary_time.is_zero()
        { counter.next_salary_time = counter.next_salary_time.saturating_add(event.paused_for); }
    });
    world.subscribe::<CESalaryPayroll, InteractHand>(clicked);
    world.subscribe::<CESalaryPayroll, Examined>(examined);
}

#[cfg(test)]
#[path = "salary_tests.rs"]
mod tests;
