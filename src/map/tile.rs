//! Tile types and their properties

use bevy::prelude::*;

/// The different types of tiles on the map
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileType {
    Grass,
    Water,
    Forest,
    Gold,
    Stone,
    Sand,
}

impl TileType {
    /// Get the color for this tile type (placeholder graphics)
    pub fn color(&self) -> Color {
        match self {
            TileType::Grass => Color::srgb(0.3, 0.7, 0.3), // Green
            TileType::Water => Color::srgb(0.2, 0.4, 0.8), // Blue
            TileType::Forest => Color::srgb(0.1, 0.4, 0.1), // Dark green
            TileType::Gold => Color::srgb(0.9, 0.8, 0.2),  // Yellow/gold
            TileType::Stone => Color::srgb(0.5, 0.5, 0.5), // Gray
            TileType::Sand => Color::srgb(0.9, 0.85, 0.6), // Tan
        }
    }

    /// Whether units can walk on this tile
    pub fn is_walkable(&self) -> bool {
        match self {
            TileType::Grass => true,
            TileType::Water => false,
            TileType::Forest => true, // Walkable but slower (future)
            TileType::Gold => true,
            TileType::Stone => true,
            TileType::Sand => true,
        }
    }
}
