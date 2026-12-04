//! Кривые из SharedLightCycleSystem.cs и CEDayCycleSystem.cs,
//! настройки LightCycleComponent.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_math::Color;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Cycle {
    pub(super) duration: f32,
    pub(super) offset: f32,
    pub(super) initial_offset: bool,
    pub(super) original_color: Option<Color>,
    enabled: bool,
    day_duration_multiplier: f32,
    night_duration_multiplier: f32,
    min_light_level: f32,
    max_light_level: f32,
    clip_light: f32,
    clip_level: Color,
    min_level: Color,
    max_level: Color,
}

impl Default for Cycle {
    fn default() -> Self {
        Self {
            duration: 1440.0,
            offset: 600.0,
            initial_offset: false,
            original_color: None,
            enabled: true,
            day_duration_multiplier: 1.0,
            night_duration_multiplier: 1.0,
            min_light_level: 0.3,
            max_light_level: 3.0,
            clip_light: 1.25,
            clip_level: Color::rgba(1.0, 1.0, 1.25, 1.0),
            min_level: Color::rgba(0.1, 0.15, 0.5, 1.0),
            max_level: Color::rgba(2.0, 2.0, 5.0, 1.0),
        }
    }
}

fn multiplier(value: f32) -> f64 {
    if value.is_finite() && value > 0.0 { f64::from(value) } else { 1.0 }
}

fn wave(time: f32, period: f32, crest: f32, low: f32, exponent: i32) -> f32 {
    let low = low.max(0.0);
    let crest = crest.max(0.0);
    let phase = std::f32::consts::PI * time / period;
    (crest - low) * phase.sin().powi(exponent) + low
}

impl Cycle {
    fn phase(&self, elapsed: f64) -> f32 {
        let period = f64::from(self.duration);
        let raw = (elapsed + f64::from(self.offset)).rem_euclid(period) / period;
        let day = multiplier(self.day_duration_multiplier);
        let night = multiplier(self.night_duration_multiplier);
        let day_part = day / (day + night);
        let warped = if raw < day_part {
            raw / day_part * 0.5
        } else {
            0.5 + (raw - day_part) / (1.0 - day_part) * 0.5
        };
        (warped * period) as f32
    }

    pub(super) fn intensity(&self, elapsed: f64) -> f32 {
        wave(self.phase(elapsed), self.duration.max(1.0), self.max_light_level, self.min_light_level, 6)
            .min(self.clip_light)
    }

    pub(super) fn color_at(&self, base: Color, elapsed: f64) -> Color {
        if !self.enabled {
            return base;
        }
        let time = self.phase(elapsed);
        let period = self.duration.max(1.0);
        let level = self.intensity(elapsed);
        let red = wave(time, period, self.max_level.r, self.min_level.r, 4).min(self.clip_level.r);
        let green = wave(time, period, self.max_level.g, self.min_level.g, 10).min(self.clip_level.g);
        let blue = wave(time + period / 4.0, period / 2.0, self.max_level.b, self.min_level.b, 2)
            .min(self.clip_level.b);
        let [r, g, b, a] = base.to_bytes();
        let channel = |value: u8, curve: f32| (f32::from(value) * curve * level) as u8;
        Color::from_bytes([channel(r, red), channel(g, green), channel(b, blue), a])
    }
}

#[cfg(test)]
#[path = "curve_tests.rs"]
mod tests;
