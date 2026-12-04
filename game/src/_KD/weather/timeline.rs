//! Независимые фазы осадков на общей карте. Источник: SetWeather, StartWeather и GetPercent,
//! Content.Shared/Weather/SharedWeatherSystem.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Нет пока: отдельного управления осадками одного этажа (в КД сеть меняется целиком).

use bevy_ecs::component::Component;
use serde::{Deserialize, Serialize};

use super::FADE;

#[derive(Component, Debug, Clone, Default, Deserialize, Serialize)]
pub(crate) struct NetworkWeather {
    pub(super) phases: Vec<WeatherPhase>,
}

impl NetworkWeather {
    pub(super) fn active(&self, now: f64) -> impl Iterator<Item = &WeatherPhase> {
        self.phases.iter().filter(move |phase| phase.active_at(now))
    }

    pub(super) fn change(&mut self, prototype: String, now: f64, ends_at: Option<f64>) {
        let mut updated = false;
        for phase in &mut self.phases {
            if phase.prototype == prototype && phase.active_at(now) {
                phase.ends_at = ends_at;
                updated = true;
            } else {
                phase.shorten(now);
            }
        }
        if updated {
            return;
        }
        self.phases.retain(|phase| phase.prototype != prototype);
        self.phases.push(WeatherPhase { prototype, starts_at: now, ends_at });
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub(super) struct WeatherPhase {
    pub prototype: String,
    pub starts_at: f64,
    pub ends_at: Option<f64>,
}

impl WeatherPhase {
    pub fn active_at(&self, now: f64) -> bool {
        self.ends_at.is_none_or(|end| now < end)
    }

    pub fn strength(&self, now: f64) -> f32 {
        let left = self.ends_at.map_or(f64::INFINITY, |end| end - now);
        if left < FADE {
            (left / FADE).clamp(0.0, 1.0) as f32
        } else {
            ((now - self.starts_at) / FADE).clamp(0.0, 1.0) as f32
        }
    }

    pub fn shorten(&mut self, now: f64) {
        let deadline = now + FADE;
        if self.ends_at.is_none_or(|end| end > deadline) {
            self.ends_at = Some(deadline);
        }
    }
}
