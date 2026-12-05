//! GetValidParts, PartHitChance, PartGrazeChance и GrazeParts в закреплённом оригинале КД.

use super::BodyZone::{self, *};

pub(super) const RANDOM_PARTS: [BodyZone; 10] = [
    Head, Torso, LeftArm, LeftHand, LeftLeg, LeftFoot, RightArm, RightHand, RightLeg, RightFoot,
];

pub(super) fn hit_chance(part: BodyZone) -> f32 {
    match part {
        Torso => 1.0, Groin => 0.8,
        Head | LeftArm | RightArm => 0.5,
        Neck | LeftLeg | RightLeg => 0.3,
        LeftHand | RightHand | LeftFoot | RightFoot => 0.05,
    }
}

pub(super) fn graze_chance(part: BodyZone) -> f32 {
    match part {
        Torso => 0.40,
        Head | Groin | LeftArm | RightArm => 0.32,
        Neck | LeftLeg | RightLeg => 0.30,
        LeftHand | RightHand => 0.28,
        LeftFoot | RightFoot => 0.26,
    }
}

pub(super) fn graze_parts(part: BodyZone) -> &'static [BodyZone] {
    match part {
        Neck => &[Head, Torso],
        LeftHand => &[LeftArm, Torso], RightHand => &[RightArm, Torso],
        LeftFoot => &[LeftLeg, Torso], RightFoot => &[RightLeg, Torso],
        _ => &[Torso],
    }
}
