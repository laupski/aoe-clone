//! Isometric coordinate system utilities

use bevy::prelude::*;

/// Width of a tile in pixels (the horizontal diagonal of the diamond)
pub const TILE_WIDTH: f32 = 64.0;

/// Height of a tile in pixels (the vertical diagonal of the diamond)
pub const TILE_HEIGHT: f32 = 32.0;

/// Component storing the tile position in grid coordinates
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TilePos {
    pub x: i32,
    pub y: i32,
}

impl TilePos {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Convert tile grid position to world (screen) position
    ///
    /// Isometric projection formulas:
    /// - screen_x = (tile_x - tile_y) * tile_width / 2
    /// - screen_y = (tile_x + tile_y) * tile_height / 2
    pub fn to_world(&self) -> Vec2 {
        let screen_x = (self.x - self.y) as f32 * TILE_WIDTH / 2.0;
        let screen_y = (self.x + self.y) as f32 * TILE_HEIGHT / 2.0;
        Vec2::new(screen_x, -screen_y) // Negative Y because screen Y is inverted
    }

    /// Convert world (screen) position to tile grid position
    ///
    /// Inverse isometric projection
    pub fn from_world(world_pos: Vec2) -> Self {
        // Invert the Y back
        let world_y = -world_pos.y;

        // Inverse of the isometric formulas
        let tile_x = (world_pos.x / (TILE_WIDTH / 2.0) + world_y / (TILE_HEIGHT / 2.0)) / 2.0;
        let tile_y = (world_y / (TILE_HEIGHT / 2.0) - world_pos.x / (TILE_WIDTH / 2.0)) / 2.0;

        Self {
            x: tile_x.floor() as i32,
            y: tile_y.floor() as i32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tile_pos_round_trip() {
        let pos = TilePos::new(5, 3);
        let world = pos.to_world();
        let back = TilePos::from_world(world + Vec2::new(1.0, 1.0)); // Offset slightly to land inside tile
        assert_eq!(pos, back);
    }
}
