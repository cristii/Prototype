mod ai_assist;
mod arena;
mod camera;
mod config;
mod core;
mod debug_draw;
mod effects;
mod grounding;
mod input;
mod player;
mod ui;

use bevy::prelude::*;

use ai_assist::AiAssistPlugin;
use arena::ArenaPlugin;
use camera::GameCameraPlugin;
use config::{ConfigPlugin, validate_headless};
use core::CorePlugin;
use debug_draw::DebugDrawPlugin;
use effects::EffectsPlugin;
use grounding::GroundingPlugin;
use input::PlayerInputPlugin;
use player::PlayerPlugin;
use ui::DebugUiPlugin;

fn main() {
    if !has_display() {
        match validate_headless() {
            Ok(()) => {
                println!("Prototype headless validation passed: bundled config files are valid.");
            }
            Err(err) => {
                eprintln!("Prototype headless validation failed: {err}");
                std::process::exit(1);
            }
        }
        return;
    }

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Prototype".into(),
                resolution: (1280, 720).into(),
                present_mode: bevy::window::PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            ConfigPlugin,
            CorePlugin,
            ArenaPlugin,
            PlayerInputPlugin,
            GroundingPlugin,
            PlayerPlugin,
            GameCameraPlugin,
            EffectsPlugin,
            DebugDrawPlugin,
            DebugUiPlugin,
            AiAssistPlugin,
        ))
        .run();
}

fn has_display() -> bool {
    if cfg!(target_os = "linux") {
        linux_x11_display_usable() || linux_wayland_display_usable()
    } else {
        true
    }
}

#[cfg(target_os = "linux")]
fn linux_x11_display_usable() -> bool {
    use std::os::unix::net::UnixStream;

    let Some(display) = std::env::var_os("DISPLAY") else {
        return false;
    };
    let display = display.to_string_lossy();
    let Some(number) = display
        .trim_start_matches("localhost")
        .trim_start_matches(':')
        .split(['.', ':'])
        .next()
        .and_then(|value| value.parse::<u32>().ok())
    else {
        return false;
    };
    UnixStream::connect(format!("/tmp/.X11-unix/X{number}")).is_ok()
}

#[cfg(not(target_os = "linux"))]
fn linux_x11_display_usable() -> bool {
    true
}

#[cfg(target_os = "linux")]
fn linux_wayland_display_usable() -> bool {
    use std::{os::unix::net::UnixStream, path::PathBuf};

    let Some(display) = std::env::var_os("WAYLAND_DISPLAY") else {
        return false;
    };
    let path = if PathBuf::from(&display).is_absolute() {
        PathBuf::from(display)
    } else {
        let Some(runtime_dir) = std::env::var_os("XDG_RUNTIME_DIR") else {
            return false;
        };
        PathBuf::from(runtime_dir).join(display)
    };
    UnixStream::connect(path).is_ok()
}

#[cfg(not(target_os = "linux"))]
fn linux_wayland_display_usable() -> bool {
    true
}
