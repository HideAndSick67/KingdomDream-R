//! Content.Shared/_KD/Alchoholmaking/AlchoholRecipePrototype.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Подбор исходного рецепта по точному набору и минимальному объёму чистой воды.

use std::{collections::BTreeMap, time::Duration};
use astrocore_data::from_node;
use astrocore_prototypes::Prototypes;
use serde::Deserialize;
use crate::fixed_point::FixedPoint2;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Source {
    required_ingredients: Vec<String>,
    required_water: f32,
    fermentation_time: String,
    result_reagent: String,
    result_amount: f32,
    immature_reagent: String,
}

#[derive(Debug, Clone)]
pub(super) struct Recipe {
    pub duration: Duration,
    pub result: String,
    pub immature: String,
    pub amount: FixedPoint2,
}

fn seconds(text: &str) -> Option<Duration> {
    let text = text.trim();
    let (n, unit) = if let Some(n) = text.strip_suffix('m') { (n, 60.0) }
        else if let Some(n) = text.strip_suffix('s') { (n, 1.0) }
        else if let Some(n) = text.strip_suffix('h') { (n, 3600.0) }
        else { return None; };
    Duration::try_from_secs_f64(n.trim().parse::<f64>().ok()? * unit).ok()
}

pub(super) fn counts(ingredients: impl IntoIterator<Item = (String, i32)>) -> BTreeMap<String, i32> {
    let mut result = BTreeMap::new();
    for (id, count) in ingredients {
        if count > 0 {
            let total = result.entry(id).or_insert(0i32);
            *total = (*total).saturating_add(count);
        }
    }
    result
}

pub(super) fn choose(prototypes: &Prototypes, ingredients: &BTreeMap<String, i32>,
                     water: FixedPoint2) -> Option<Recipe> {
    let kind = "alchoholRecipe";
    prototypes.ids(kind)
        .filter(|id| !prototypes.is_abstract(kind, id))
        .filter_map(|id| {
            let raw = from_node::<Source>(prototypes.resolved_node(kind, id)?).ok()?;
            if raw.required_ingredients.is_empty() || raw.result_reagent.is_empty()
                || water < FixedPoint2::from_f32(raw.required_water)
                || counts(raw.required_ingredients.into_iter().map(|id| (id, 1))) != *ingredients
            { return None; }
            Some((FixedPoint2::from_f32(raw.required_water), Recipe {
                duration: seconds(&raw.fermentation_time)?, result: raw.result_reagent,
                immature: raw.immature_reagent, amount: FixedPoint2::from_f32(raw.result_amount),
            }))
        })
        // В исходном YAML большие партии идут перед малыми с теми же ингредиентами.
        .max_by_key(|(required_water, _)| *required_water)
        .map(|(_, recipe)| recipe)
}
