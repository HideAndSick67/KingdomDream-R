//! Curves/*.cs и NPCUtilitySystem.GetScore: булевы кривые и степенная функция из YAML.

use astrocore_data::DataNode;
use astrocore_prototypes::Prototypes;

use crate::entity_effects::{number, tag, text};

pub(super) enum Curve {
    Bool,
    InverseBool,
    Quadratic { slope: f32, exponent: f32, x: f32, y: f32 },
}

impl Curve {
    pub(super) fn read(node: &DataNode, prototypes: &Prototypes, remaining: usize) -> Option<Self> {
        match tag(node) {
            "BoolCurve" => Some(Self::Bool),
            "InverseBoolCurve" => Some(Self::InverseBool),
            "QuadraticCurve" => Some(Self::Quadratic {
                slope: number(node, "slope").unwrap_or(1.0),
                exponent: number(node, "exponent").unwrap_or(1.0),
                x: number(node, "xOffset").unwrap_or(0.0),
                y: number(node, "yOffset").unwrap_or(0.0),
            }),
            "PresetCurve" if remaining > 0 => {
                let id = text(node, "preset")?;
                let preset = prototypes.resolved_node("utilityCurvePreset", &id)?;
                Self::read(preset.get("curve")?, prototypes, remaining - 1)
            }
            _ => None,
        }
    }

    pub(super) fn eval(&self, input: f32) -> f32 {
        match *self {
            Self::Bool => if input > 0.0 { 1.0 } else { 0.0 },
            Self::InverseBool => if input == 0.0 { 1.0 } else { 0.0 },
            Self::Quadratic { slope, exponent, x, y } => {
                let score = slope * (input - x).powf(exponent) + y;
                if score.is_nan() { 0.0 } else { score.clamp(0.0, 1.0) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_distance_preset_is_linear_and_clamped() {
        let distance = Curve::Quadratic { slope: -1.0, exponent: 1.0, x: 0.0, y: 1.0 };
        assert_eq!(distance.eval(0.0), 1.0);
        assert_eq!(distance.eval(0.75), 0.25);
        assert_eq!(distance.eval(1.25), 0.0);
    }
}
