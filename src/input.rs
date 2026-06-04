use bevy::{app::AppExit, prelude::*};

use crate::{camera::GameCamera, core::DebugToggles, core::GameSet, player::Player};

#[derive(Component, Default, Debug, Clone, Copy)]
pub struct PlayerInput {
    pub move_axis: Vec2,
    pub world_move_dir: Vec3,
    pub jump_pressed: bool,
    pub sprint: bool,
    pub reset: bool,
    pub record_pressed: bool,
    pub replay_pressed: bool,
}

pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, gather_player_input.in_set(GameSet::Input));
    }
}

fn gather_player_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
    mut toggles: ResMut<DebugToggles>,
    camera_query: Query<&Transform, (With<GameCamera>, Without<Player>)>,
    mut player_query: Query<&mut PlayerInput, With<Player>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
    if keys.just_pressed(KeyCode::F1) {
        toggles.hud = !toggles.hud;
    }
    if keys.just_pressed(KeyCode::F2) {
        toggles.vectors = !toggles.vectors;
    }
    if keys.just_pressed(KeyCode::F3) {
        toggles.physics = !toggles.physics;
    }
    if keys.just_pressed(KeyCode::F4) {
        toggles.ghost = !toggles.ghost;
    }

    let mut axis = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        axis.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        axis.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        axis.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        axis.x += 1.0;
    }
    axis = axis.clamp_length_max(1.0);

    let yaw_basis = camera_query.iter().next().map(camera_yaw_basis);
    let world_move_dir = if let Some((forward, right)) = yaw_basis {
        (forward * axis.y + right * axis.x).normalize_or_zero()
    } else {
        Vec3::new(axis.x, 0.0, axis.y).normalize_or_zero()
    };

    for mut input in &mut player_query {
        input.move_axis = axis;
        input.world_move_dir = world_move_dir;
        input.jump_pressed = keys.just_pressed(KeyCode::Space);
        input.sprint = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        input.reset = keys.just_pressed(KeyCode::KeyR);
        input.record_pressed = keys.just_pressed(KeyCode::KeyG);
        input.replay_pressed = keys.just_pressed(KeyCode::KeyH);
    }
}

fn camera_yaw_basis(transform: &Transform) -> (Vec3, Vec3) {
    let forward = transform.forward();
    let flat_forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let flat_forward = if flat_forward.length_squared() > 0.0 {
        flat_forward
    } else {
        Vec3::Z
    };
    let right = Vec3::new(flat_forward.z, 0.0, -flat_forward.x);
    (flat_forward, right)
}
