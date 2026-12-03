//! Проекция и формула затухания KDZLevelProjectedLightingSystem.cs,
//! KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Как в КД, выход из проёма — точечный свет без маски источника.

use astrocore_light::{PointLight, ProjectedLight, collect_occluders};
use astrocore_map::{ApertureView, MapCoordinates, TransformWorldExt};
use astrocore_math::Vec2;
use bevy_ecs::{entity::Entity, world::World};

use super::clusters::{self, Candidate};

const MAX_SEARCH_RADIUS: f32 = 16.0;
const MAX_OPENINGS: usize = 8;
const MAX_RADIUS: f32 = 12.0;
const MIN_ENERGY: f32 = 0.05;

pub(super) fn collect(
    world: &World,
    map: Entity,
    origin: MapCoordinates,
    source_grid: Option<Entity>,
    light: &PointLight,
    result: &mut Vec<ProjectedLight>,
) {
    let radius = light.radius.min(MAX_SEARCH_RADIUS);
    if !radius.is_finite() || radius <= 0.0 || !origin.position.is_finite() {
        return;
    }
    let half = Vec2::splat(radius);
    let low = (origin.position - half).floor().as_ivec2();
    let high = (origin.position + half).floor().as_ivec2();
    let occlusion = source_grid.and_then(|grid| {
        let pose = world.world_transform(grid)?;
        let z = origin.z.checked_sub(pose.level)?;
        let point = pose.to_local(origin.position);
        let extent = radius.ceil() as i32 + 1;
        let corner = point.floor().as_ivec2();
        let walls = collect_occluders(
            world,
            grid,
            z,
            (corner.x - extent, corner.y - extent),
            (extent * 2 + 1, extent * 2 + 1),
        );
        Some((pose, point, walls))
    });
    for delta in [-1, 1] {
        let Some(target) = origin.z.checked_add(delta) else {
            continue;
        };
        let Some(aperture) = ApertureView::new(world, map, origin.z.max(target)) else {
            continue;
        };
        let mut openings = Vec::new();
        for x in low.x..=high.x {
            for y in low.y..=high.y {
                let point = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let distance = point.distance(origin.position);
                if distance < radius && aperture.contains(world, point) {
                    openings.push((distance, point));
                }
            }
        }
        openings.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        let mut candidates = Vec::new();
        for (distance, point) in openings.into_iter().take(MAX_OPENINGS) {
            if occlusion.as_ref().is_some_and(|(pose, source, walls)| {
                !walls.visible(*source, pose.to_local(point))
            }) {
                continue;
            }
            let relative = distance / radius;
            let energy = light.energy * (1.0 - relative * relative).powi(2)
                / (1.0 + 0.5 + 0.1 * distance);
            if energy < MIN_ENERGY {
                continue;
            }
            let radius = (radius - distance).min(MAX_RADIUS);
            let direction = (point - origin.position).normalize_or_zero();
            candidates.push(Candidate {
                opening: point,
                light: ProjectedLight {
                    z: target,
                    position: point + direction * radius.min(0.5),
                    radius,
                    energy,
                    color: light.color,
                    softness: light.softness,
                },
            });
        }
        clusters::emit(&candidates, result);
    }
}
