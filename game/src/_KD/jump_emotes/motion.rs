//! Content.Client/_KD/Animation/KDJumpAnimationSystem.cs, KingdomDream @
//! bb84097c31a1bab3c6d1712fb9aab865ca1e56c4. Синусоидальный скачок спрайта.

use std::f64::consts::PI;

const BEAT: f64 = 0.4;

pub(super) fn height(elapsed: f64, hop: bool) -> Option<f32> {
    let (beats, pixels) = if hop { (3.0, 2.5) } else { (1.0, 4.0) };
    let phase = elapsed / BEAT;
    if !(0.0..beats).contains(&phase) {
        return None;
    }
    Some((pixels * (PI * phase.fract()).sin() / 32.0) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jump_starts_at_rest_and_reaches_four_pixels_once() {
        assert_eq!(height(0.0, false), Some(0.0));
        assert_eq!(height(0.2, false), Some(4.0 / 32.0));
        assert_eq!(height(0.4, false), None);
    }

    #[test]
    fn hop_has_three_smaller_peaks() {
        for t in [0.2, 0.6, 1.0] {
            assert_eq!(height(t, true), Some(2.5 / 32.0));
        }
        for t in [0.4, 0.8] {
            assert_eq!(height(t, true), Some(0.0));
        }
        assert_eq!(height(1.21, true), None);
    }
}
