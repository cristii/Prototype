use bevy::prelude::*;

use crate::{
    config::MovementConfigResource,
    core::{GameSet, LandingEvent, MovementTransitionEvent, SpawnPoint},
    grounding::{GroundedStatus, SurfaceKind},
    input::PlayerInput,
};

#[derive(Component)]
pub struct Player;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementStateKind {
    Idling,
    Running,
    Sprinting,
    Airborne,
    Sliding,
    WallBounce,
    Landing,
    Ragdolled,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct MovementState {
    pub kind: MovementStateKind,
    pub timer: f32,
}

#[derive(Component, Default, Debug, Clone, Copy)]
pub struct DesiredVelocity {
    pub vector: Vec3,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct MotorForces {
    pub velocity: Vec3,
    pub spring_force: Vec3,
    pub spring_compression: f32,
    pub mass: f32,
}

impl Default for MotorForces {
    fn default() -> Self {
        Self {
            velocity: Vec3::ZERO,
            spring_force: Vec3::ZERO,
            spring_compression: 0.0,
            mass: 1.0,
        }
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct MovementMetrics {
    pub speed: f32,
    pub horizontal_speed: f32,
    pub air_time: f32,
    pub jump_count: u32,
    pub last_impact_speed: f32,
    pub friction: f32,
}

impl Default for MovementMetrics {
    fn default() -> Self {
        Self {
            speed: 0.0,
            horizontal_speed: 0.0,
            air_time: 0.0,
            jump_count: 0,
            last_impact_speed: 0.0,
            friction: 0.0,
        }
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct JumpMemory {
    pub coyote_remaining: f32,
    pub buffer_remaining: f32,
}

impl Default for JumpMemory {
    fn default() -> Self {
        Self {
            coyote_remaining: 0.0,
            buffer_remaining: 0.0,
        }
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct GroundProbe {
    pub length: f32,
}

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SurfaceContact {
    pub normal: Vec3,
    pub kind: SurfaceKind,
    pub entity: Option<Entity>,
}

#[derive(Component)]
pub struct VisualBody;

#[derive(Component, Default)]
pub struct VelocityDebug {
    pub previous_velocity: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandingQuality {
    Clean,
    Heavy,
    Bad,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player).add_systems(
            Update,
            (update_desired_velocity, player_motor)
                .chain()
                .in_set(GameSet::Motor),
        );
    }
}

fn spawn_player(
    mut commands: Commands,
    spawn: Res<SpawnPoint>,
    movement: Res<MovementConfigResource>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let capsule = meshes.add(Capsule3d::new(0.35, 0.85));
    let head = meshes.add(Sphere::new(0.28));
    let torso = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.08, 0.06),
        perceptual_roughness: 0.75,
        ..default()
    });
    let green = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.95, 0.28),
        emissive: Color::srgb(0.0, 0.08, 0.02).into(),
        ..default()
    });

    commands
        .spawn((
            Player,
            MovementState {
                kind: MovementStateKind::Airborne,
                timer: 0.0,
            },
            PlayerInput::default(),
            DesiredVelocity::default(),
            MotorForces::default(),
            MovementMetrics::default(),
            JumpMemory::default(),
            GroundProbe {
                length: movement.ground_probe_length,
            },
            GroundedStatus::default(),
            SurfaceContact::default(),
            VelocityDebug::default(),
            Transform::from_translation(spawn.0),
            Visibility::Inherited,
        ))
        .with_children(|parent| {
            parent.spawn((
                VisualBody,
                Mesh3d(capsule.clone()),
                MeshMaterial3d(torso),
                Transform::from_xyz(0.0, 0.55, 0.0),
                Visibility::Inherited,
            ));
            parent.spawn((
                Mesh3d(head),
                MeshMaterial3d(green),
                Transform::from_xyz(0.0, 1.35, 0.0),
                Visibility::Inherited,
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.9, 0.1, 0.1))),
                MeshMaterial3d(materials.add(Color::srgb(0.08, 0.9, 0.22))),
                Transform::from_xyz(0.0, 0.75, -0.03),
                Visibility::Inherited,
            ));
        });
}

fn update_desired_velocity(
    mut query: Query<(&PlayerInput, &GroundedStatus, &mut DesiredVelocity), With<Player>>,
    movement: Res<MovementConfigResource>,
) {
    for (input, grounded, mut desired) in &mut query {
        let target_speed = if input.sprint {
            movement.sprint_speed
        } else {
            movement.base_speed
        };
        let mut vector = input.world_move_dir * target_speed;
        if grounded.is_grounded {
            let projected = vector - grounded.ground_normal * vector.dot(grounded.ground_normal);
            if projected.length_squared() > 0.0001 {
                vector =
                    projected.normalize() * target_speed * input.world_move_dir.length().min(1.0);
            }
        }
        desired.vector = vector;
    }
}

fn player_motor(
    time: Res<Time>,
    movement: Res<MovementConfigResource>,
    spawn: Res<SpawnPoint>,
    mut landing_events: MessageWriter<LandingEvent>,
    mut transition_events: MessageWriter<MovementTransitionEvent>,
    mut query: Query<
        (
            &mut Transform,
            &PlayerInput,
            &DesiredVelocity,
            &GroundedStatus,
            &mut MotorForces,
            &mut MovementState,
            &mut MovementMetrics,
            &mut JumpMemory,
            &mut SurfaceContact,
            &mut VelocityDebug,
        ),
        With<Player>,
    >,
) {
    let dt = time.delta_secs().min(0.05);
    for (
        mut transform,
        input,
        desired,
        grounded,
        mut motor,
        mut state,
        mut metrics,
        mut jump_memory,
        mut contact,
        mut velocity_debug,
    ) in &mut query
    {
        velocity_debug.previous_velocity = motor.velocity;

        if input.reset {
            transform.translation = spawn.0;
            motor.velocity = Vec3::ZERO;
            state.kind = MovementStateKind::Airborne;
            state.timer = 0.0;
            metrics.air_time = 0.0;
            continue;
        }
        if input.record_pressed && input.replay_pressed {
            state.kind = MovementStateKind::Ragdolled;
            state.timer = 0.35;
        }

        if input.jump_pressed {
            jump_memory.buffer_remaining = movement.jump_buffer_ms as f32 / 1000.0;
        } else {
            jump_memory.buffer_remaining = (jump_memory.buffer_remaining - dt).max(0.0);
        }
        if grounded.is_grounded {
            jump_memory.coyote_remaining = movement.coyote_time_ms as f32 / 1000.0;
            metrics.air_time = 0.0;
        } else {
            jump_memory.coyote_remaining = (jump_memory.coyote_remaining - dt).max(0.0);
            metrics.air_time += dt;
        }

        let was_grounded = state.kind != MovementStateKind::Airborne
            && state.kind != MovementStateKind::WallBounce;
        let previous_kind = state.kind;

        motor.spring_compression = (movement.ride_height - grounded.distance_to_ground).max(0.0);
        let spring_velocity = motor.velocity.dot(grounded.ground_normal);
        motor.spring_force = grounded.ground_normal
            * (movement.spring_stiffness * motor.spring_compression
                - movement.spring_damping * spring_velocity);

        if grounded.is_grounded {
            let spring_acceleration = motor.spring_force / motor.mass;
            motor.velocity += spring_acceleration * dt;
        } else {
            motor.velocity += Vec3::Y * -24.0 * dt;
            motor.velocity.x *= 1.0 / (1.0 + movement.air_drag * dt);
            motor.velocity.z *= 1.0 / (1.0 + movement.air_drag * dt);
        }

        let can_jump = jump_memory.buffer_remaining > 0.0 && jump_memory.coyote_remaining > 0.0;
        if can_jump {
            motor.velocity.y = movement.jump_impulse;
            jump_memory.buffer_remaining = 0.0;
            jump_memory.coyote_remaining = 0.0;
            metrics.jump_count += 1;
            state.kind = MovementStateKind::Airborne;
        }

        let mut steering = desired.vector;
        let horizontal_current = Vec3::new(motor.velocity.x, 0.0, motor.velocity.z);
        let accel = if grounded.is_grounded {
            movement.ground_accel
        } else {
            movement.air_accel
        };

        if grounded.is_grounded && grounded.slope_angle >= movement.slide_slope_angle_deg {
            let downhill = (Vec3::Y - grounded.ground_normal * Vec3::Y.dot(grounded.ground_normal))
                .normalize_or_zero()
                * -1.0;
            motor.velocity += downhill * 15.0 * dt;
            steering *= 0.35;
            state.kind = MovementStateKind::Sliding;
        } else {
            let delta = steering - horizontal_current;
            let max_delta = accel * dt;
            let applied = delta.clamp_length_max(max_delta);
            motor.velocity.x += applied.x;
            motor.velocity.z += applied.z;

            if grounded.is_grounded && steering.length_squared() < 0.01 {
                let friction_drop = movement.ground_friction * dt;
                let slowed = horizontal_current.lerp(Vec3::ZERO, friction_drop.min(1.0));
                motor.velocity.x = slowed.x;
                motor.velocity.z = slowed.z;
            }
        }

        if !grounded.is_grounded
            && grounded.surface_kind == SurfaceKind::Bounce
            && motor.velocity.dot(grounded.ground_normal) < -movement.wall_bounce_min_speed
        {
            motor.velocity =
                motor.velocity.reflect(grounded.ground_normal) * movement.wall_bounce_multiplier;
            state.kind = MovementStateKind::WallBounce;
            state.timer = 0.18;
        }

        transform.translation += motor.velocity * dt;

        if grounded.is_grounded
            && transform.translation.y < grounded.ground_height + movement.ride_height
        {
            transform.translation.y = grounded.ground_height + movement.ride_height;
            if motor.velocity.y < 0.0 {
                let impact = -motor.velocity.y;
                let quality = if impact >= movement.landing_bad_velocity {
                    motor.velocity.x *= 0.45;
                    motor.velocity.z *= 0.45;
                    LandingQuality::Bad
                } else if impact >= movement.landing_heavy_velocity {
                    motor.velocity.x *= 0.72;
                    motor.velocity.z *= 0.72;
                    LandingQuality::Heavy
                } else {
                    LandingQuality::Clean
                };
                if !was_grounded && impact > 1.0 {
                    landing_events.write(LandingEvent {
                        quality,
                        impact_speed: impact,
                    });
                    metrics.last_impact_speed = impact;
                    state.kind = MovementStateKind::Landing;
                    state.timer = match quality {
                        LandingQuality::Clean => 0.05,
                        LandingQuality::Heavy => 0.18,
                        LandingQuality::Bad => 0.34,
                    };
                }
                motor.velocity.y = motor.velocity.y.max(0.0);
            }
        }

        if state.timer > 0.0 {
            state.timer -= dt;
        }
        if state.timer <= 0.0 && state.kind != MovementStateKind::WallBounce {
            state.kind = if !grounded.is_grounded {
                MovementStateKind::Airborne
            } else if grounded.slope_angle >= movement.slide_slope_angle_deg {
                MovementStateKind::Sliding
            } else if desired.vector.length_squared() < 0.01 {
                MovementStateKind::Idling
            } else if input.sprint {
                MovementStateKind::Sprinting
            } else {
                MovementStateKind::Running
            };
        }

        if previous_kind != state.kind {
            transition_events.write(MovementTransitionEvent {
                from: previous_kind,
                to: state.kind,
            });
        }

        if desired.vector.length_squared() > 0.01 {
            let yaw = desired.vector.x.atan2(desired.vector.z);
            transform.rotation = transform
                .rotation
                .slerp(Quat::from_rotation_y(yaw), 12.0 * dt);
        }

        metrics.speed = motor.velocity.length();
        metrics.horizontal_speed = Vec3::new(motor.velocity.x, 0.0, motor.velocity.z).length();
        metrics.friction = if grounded.is_grounded {
            movement.ground_friction
        } else {
            movement.air_drag
        };
        contact.normal = grounded.ground_normal;
        contact.kind = grounded.surface_kind;
        contact.entity = grounded.surface_entity;
    }
}
