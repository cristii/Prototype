use bevy::prelude::*;

use crate::{
    config::MovementConfigResource,
    core::{GameSet, LandingEvent},
    player::{MotorForces, MovementState, MovementStateKind, Player, VisualBody},
};

#[derive(Component)]
struct Dust {
    timer: f32,
    lifetime: f32,
    velocity: Vec3,
}

pub struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                spawn_landing_dust,
                sliding_dust,
                update_dust,
                animate_visual_body,
            )
                .chain()
                .in_set(GameSet::Effects),
        );
    }
}

fn spawn_landing_dust(
    mut commands: Commands,
    mut events: MessageReader<LandingEvent>,
    players: Query<&Transform, With<Player>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(player_transform) = players.single() else {
        return;
    };
    for event in events.read() {
        let count = match event.quality {
            crate::player::LandingQuality::Clean => 4,
            crate::player::LandingQuality::Heavy => 10,
            crate::player::LandingQuality::Bad => 16,
        };
        let mat = materials.add(Color::srgba(0.72, 0.72, 0.68, 0.55));
        for i in 0..count {
            let angle = i as f32 / count as f32 * std::f32::consts::TAU;
            let dir = Vec3::new(angle.cos(), 0.15, angle.sin());
            commands.spawn((
                Dust {
                    timer: 0.0,
                    lifetime: 0.42,
                    velocity: dir * (1.4 + event.impact_speed * 0.05),
                },
                Mesh3d(meshes.add(Sphere::new(0.08))),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(player_transform.translation - Vec3::Y * 0.75),
                Visibility::Inherited,
            ));
        }
    }
}

fn sliding_dust(
    mut commands: Commands,
    time: Res<Time>,
    players: Query<(&Transform, &MovementState), With<Player>>,
    mut accumulator: Local<f32>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    *accumulator += time.delta_secs();
    let Ok((transform, state)) = players.single() else {
        return;
    };
    if state.kind == MovementStateKind::Sliding && *accumulator > 0.055 {
        *accumulator = 0.0;
        commands.spawn((
            Dust {
                timer: 0.0,
                lifetime: 0.28,
                velocity: Vec3::new(0.0, 0.4, 0.0),
            },
            Mesh3d(meshes.add(Sphere::new(0.055))),
            MeshMaterial3d(materials.add(Color::srgba(0.8, 0.8, 0.72, 0.42))),
            Transform::from_translation(transform.translation - Vec3::Y * 0.75),
            Visibility::Inherited,
        ));
    }
}

fn update_dust(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut Dust, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut dust, mut transform) in &mut query {
        dust.timer += dt;
        transform.translation += dust.velocity * dt;
        transform.scale = Vec3::splat(1.0 + dust.timer * 3.0);
        if dust.timer >= dust.lifetime {
            commands.entity(entity).despawn();
        }
    }
}

fn animate_visual_body(
    time: Res<Time>,
    config: Res<MovementConfigResource>,
    players: Query<(&MotorForces, &MovementState), With<Player>>,
    mut visuals: Query<&mut Transform, (With<VisualBody>, Without<Player>)>,
) {
    let Ok((motor, state)) = players.single() else {
        return;
    };
    let dt = time.delta_secs();
    for mut transform in &mut visuals {
        let speed = Vec3::new(motor.velocity.x, 0.0, motor.velocity.z).length();
        let lean_axis = Vec3::Y
            .cross(Vec3::new(motor.velocity.x, 0.0, motor.velocity.z))
            .normalize_or_zero();
        let lean =
            Quat::from_axis_angle(lean_axis, (speed * config.lean_strength * 0.08).min(0.35));
        let target_scale = match state.kind {
            MovementStateKind::Landing => Vec3::new(1.12, config.squash_land_scale, 1.12),
            MovementStateKind::Airborne => Vec3::new(0.92, config.squash_jump_scale, 0.92),
            _ => Vec3::ONE,
        };
        transform.scale = transform
            .scale
            .lerp(target_scale, (dt / config.squash_recover_seconds).min(1.0));
        transform.rotation = transform.rotation.slerp(lean, 1.0 - (-12.0 * dt).exp());
    }
}
