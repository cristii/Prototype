use bevy::prelude::*;

use crate::{
    core::{DebugToggles, GameSet},
    grounding::GroundedStatus,
    player::{DesiredVelocity, MotorForces, Player},
};

pub struct DebugDrawPlugin;

impl Plugin for DebugDrawPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_debug_vectors.in_set(GameSet::Ui));
    }
}

fn draw_debug_vectors(
    toggles: Res<DebugToggles>,
    mut gizmos: Gizmos,
    query: Query<(&Transform, &MotorForces, &DesiredVelocity, &GroundedStatus), With<Player>>,
) {
    if !toggles.vectors {
        return;
    }
    for (transform, motor, desired, grounded) in &query {
        let origin = transform.translation + Vec3::Y * 1.1;
        draw_arrow(
            &mut gizmos,
            origin,
            motor.velocity * 0.25,
            Color::srgb(0.1, 0.45, 1.0),
        );
        draw_arrow(
            &mut gizmos,
            origin + Vec3::Y * 0.18,
            desired.vector * 0.22,
            Color::srgb(0.0, 1.0, 0.18),
        );
        draw_arrow(
            &mut gizmos,
            transform.translation,
            grounded.ground_normal * 1.4,
            Color::srgb(1.0, 0.1, 0.08),
        );
        gizmos.line(
            transform.translation,
            transform.translation - Vec3::Y * grounded.distance_to_ground.min(2.0),
            Color::srgb(1.0, 0.85, 0.1),
        );
        let spring_start = transform.translation + Vec3::new(-0.35, 0.0, 0.0);
        for i in 0..8 {
            let a = spring_start - Vec3::Y * (i as f32 * 0.09)
                + Vec3::X * if i % 2 == 0 { -0.08 } else { 0.08 };
            let b = spring_start - Vec3::Y * ((i + 1) as f32 * 0.09)
                + Vec3::X * if i % 2 == 0 { 0.08 } else { -0.08 };
            gizmos.line(a, b, Color::srgb(1.0, 0.92, 0.05));
        }
        gizmos.circle(
            Isometry3d::new(
                transform.translation + Vec3::Y * 0.9,
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            ),
            0.42,
            Color::WHITE,
        );
    }
}

fn draw_arrow(gizmos: &mut Gizmos, origin: Vec3, vector: Vec3, color: Color) {
    if vector.length_squared() < 0.001 {
        return;
    }
    let end = origin + vector;
    gizmos.line(origin, end, color);
    let dir = vector.normalize();
    let side = dir.cross(Vec3::Y).normalize_or_zero();
    gizmos.line(end, end - dir * 0.28 + side * 0.16, color);
    gizmos.line(end, end - dir * 0.28 - side * 0.16, color);
}
