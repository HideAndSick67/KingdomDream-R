//! Объединение соседних проёмов и выбор точек вдоль полосы по
//! KDZLevelProjectedLightingSystem.cs @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.

use astrocore_light::ProjectedLight;
use astrocore_math::Vec2;

#[derive(Clone, Copy)]
pub(super) struct Candidate {
    pub opening: Vec2,
    pub light: ProjectedLight,
}

pub(super) fn emit(candidates: &[Candidate], result: &mut Vec<ProjectedLight>) {
    let mut seen = vec![false; candidates.len()];
    let mut accepted: Vec<ProjectedLight> = Vec::new();
    for first in 0..candidates.len() {
        if seen[first] {
            continue;
        }
        let mut group = Vec::new();
        let mut stack = vec![first];
        seen[first] = true;
        while let Some(i) = stack.pop() {
            let item = candidates[i];
            group.push(item);
            for (j, candidate) in candidates.iter().enumerate() {
                if !seen[j] && item.opening.distance_squared(candidate.opening) <= 1.5 * 1.5 {
                    seen[j] = true;
                    stack.push(j);
                }
            }
        }
        if let Some((axis, length)) = strip_axis(&group) {
            group.sort_by(|a, b| a.opening.dot(axis).total_cmp(&b.opening.dot(axis)));
            let count = ((length / 1.5).ceil() as usize + 1).clamp(2, group.len().min(8));
            let energy_scale = 1.0 / (count as f32).sqrt();
            for i in 0..count {
                let index = (i * (group.len() - 1) + (count - 1) / 2) / (count - 1);
                let mut light = group[index].light;
                light.energy *= energy_scale;
                accept(&mut accepted, light);
            }
        } else {
            group.sort_by(|a, b| b.light.energy.total_cmp(&a.light.energy));
            for item in group {
                accept(&mut accepted, item.light);
            }
        }
    }
    result.extend(accepted);
}

fn accept(accepted: &mut Vec<ProjectedLight>, light: ProjectedLight) {
    if accepted.iter().all(|other| {
        let distance = (light.radius.min(other.radius) * 0.5).max(0.75);
        light.position.distance_squared(other.position) >= distance * distance
    }) {
        accepted.push(light);
    }
}

fn strip_axis(group: &[Candidate]) -> Option<(Vec2, f32)> {
    if group.len() < 4 {
        return None;
    }
    let center = group.iter().fold(Vec2::ZERO, |sum, item| sum + item.opening) / group.len() as f32;
    let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
    for item in group {
        let p = item.opening - center;
        xx += p.x * p.x;
        xy += p.x * p.y;
        yy += p.y * p.y;
    }
    let angle = 0.5 * (2.0_f32 * xy).atan2(xx - yy);
    let axis = Vec2::new(angle.cos(), angle.sin());
    let across = Vec2::new(-axis.y, axis.x);
    let mut low = Vec2::splat(f32::INFINITY);
    let mut high = Vec2::splat(f32::NEG_INFINITY);
    for item in group {
        let p = item.opening - center;
        let uv = Vec2::new(p.dot(axis), p.dot(across));
        low = low.min(uv);
        high = high.max(uv);
    }
    let extents = high - low;
    (extents.x >= 3.0 && extents.x / extents.y.max(0.001) >= 2.5).then_some((axis, extents.x))
}
