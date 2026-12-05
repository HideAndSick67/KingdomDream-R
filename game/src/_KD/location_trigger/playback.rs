//! Content.Shared/_KD/LocationTrigger/KDFadingSoundSystem.cs и
//! Content.Client/_KD/LocationTrigger/KDLocationTriggerClientSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Управление громкостью в дБ и остановка своего потока; музыка и объявление независимы.
//! Нет пока: отдельный регулятор фоновой музыки.

use astrocore_audio::{AudioWorldExt, SoundSource, SoundSpecifier, SoundStream, volume_to_gain};
use bevy_ecs::world::World;

pub(super) struct Clip {
    stream: SoundStream,
    floor: f32,
    volume: f32,
    target: f32,
    remaining: f32,
    stop: bool,
    timed_fade: Option<(f32, f32)>,
    natural_remaining: Option<f32>,
}

impl Clip {
    pub(super) fn start(world: &mut World, sound: &SoundSpecifier, fade_in: f32,
                        timed_fade: Option<(f32, f32)>, natural_remaining: Option<f32>) -> Option<Self> {
        let stream = world.play_local_controlled_stream(sound, SoundSource::Global)?;
        let floor = (-40.0 - sound.params().volume).min(0.0);
        let volume = if fade_in > 0.0 { floor } else { 0.0 };
        world.set_local_loop_gain(stream, volume_to_gain(volume));
        Some(Self { stream, floor, volume, target: 0.0, remaining: fade_in.max(0.0),
            stop: false, timed_fade, natural_remaining })
    }

    pub(super) fn fade_out(&mut self, seconds: f32) {
        self.stop = true;
        self.target = self.floor;
        self.remaining = seconds.max(0.0);
        self.timed_fade = None;
    }

    pub(super) fn cut(self, world: &mut World) { world.stop_stream(self.stream); }

    pub(super) fn tick(&mut self, world: &mut World, mut dt: f32) -> bool {
        if let Some(left) = &mut self.natural_remaining {
            *left -= dt;
            if *left <= 0.0 {
                world.stop_stream(self.stream);
                return false;
            }
        }
        if let Some((left, fade)) = self.timed_fade {
            if left <= dt {
                self.fade_out(fade);
                dt -= left;
            } else {
                self.timed_fade = Some((left - dt, fade));
            }
        }
        if self.remaining <= dt {
            self.remaining = 0.0;
            self.volume = self.target;
            if self.stop {
                world.stop_stream(self.stream);
                return false;
            }
        } else {
            self.volume += (self.target - self.volume) * (dt / self.remaining);
            self.remaining -= dt;
        }
        world.set_local_loop_gain(self.stream, volume_to_gain(self.volume));
        true
    }
}
