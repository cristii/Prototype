use bevy::prelude::*;

use crate::player::{LandingQuality, MovementStateKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, SystemSet)]
pub enum GameSet {
    Input,
    Probe,
    Motor,
    Effects,
    Camera,
    Ui,
}

#[derive(Debug, Clone, Copy, Message)]
pub struct LandingEvent {
    pub quality: LandingQuality,
    pub impact_speed: f32,
}

#[derive(Debug, Clone, Copy, Message)]
pub struct MovementTransitionEvent {
    pub from: MovementStateKind,
    pub to: MovementStateKind,
}

#[derive(Resource)]
pub struct SpawnPoint(pub Vec3);

#[derive(Resource, Default)]
pub struct DebugToggles {
    pub hud: bool,
    pub vectors: bool,
    pub physics: bool,
    pub ghost: bool,
}

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0.62, 0.72, 0.82)))
            .insert_resource(AmbientLight {
                color: Color::WHITE,
                brightness: 650.0,
                affects_lightmapped_meshes: true,
            })
            .insert_resource(SpawnPoint(Vec3::new(-7.0, 2.0, -3.0)))
            .insert_resource(DebugToggles {
                hud: true,
                vectors: true,
                physics: true,
                ghost: true,
            })
            .add_message::<LandingEvent>()
            .add_message::<MovementTransitionEvent>()
            .configure_sets(
                Update,
                (
                    GameSet::Input,
                    GameSet::Probe,
                    GameSet::Motor,
                    GameSet::Effects,
                    GameSet::Camera,
                    GameSet::Ui,
                )
                    .chain(),
            )
            .add_systems(Startup, setup_core_lighting)
            .add_systems(Update, observe_transitions);
    }
}

fn setup_core_lighting(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -1.0, -0.7, -0.4)),
    ));
}

fn observe_transitions(mut events: MessageReader<MovementTransitionEvent>) {
    for event in events.read() {
        let _ = (event.from, event.to);
    }
}
