# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with this codebase.

## Project Overview

This is a 2D isometric real-time strategy game clone inspired by Age of Empires, built with Rust and Bevy 0.15. It uses placeholder graphics (procedural shapes) and implements core RTS mechanics.

## Build Commands

```bash
# Check for compilation errors
cargo check

# Build the project
cargo build

# Run the game
cargo run

# Run with release optimizations
cargo run --release

# Run tests
cargo test

# Format code
cargo fmt

# Lint code
cargo clippy
```

## Architecture

The project follows Bevy's plugin architecture with an Entity Component System (ECS) pattern:

### Module Structure

- **`src/main.rs`** - Entry point, creates Bevy app
- **`src/lib.rs`** - Registers all game plugins
- **`src/ai/`** - Enemy AI (decision timers, unit training, attack waves)
- **`src/buildings/`** - Building placement, construction progress, unit production
- **`src/camera/`** - Isometric camera pan/zoom
- **`src/core/`** - Game states (Menu/Playing/Paused/Victory/Defeat), age advancement
- **`src/input/`** - Mouse-to-world coordinate conversion
- **`src/map/`** - Tile types, isometric coordinates, A* pathfinding
- **`src/resources/`** - Resource nodes, gathering state machine, player storage
- **`src/ui/`** - HUD display, selection info
- **`src/units/`** - Unit components, spawning, movement, selection, combat

### Key Patterns

1. **Plugins**: Each module exposes a `Plugin` struct registered in `lib.rs`
2. **Components**: Data attached to entities (e.g., `Unit`, `Building`, `Health`, `Owner`)
3. **Resources**: Global state (e.g., `PlayerResources`, `EnemyAI`, `Age`)
4. **Systems**: Functions that process entities each frame, run conditionally based on `GameState`

### Isometric Coordinate System

```rust
// World to screen (in map/coordinates.rs)
screen_x = (tile_x - tile_y) * TILE_WIDTH / 2
screen_y = (tile_x + tile_y) * TILE_HEIGHT / 2

// Screen to world (inverse)
tile_x = (screen_x / (TILE_WIDTH/2) + screen_y / (TILE_HEIGHT/2)) / 2
tile_y = (screen_y / (TILE_HEIGHT/2) - screen_x / (TILE_WIDTH/2)) / 2
```

### State Machine Examples

**Gatherer states** (`resources/gathering.rs`):
- `Idle` → `MovingToResource` → `Harvesting` → `ReturningToDropoff` → `Idle`

**Game states** (`core/states.rs`):
- `Menu` → `Playing` ↔ `Paused`
- `Playing` → `Victory` or `Defeat` → `Menu`

## Common Development Tasks

### Adding a New Unit Type

1. Add variant to `UnitType` enum in `src/units/components.rs`
2. Add color, size, speed methods to `UnitType` impl
3. Add combat stats in `src/units/combat.rs` `get_combat_stats()`
4. Add training time/cost in `src/buildings/production.rs`
5. Add hotkey in `queue_unit_production()` if needed

### Adding a New Building Type

1. Add variant to `BuildingType` enum in `src/buildings/components.rs`
2. Add color, size, cost, build_time, health methods to `BuildingType` impl
3. Add hotkey in `src/buildings/placement.rs` `handle_placement_input()`
4. If it produces units, update `can_train()` in `production.rs`

### Adding a New Resource Type

1. Add variant to `ResourceType` enum in `src/resources/components.rs`
2. Update `PlayerResources` struct in `src/resources/storage.rs`
3. Update gathering logic in `src/resources/gathering.rs`
4. Update UI display in `src/ui/hud.rs`

## Bevy 0.15 Notes

- Uses `Mesh2d` and `MeshMaterial2d` components (not deprecated `MaterialMesh2dBundle`)
- Text uses `Text`, `TextFont`, `TextColor` components
- UI uses `Node` for layout, `BackgroundColor` for styling
- States use `init_state::<T>()`, `in_state()`, `NextState<T>`

## Testing the Game

1. Run `cargo run`
2. Press Enter to start
3. Camera: WASD to pan, scroll to zoom
4. Select units (left-click), move (right-click)
5. Build: select villager, press H/L/M/B/T, click to place
6. Train: select building, press V/E/R/F/G
7. Attack: select military, right-click enemy
8. Win: destroy enemy Town Center (upper-right of map ~tile 25,25)
