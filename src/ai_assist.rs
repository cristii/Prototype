use bevy::prelude::*;

use crate::{
    core::{DebugToggles, GameSet},
    input::PlayerInput,
    player::Player,
};

#[derive(Component, Default)]
pub struct GhostRecorder {
    pub recording: bool,
    pub samples: Vec<GhostSample>,
}

#[derive(Component, Default)]
pub struct GhostReplay {
    pub replaying: bool,
    pub index: usize,
    pub ghost_entity: Option<Entity>,
}

#[derive(Clone, Copy, Default)]
pub struct GhostSample {
    pub translation: Vec3,
    pub rotation: Quat,
}

#[derive(Component)]
struct GhostBody;

pub struct AiAssistPlugin;

impl Plugin for AiAssistPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, attach_ghost_components)
            .add_systems(Update, ghost_record_replay.in_set(GameSet::Effects));
    }
}

fn attach_ghost_components(mut commands: Commands, player: Query<Entity, With<Player>>) {
    let Ok(entity) = player.single() else {
        return;
    };
    commands
        .entity(entity)
        .insert((GhostRecorder::default(), GhostReplay::default()));
}

fn ghost_record_replay(
    mut commands: Commands,
    toggles: Res<DebugToggles>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut player_query: Query<
        (
            &Transform,
            &PlayerInput,
            &mut GhostRecorder,
            &mut GhostReplay,
        ),
        With<Player>,
    >,
    mut ghost_query: Query<&mut Transform, (With<GhostBody>, Without<Player>)>,
) {
    let Ok((transform, input, mut recorder, mut replay)) = player_query.single_mut() else {
        return;
    };
    if input.record_pressed {
        recorder.recording = !recorder.recording;
        if recorder.recording {
            recorder.samples.clear();
        }
    }
    if input.replay_pressed && !recorder.samples.is_empty() {
        replay.replaying = true;
        replay.index = 0;
        if replay.ghost_entity.is_none() {
            let entity = commands
                .spawn((
                    GhostBody,
                    Mesh3d(meshes.add(Capsule3d::new(0.32, 0.8))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgba(0.1, 1.0, 0.35, 0.32),
                        alpha_mode: AlphaMode::Blend,
                        ..default()
                    })),
                    Transform::from_translation(transform.translation),
                    Visibility::Inherited,
                ))
                .id();
            replay.ghost_entity = Some(entity);
        }
    }
    if recorder.recording {
        recorder.samples.push(GhostSample {
            translation: transform.translation,
            rotation: transform.rotation,
        });
        if recorder.samples.len() > 900 {
            recorder.samples.remove(0);
        }
    }
    if replay.replaying && toggles.ghost {
        if let Some(entity) = replay.ghost_entity {
            if let Ok(mut ghost_transform) = ghost_query.get_mut(entity) {
                if let Some(sample) = recorder.samples.get(replay.index).copied() {
                    ghost_transform.translation = sample.translation;
                    ghost_transform.rotation = sample.rotation;
                    replay.index += 1;
                } else {
                    replay.replaying = false;
                    replay.index = 0;
                }
            }
        }
    }
}
