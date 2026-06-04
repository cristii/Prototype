use bevy::prelude::*;

use crate::{
    core::{GameSet, LandingEvent},
    player::{MotorForces, Player},
};

#[derive(Component)]
pub struct GameCamera;

#[derive(Component)]
struct CameraRig {
    bump: f32,
}

pub struct GameCameraPlugin;

impl Plugin for GameCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera).add_systems(
            Update,
            (camera_landing_bump, follow_player_camera)
                .chain()
                .in_set(GameSet::Camera),
        );
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        GameCamera,
        CameraRig { bump: 0.0 },
        Transform::from_xyz(-9.0, 6.2, -10.0).looking_at(Vec3::new(0.0, 1.0, 4.0), Vec3::Y),
    ));
}

fn camera_landing_bump(
    mut events: MessageReader<LandingEvent>,
    mut query: Query<&mut CameraRig, With<GameCamera>>,
) {
    let mut bump: f32 = 0.0;
    for event in events.read() {
        bump = bump.max((event.impact_speed / 28.0).min(0.7));
    }
    if bump > 0.0 {
        for mut rig in &mut query {
            rig.bump = rig.bump.max(bump);
        }
    }
}

fn follow_player_camera(
    time: Res<Time>,
    player_query: Query<(&Transform, &MotorForces), (With<Player>, Without<GameCamera>)>,
    mut camera_query: Query<(&mut Transform, &mut CameraRig), With<GameCamera>>,
) {
    let Ok((player_transform, motor)) = player_query.single() else {
        return;
    };
    let Ok((mut camera_transform, mut rig)) = camera_query.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let speed = Vec3::new(motor.velocity.x, 0.0, motor.velocity.z).length();
    let lag = (speed * 0.08).min(1.4);
    let forward = Vec3::new(motor.velocity.x, 0.0, motor.velocity.z).normalize_or_zero();
    let target = player_transform.translation - Vec3::new(0.0, -4.8, 8.2) - forward * lag;
    let bump_offset = Vec3::Y * rig.bump;
    camera_transform.translation = camera_transform
        .translation
        .lerp(target + bump_offset, 1.0 - (-7.5 * dt).exp());
    camera_transform.look_at(player_transform.translation + Vec3::Y * 1.0, Vec3::Y);
    rig.bump = (rig.bump - dt * 2.8).max(0.0);
}
