//! Map generation - creates the tile map

use bevy::prelude::*;
use bevy::sprite::Sprite;
use rand::Rng;

use super::coordinates::{TilePos, TILE_HEIGHT, TILE_WIDTH};
use super::tile::TileType;

/// Map size in tiles
pub const MAP_SIZE: i32 = 32;

/// Marker component for tile entities
#[derive(Component)]
pub struct Tile;

/// Generates the initial map with random terrain
pub fn generate_map(mut commands: Commands) {
    let mut rng = rand::thread_rng();

    for y in 0..MAP_SIZE {
        for x in 0..MAP_SIZE {
            let tile_pos = TilePos::new(x, y);
            let world_pos = tile_pos.to_world();

            // Generate random tile type with weighted probabilities
            let tile_type = generate_tile_type(&mut rng, x, y);

            // Create the diamond shape vertices for the isometric tile
            // We'll use a simple colored sprite for now
            commands.spawn((
                Tile,
                tile_type,
                tile_pos,
                Sprite {
                    color: tile_type.color(),
                    custom_size: Some(Vec2::new(TILE_WIDTH, TILE_HEIGHT)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y, 0.0),
            ));
        }
    }

    info!(
        "Generated {}x{} map ({} tiles)",
        MAP_SIZE,
        MAP_SIZE,
        MAP_SIZE * MAP_SIZE
    );
}

/// Generate a tile type based on position and randomness
fn generate_tile_type(rng: &mut impl Rng, x: i32, y: i32) -> TileType {
    // Create some water around the edges
    let edge_distance = x.min(y).min(MAP_SIZE - 1 - x).min(MAP_SIZE - 1 - y);
    if edge_distance < 2 {
        return TileType::Water;
    }

    // Add a lake in the middle of the map (around tile 15,15)
    let lake_center_x = 15;
    let lake_center_y = 15;
    let dx = (x - lake_center_x).abs();
    let dy = (y - lake_center_y).abs();
    if dx <= 2 && dy <= 2 && (dx + dy) <= 3 {
        return TileType::Water;
    }

    // Add a river running diagonally
    if (x + y >= 22 && x + y <= 24) && x >= 8 && x <= 20 && y >= 8 && y <= 20 {
        return TileType::Water;
    }

    // Random terrain generation
    let roll: f32 = rng.gen();

    if roll < 0.60 {
        TileType::Grass
    } else if roll < 0.75 {
        TileType::Forest
    } else if roll < 0.85 {
        TileType::Sand
    } else if roll < 0.92 {
        TileType::Stone
    } else {
        TileType::Gold
    }
}
