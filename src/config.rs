use bevy::prelude::*;
use serde::Deserialize;
use std::{fs, path::Path};

pub const MOVEMENT_CONFIG_PATH: &str = "assets/config/movement.ron";
pub const ARENA_CONFIG_PATH: &str = "assets/config/arena.ron";

#[derive(Clone, Debug, Deserialize, Resource)]
pub struct MovementConfigResource {
    pub base_speed: f32,
    pub sprint_speed: f32,
    pub ground_accel: f32,
    pub air_accel: f32,
    pub ground_friction: f32,
    pub air_drag: f32,
    pub jump_impulse: f32,
    pub wall_bounce_multiplier: f32,
    pub wall_bounce_min_speed: f32,
    pub max_slope_angle_deg: f32,
    pub slide_slope_angle_deg: f32,
    pub ride_height: f32,
    pub spring_stiffness: f32,
    pub spring_damping: f32,
    pub ground_probe_length: f32,
    pub coyote_time_ms: u64,
    pub jump_buffer_ms: u64,
    pub landing_heavy_velocity: f32,
    pub landing_bad_velocity: f32,
    pub lean_strength: f32,
    pub squash_jump_scale: f32,
    pub squash_land_scale: f32,
    pub squash_recover_seconds: f32,
}

#[derive(Clone, Debug, Deserialize, Resource)]
pub struct ArenaConfigResource {
    pub grid_size_m: f32,
    pub flat_zone_size: f32,
    pub long_jump_gap: f32,
    pub wall_bounce_wall_height: f32,
    pub slope_angle_deg: f32,
    pub slope_length: f32,
    pub landing_zone_size: f32,
}

pub struct ConfigPlugin;

impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut App) {
        let (movement, arena) = load_configs().expect("failed to load bundled RON config files");
        app.insert_resource(movement).insert_resource(arena);
    }
}

pub fn load_configs() -> Result<(MovementConfigResource, ArenaConfigResource), String> {
    Ok((
        load_ron(MOVEMENT_CONFIG_PATH)?,
        load_ron(ARENA_CONFIG_PATH)?,
    ))
}

fn load_ron<T: for<'de> Deserialize<'de>>(path: impl AsRef<Path>) -> Result<T, String> {
    let path = path.as_ref();
    let text = fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))?;
    ron::from_str(&text).map_err(|err| format!("{}: {err}", path.display()))
}

pub fn validate_headless() -> Result<(), String> {
    let (movement, arena) = load_configs()?;
    if movement.base_speed <= 0.0 || movement.sprint_speed <= movement.base_speed {
        return Err("movement speeds must be positive and sprint must exceed base".into());
    }
    if arena.grid_size_m <= 0.0 || arena.long_jump_gap <= 0.0 {
        return Err("arena grid and gap sizes must be positive".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bundled_configs() {
        let (movement, arena) = load_configs().expect("bundled config files should parse");
        assert!(movement.jump_impulse > 0.0);
        assert!((arena.slope_angle_deg - 45.0).abs() < f32::EPSILON);
    }
}
