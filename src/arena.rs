use bevy::prelude::*;

use crate::{config::ArenaConfigResource, grounding::SurfaceKind};

#[derive(Clone, Copy)]
pub struct ArenaSurface {
    pub height: f32,
    pub normal: Vec3,
    pub kind: SurfaceKind,
    pub entity: Option<Entity>,
    pub bounds_min: Vec2,
    pub bounds_max: Vec2,
    pub slope_z: f32,
}

impl ArenaSurface {
    pub fn contains_xz(&self, x: f32, z: f32) -> bool {
        x >= self.bounds_min.x
            && x <= self.bounds_max.x
            && z >= self.bounds_min.y
            && z <= self.bounds_max.y
    }

    pub fn height_at(&self, _x: f32, z: f32) -> f32 {
        self.height + self.slope_z * (z - self.bounds_min.y)
    }
}

#[derive(Resource, Default)]
pub struct ArenaSurfaces {
    pub items: Vec<ArenaSurface>,
}

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArenaSurfaces>()
            .add_systems(Startup, setup_arena);
    }
}

fn setup_arena(
    mut commands: Commands,
    config: Res<ArenaConfigResource>,
    mut surfaces: ResMut<ArenaSurfaces>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let floor_light = materials.add(Color::srgb(0.42, 0.43, 0.43));
    let floor_dark = materials.add(Color::srgb(0.29, 0.30, 0.31));
    let panel = materials.add(Color::srgb(0.18, 0.2, 0.19));
    let bounce = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.8, 0.2),
        emissive: Color::srgb(0.0, 0.12, 0.02).into(),
        ..default()
    });
    let purple = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.18, 0.95),
        emissive: Color::srgb(0.16, 0.02, 0.4).into(),
        ..default()
    });

    let tile_mesh = meshes.add(Cuboid::new(config.grid_size_m, 0.04, config.grid_size_m));
    let half_width = (config.flat_zone_size * 0.5).round() as i32 + 3;
    let far_z = (14.5 + config.landing_zone_size).round() as i32 + 2;
    for x in -half_width..=half_width {
        for z in -8_i32..=far_z {
            if (10..=14).contains(&z) && x.abs() <= 3 {
                continue;
            }
            let mat = if (x + z) % 2 == 0 {
                floor_light.clone()
            } else {
                floor_dark.clone()
            };
            commands.spawn((
                Mesh3d(tile_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(x as f32, -0.02, z as f32),
                Visibility::Inherited,
            ));
        }
    }

    push_surface(
        &mut surfaces,
        None,
        -(half_width as f32) - 0.5,
        half_width as f32 + 0.5,
        -8.5,
        9.5,
        0.0,
        Vec3::Y,
        SurfaceKind::Stable,
        0.0,
    );
    push_surface(
        &mut surfaces,
        None,
        -(half_width as f32) - 0.5,
        half_width as f32 + 0.5,
        14.5,
        14.5 + config.landing_zone_size,
        0.0,
        Vec3::Y,
        SurfaceKind::Stable,
        0.0,
    );
    push_surface(
        &mut surfaces,
        None,
        -12.0,
        -9.0,
        3.0,
        7.0,
        0.0,
        Vec3::Y,
        SurfaceKind::Slippery,
        0.0,
    );
    push_surface(
        &mut surfaces,
        None,
        -2.0,
        2.0,
        22.5,
        25.5,
        0.0,
        Vec3::Y,
        SurfaceKind::Boost,
        0.0,
    );

    spawn_label(
        &mut commands,
        &asset_server,
        "1M GRID",
        Vec3::new(-8.5, 0.05, -6.0),
        0.7,
    );
    spawn_label(
        &mut commands,
        &asset_server,
        "LONG JUMP GAP",
        Vec3::new(-3.2, 0.1, 11.8),
        0.55,
    );
    spawn_label(
        &mut commands,
        &asset_server,
        "LANDING ZONE",
        Vec3::new(1.0, 0.1, 16.0),
        0.55,
    );

    let slope_angle = config.slope_angle_deg.to_radians();
    let slope_height = slope_angle.tan() * config.slope_length;
    let slope_entity = commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(7.0, 0.18, config.slope_length))),
            MeshMaterial3d(panel.clone()),
            Transform {
                translation: Vec3::new(7.5, slope_height * 0.5, 7.0),
                rotation: Quat::from_rotation_x(-slope_angle),
                ..default()
            },
            Visibility::Inherited,
        ))
        .id();
    let normal = Quat::from_rotation_x(-slope_angle) * Vec3::Y;
    push_surface(
        &mut surfaces,
        Some(slope_entity),
        4.0,
        11.0,
        3.0,
        11.0,
        0.0,
        normal,
        SurfaceKind::Steep,
        slope_angle.tan(),
    );
    spawn_label(
        &mut commands,
        &asset_server,
        "45 deg SLOPE",
        Vec3::new(4.3, 0.4, 6.2),
        0.5,
    );

    let wall_entity = commands
        .spawn((
            Mesh3d(meshes.add(Cuboid::new(8.0, config.wall_bounce_wall_height, 0.35))),
            MeshMaterial3d(bounce.clone()),
            Transform::from_xyz(-7.5, config.wall_bounce_wall_height * 0.5, 18.0),
            Visibility::Inherited,
        ))
        .id();
    push_surface(
        &mut surfaces,
        Some(wall_entity),
        -11.5,
        -3.5,
        17.75,
        18.25,
        0.0,
        -Vec3::Z,
        SurfaceKind::Bounce,
        0.0,
    );
    push_surface(
        &mut surfaces,
        None,
        12.0,
        13.0,
        9.0,
        13.0,
        0.0,
        -Vec3::X,
        SurfaceKind::NoClimb,
        0.0,
    );
    spawn_label(
        &mut commands,
        &asset_server,
        "WALL BOUNCE",
        Vec3::new(-10.5, 2.6, 17.6),
        0.55,
    );

    for i in 0..5 {
        let h = 0.35 + i as f32 * 0.28;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.2, h, 1.0))),
            MeshMaterial3d(panel.clone()),
            Transform::from_xyz(11.0, h * 0.5, 15.0 + i as f32 * 1.25),
            Visibility::Inherited,
        ));
        push_surface(
            &mut surfaces,
            None,
            9.9,
            12.1,
            14.5 + i as f32 * 1.25,
            15.5 + i as f32 * 1.25,
            h,
            Vec3::Y,
            SurfaceKind::Stable,
            0.0,
        );
    }

    for position in [
        Vec3::new(0.0, 0.75, 24.0),
        Vec3::new(7.0, 1.0, 21.0),
        Vec3::new(-8.0, 1.0, 22.0),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cone::new(0.45, 1.2))),
            MeshMaterial3d(purple.clone()),
            Transform::from_translation(position),
            Visibility::Inherited,
        ));
    }

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(26.0, 0.05, 36.0))),
        MeshMaterial3d(materials.add(Color::srgba(0.05, 0.06, 0.055, 0.25))),
        Transform::from_xyz(0.0, -0.08, 9.0),
        Visibility::Inherited,
    ));
}

fn push_surface(
    surfaces: &mut ArenaSurfaces,
    entity: Option<Entity>,
    min_x: f32,
    max_x: f32,
    min_z: f32,
    max_z: f32,
    height: f32,
    normal: Vec3,
    kind: SurfaceKind,
    slope_z: f32,
) {
    surfaces.items.push(ArenaSurface {
        height,
        normal,
        kind,
        entity,
        bounds_min: Vec2::new(min_x, min_z),
        bounds_max: Vec2::new(max_x, max_z),
        slope_z,
    });
}

fn spawn_label(
    commands: &mut Commands,
    asset_server: &AssetServer,
    text: &str,
    position: Vec3,
    size: f32,
) {
    commands.spawn((
        Text2d::new(text),
        TextFont {
            font: asset_server.load("fonts/FiraMono-Medium.ttf"),
            font_size: 34.0 * size,
            ..default()
        },
        TextColor(Color::WHITE),
        Transform {
            translation: position,
            rotation: Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
            ..default()
        },
        Visibility::Inherited,
    ));
}
