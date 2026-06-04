use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

use crate::{
    core::{DebugToggles, GameSet},
    grounding::GroundedStatus,
    input::PlayerInput,
    player::{DesiredVelocity, MotorForces, MovementMetrics, MovementState, Player},
};

#[derive(Component)]
struct DebugHud;

pub struct DebugUiPlugin;

impl Plugin for DebugUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_systems(Startup, setup_hud)
            .add_systems(Update, update_hud.in_set(GameSet::Ui));
    }
}

fn setup_hud(mut commands: Commands) {
    commands.spawn((
        DebugHud,
        Text::new("PROTOTYPE DEBUG"),
        TextFont {
            font_size: 15.0,
            ..default()
        },
        TextColor(Color::srgb(0.15, 1.0, 0.25)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(14.0),
            top: Val::Px(12.0),
            width: Val::Px(390.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
    ));
}

fn update_hud(
    toggles: Res<DebugToggles>,
    diagnostics: Res<DiagnosticsStore>,
    player_query: Query<
        (
            &MovementState,
            &MovementMetrics,
            &MotorForces,
            &GroundedStatus,
            &DesiredVelocity,
            &PlayerInput,
        ),
        With<Player>,
    >,
    mut hud_query: Query<(&mut Text, &mut Visibility), With<DebugHud>>,
) {
    let Ok((mut text, mut visibility)) = hud_query.single_mut() else {
        return;
    };
    *visibility = if toggles.hud {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    let Ok((state, metrics, motor, grounded, desired, input)) = player_query.single() else {
        return;
    };
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|diagnostic| diagnostic.smoothed())
        .unwrap_or(0.0);
    text.0 = format!(
        "MOVEMENT DEBUG\n  speed {:>5.2} m/s\n  horizontal {:>5.2} m/s\n  velocity [{:>5.2}, {:>5.2}, {:>5.2}]\n  state {:?}\n  grounded {}\n  floor slope {:>5.1} deg\n  air time {:>5.2}s\n  jumps {}\n\nDEBUG VIZ\n  vectors F2: {}\n  physics F3: {}\n  ghost F4: {}\n  desired [{:>5.2}, {:>5.2}, {:>5.2}]\n  contact normal [{:>4.1}, {:>4.1}, {:>4.1}]\n\nPHYSICS\n  spring force {:>6.1}\n  compression {:>5.2}\n  ray distance {:>5.2}\n  friction {:>5.2}\n  fake mass {:>4.1}\n  last impact {:>5.2}\n  FPS {:>5.1}\n\nINPUT\n  axis [{:>4.1}, {:>4.1}]\n  sprint {}\n  G record / H replay",
        metrics.speed,
        metrics.horizontal_speed,
        motor.velocity.x,
        motor.velocity.y,
        motor.velocity.z,
        state.kind,
        grounded.is_grounded,
        grounded.slope_angle,
        metrics.air_time,
        metrics.jump_count,
        toggles.vectors,
        toggles.physics,
        toggles.ghost,
        desired.vector.x,
        desired.vector.y,
        desired.vector.z,
        grounded.ground_normal.x,
        grounded.ground_normal.y,
        grounded.ground_normal.z,
        motor.spring_force.length(),
        motor.spring_compression,
        grounded.distance_to_ground,
        metrics.friction,
        motor.mass,
        metrics.last_impact_speed,
        fps,
        input.move_axis.x,
        input.move_axis.y,
        input.sprint,
    );
}
