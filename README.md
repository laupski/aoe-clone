# Age of Empires Clone

A simplified 2D isometric real-time strategy game inspired by Age of Empires, built with Rust and the Bevy game engine.

## Features

- Isometric 2D tile-based map with procedural generation
- Resource gathering (Food, Wood, Gold)
- Building construction system
- Unit production and management
- A* pathfinding for unit movement
- Combat system with attack ranges and auto-attack
- Age advancement (Stone Age → Bronze Age)
- Enemy AI opponent
- Victory/Defeat conditions

## Requirements

- Rust 1.70+ (stable)
- Cargo

## Building and Running

```bash
# Clone the repository
git clone <repository-url>
cd aoe-clone

# Run the game
cargo run --release

# Or run in debug mode (slower but faster compilation)
cargo run
```

## Controls

| Key | Action |
|-----|--------|
| WASD | Pan camera |
| Scroll Wheel | Zoom in/out |
| Left Click | Select units/buildings |
| Shift + Left Click | Add to selection |
| Right Click | Move selected units / Attack enemy |
| ESC | Pause game |
| Enter | Start game / Resume |

### Building Hotkeys

| Key | Building |
|-----|----------|
| H | House (30 Wood) |
| L | Lumber Camp (100 Wood) |
| M | Mining Camp (100 Wood) |
| B | Barracks (150 Wood) |
| T | Tower (100 Wood, 50 Gold) |

### Unit Production Hotkeys

Select a building first, then press:

| Key | Unit | Building |
|-----|------|----------|
| V | Villager (50 Food) | Town Center |
| E | Spearman (50 Food, 25 Gold) | Barracks |
| R | Archer (40 Food, 40 Gold) | Barracks |
| F | Scout (80 Food) | Barracks |
| G | Heavy Infantry (60 Food, 40 Gold) | Barracks |

### Age Advancement

| Key | Action |
|-----|--------|
| U | Advance Age (500 Food, 500 Gold) - requires Town Center selected |

## How to Play

1. **Start the game** - Press Enter at the main menu
2. **Gather resources** - Right-click villagers on resource nodes (green=food, brown=wood, yellow=gold)
3. **Build structures** - Select a villager and press building hotkeys, then click to place
4. **Train units** - Select a building and use production hotkeys
5. **Attack the enemy** - Select military units and right-click on enemy units/buildings
6. **Win the game** - Destroy the enemy Town Center (located in the upper-right area of the map)

## Project Structure

```
aoe-clone/
├── Cargo.toml
├── src/
│   ├── main.rs           # Entry point
│   ├── lib.rs            # Plugin registration
│   ├── ai/               # Enemy AI system
│   ├── buildings/        # Building placement, construction, production
│   ├── camera/           # Isometric camera controls
│   ├── core/             # Game states, age advancement
│   ├── input/            # Mouse input handling
│   ├── map/              # Tile map, coordinates, pathfinding
│   ├── resources/        # Resource nodes and gathering
│   ├── ui/               # HUD and panels
│   └── units/            # Unit spawning, movement, combat
└── assets/               # (placeholder - using procedural graphics)
```

## Technical Details

- **Engine**: Bevy 0.15
- **Graphics**: Procedural shapes (circles for units, triangles for buildings, diamonds for tiles)
- **Architecture**: Entity Component System (ECS)
- **Pathfinding**: A* algorithm with tile-based walkability

## Game Elements

### Resources
- **Food** - Gathered from berry bushes, used for units
- **Wood** - Gathered from trees, used for buildings
- **Gold** - Gathered from gold mines, used for military units and age advancement

### Ages
- **Stone Age** - Starting age with basic units and buildings
- **Bronze Age** - Unlocks advanced units (Archer, Heavy Infantry)

### Units
- **Villager** - Gathers resources, constructs buildings
- **Spearman** - Basic melee infantry
- **Archer** - Ranged unit (Bronze Age)
- **Scout** - Fast reconnaissance unit
- **Heavy Infantry** - Strong melee unit (Bronze Age)

### Buildings
- **Town Center** - Main building, trains villagers, resource drop-off
- **House** - Increases population cap
- **Lumber Camp** - Wood drop-off point
- **Mining Camp** - Gold drop-off point
- **Barracks** - Trains military units
- **Tower** - Defensive structure

## License

MIT License
