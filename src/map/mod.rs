//! Map module - handles the isometric tile map

mod coordinates;
mod generation;
mod pathfinding;
mod tile;

use bevy::prelude::*;

pub use coordinates::{TilePos, TILE_HEIGHT, TILE_WIDTH};
pub use generation::{generate_map, MAP_SIZE};
pub use pathfinding::WalkabilityMap;
pub use tile::TileType;

/// Plugin for map functionality
pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (
                generation::generate_map,
                pathfinding::build_walkability_map.after(generation::generate_map),
            ),
        );
    }
}
