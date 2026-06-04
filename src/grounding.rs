use bevy::prelude::*;

use crate::{
    arena::{ArenaSurface, ArenaSurfaces},
    config::MovementConfigResource,
    core::GameSet,
    player::{GroundProbe, MotorForces, Player},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SurfaceKind {
    #[default]
    Stable,
    Slippery,
    Steep,
    Bounce,
    NoClimb,
    Boost,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct GroundedStatus {
    pub is_grounded: bool,
    pub ground_normal: Vec3,
    pub distance_to_ground: f32,
    pub slope_angle: f32,
    pub surface_kind: SurfaceKind,
    pub surface_entity: Option<Entity>,
    pub relative_vertical_velocity: f32,
    pub ground_height: f32,
}

impl Default for GroundedStatus {
    fn default() -> Self {
        Self {
            is_grounded: false,
            ground_normal: Vec3::Y,
            distance_to_ground: f32::INFINITY,
            slope_angle: 0.0,
            surface_kind: SurfaceKind::Stable,
            surface_entity: None,
            relative_vertical_velocity: 0.0,
            ground_height: 0.0,
        }
    }
}

pub struct GroundingPlugin;

impl Plugin for GroundingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_grounding.in_set(GameSet::Probe));
    }
}

fn update_grounding(
    movement: Res<MovementConfigResource>,
    surfaces: Option<Res<ArenaSurfaces>>,
    mut query: Query<(&Transform, &GroundProbe, &MotorForces, &mut GroundedStatus), With<Player>>,
) {
    for (transform, probe, motor, mut grounded) in &mut query {
        let feet_y = transform.translation.y - movement.ride_height;
        let hit = surfaces
            .as_ref()
            .and_then(|surfaces| sample_arena_surface(transform.translation, surfaces));

        if let Some(surface) = hit {
            let distance = (feet_y - surface.height).max(0.0);
            grounded.ground_normal = surface.normal;
            grounded.distance_to_ground = distance;
            grounded.slope_angle = surface.normal.angle_between(Vec3::Y).to_degrees();
            grounded.is_grounded = distance <= probe.length
                && motor.velocity.y <= 4.0
                && grounded.slope_angle <= movement.max_slope_angle_deg;
            grounded.surface_kind = surface.kind;
            grounded.surface_entity = surface.entity;
            grounded.relative_vertical_velocity = motor.velocity.dot(surface.normal);
            grounded.ground_height = surface.height;
        } else {
            grounded.is_grounded = false;
            grounded.ground_normal = Vec3::Y;
            grounded.distance_to_ground = f32::INFINITY;
            grounded.slope_angle = 0.0;
            grounded.surface_kind = SurfaceKind::Stable;
            grounded.surface_entity = None;
            grounded.relative_vertical_velocity = motor.velocity.y;
            grounded.ground_height = -1000.0;
        }
    }
}

fn sample_arena_surface(position: Vec3, surfaces: &ArenaSurfaces) -> Option<ArenaSurface> {
    surfaces
        .items
        .iter()
        .filter(|surface| surface.contains_xz(position.x, position.z))
        .max_by(|a, b| {
            a.height_at(position.x, position.z)
                .total_cmp(&b.height_at(position.x, position.z))
        })
        .map(|surface| ArenaSurface {
            height: surface.height_at(position.x, position.z),
            normal: surface.normal,
            kind: surface.kind,
            entity: surface.entity,
            bounds_min: surface.bounds_min,
            bounds_max: surface.bounds_max,
            slope_z: surface.slope_z,
        })
}
