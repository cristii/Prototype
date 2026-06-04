# Prototype

Prototype is a physics-style 3D movement sandbox built with Rust and Bevy. It is a grey modular movement lab where a green-and-black test character experiments with sprinting, long jumps, slope sliding, wall bounce panels, landing quality, spring grounding, debug vectors, and live movement telemetry.

The controller is intentionally velocity driven. Input expresses desired movement, then ECS systems apply acceleration, damping, spring force, gravity, slope projection, landing response, and wall reflection.

## Controls

- `WASD`: camera-relative movement
- `Shift`: sprint
- `Space`: jump, with coyote time and jump buffering
- `R`: reset to spawn
- `F1`: toggle movement HUD
- `F2`: toggle vector debug draw
- `F3`: toggle physics/debug values in HUD
- `F4`: toggle ghost visibility
- `G`: start/stop ghost recording
- `H`: replay ghost
- `Esc`: quit

## Run

```sh
cargo run
```

On Linux, if neither `DISPLAY` nor `WAYLAND_DISPLAY` is set, the app validates `assets/config/movement.ron` and `assets/config/arena.ron`, prints the result, and exits without opening a window.

## Test

```sh
cargo fmt
cargo test
cargo check
cargo build
```

## Commands Run During Creation

- `rustc --version`
- `cargo --version`
- `cargo fmt`
- `cargo test`
- `cargo check`
- `cargo build`
- `cargo run` if a display is available; otherwise the headless validation path is used

## Project Structure

- `src/core.rs`: shared schedules, debug toggles, spawn point, messages
- `src/config.rs`: RON loading and headless validation
- `src/arena.rs`: modular 1m-grid arena, slope, wall bounce panel, gap, stairs, labels, goal markers
- `src/input.rs`: keyboard input and camera-relative intent
- `src/grounding.rs`: probe-style ground and surface classification
- `src/player.rs`: ECS movement motor and state transitions
- `src/camera.rs`: third-person follow camera with landing bump
- `src/ui.rs`: native Bevy debug HUD
- `src/debug_draw.rs`: velocity, desired direction, contact normal, ground probe, spring, capsule outline
- `src/effects.rs`: dust and squash/lean visual body effects
- `src/ai_assist.rs`: simple ghost record/replay

## Known Limitations

- The first version uses a stable Bevy-only physics-style motor rather than full Rapier rigid-body integration. `bevy_rapier3d` is included as the compatible expansion dependency.
- Arena collision is authored from simple surface bounds and a wall reflection test, not a general mesh collider.
- The player is a capsule-based test dummy instead of an imported humanoid model.
- Text labels use Bevy text primitives and may look plain compared with the reference image.

## Future Work

- Replace authored collision bounds with Rapier colliders and ray casts.
- Add replay racing, route scoring, and clean/heavy/bad landing analytics.
- Add richer humanoid animation while keeping the collider stable.
- Add sound, controller support, and a proper in-game tuning editor for the RON values.
