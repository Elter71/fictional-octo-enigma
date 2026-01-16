# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build and Run Commands

```bash
cargo build              # Build the project
cargo run                # Run the game
cargo build --release    # Build optimized release version
cargo run --release      # Run optimized release version
cargo check              # Quick compilation check without building
cargo clippy             # Run linter
cargo fmt                # Format code
```

## Architecture Overview

This is a 2D platformer game built with Bevy 0.18. The codebase follows Bevy's plugin-based architecture with a clear separation between components, plugins, and resources.

### System Execution Order

Systems run in the `Update` schedule with explicit ordering via `GameSet`:
1. **Input** - Read keyboard input
2. **Physics** - Apply gravity, velocity, collisions, coyote timer
3. **PlayerLogic** - Handle movement and jumping
4. **Camera** - Follow player

### Module Structure

- **components/** - ECS components (`Player`, `Velocity`, `Grounded`, `PlayerInput`, `Collider`, `Platform`)
- **plugins/** - Bevy plugins that register systems:
  - `PlayerPlugin` - Spawns player, handles input/movement/jump
  - `PhysicsPlugin` - Gravity, velocity application, AABB collision detection
  - `CameraPlugin` - 2D camera with lerped player following
  - `LevelPlugin` - Spawns static level geometry
- **resources/** - Global game state:
  - `GameSettings` - Tunable gameplay parameters (speeds, gravity, timers)
  - `GameSet` - System set enum for execution ordering

### Key Gameplay Systems

The physics uses a custom AABB collision system (no external physics crate). Player movement features:
- Coyote time (grace period for jumping after leaving ground)
- Jump buffering (queued jump input)
- Variable jump height (release early for short hops)
- Different gravity multipliers for rising/falling
