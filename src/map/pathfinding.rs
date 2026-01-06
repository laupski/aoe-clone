//! A* pathfinding for unit navigation

use bevy::prelude::*;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use super::coordinates::TilePos;
use super::generation::MAP_SIZE;
use super::tile::TileType;

/// A node in the pathfinding search
#[derive(Clone, Eq, PartialEq)]
struct PathNode {
    pos: TilePos,
    g_cost: i32, // Cost from start
    f_cost: i32, // g_cost + heuristic
}

impl Ord for PathNode {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse ordering for min-heap (lower f_cost = higher priority)
        other.f_cost.cmp(&self.f_cost)
    }
}

impl PartialOrd for PathNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Resource containing the walkability map
#[derive(Resource)]
pub struct WalkabilityMap {
    tiles: Vec<Vec<bool>>,
    pub width: i32,
    pub height: i32,
}

impl WalkabilityMap {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            tiles: vec![vec![true; height as usize]; width as usize],
            width,
            height,
        }
    }

    pub fn set_walkable(&mut self, x: i32, y: i32, walkable: bool) {
        if x >= 0 && x < self.width && y >= 0 && y < self.height {
            self.tiles[x as usize][y as usize] = walkable;
        }
    }

    pub fn is_walkable(&self, x: i32, y: i32) -> bool {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return false;
        }
        self.tiles[x as usize][y as usize]
    }

    /// Find a path from start to goal using A*
    pub fn find_path(&self, start: TilePos, goal: TilePos) -> Option<Vec<TilePos>> {
        // Check if goal is walkable
        if !self.is_walkable(goal.x, goal.y) {
            // Try to find nearest walkable tile to goal
            return self.find_path_to_nearest(start, goal);
        }

        let mut open_set = BinaryHeap::new();
        let mut came_from: HashMap<TilePos, TilePos> = HashMap::new();
        let mut g_scores: HashMap<TilePos, i32> = HashMap::new();

        g_scores.insert(start, 0);
        open_set.push(PathNode {
            pos: start,
            g_cost: 0,
            f_cost: Self::heuristic(start, goal),
        });

        while let Some(current) = open_set.pop() {
            if current.pos == goal {
                // Reconstruct path
                return Some(Self::reconstruct_path(&came_from, current.pos));
            }

            let current_g = *g_scores.get(&current.pos).unwrap_or(&i32::MAX);

            // Check all 8 neighbors
            for (dx, dy) in [
                (-1, -1),
                (0, -1),
                (1, -1),
                (-1, 0),
                (1, 0),
                (-1, 1),
                (0, 1),
                (1, 1),
            ] {
                let neighbor = TilePos::new(current.pos.x + dx, current.pos.y + dy);

                if !self.is_walkable(neighbor.x, neighbor.y) {
                    continue;
                }

                // Diagonal movement costs more
                let move_cost = if dx != 0 && dy != 0 { 14 } else { 10 };
                let tentative_g = current_g + move_cost;

                let neighbor_g = *g_scores.get(&neighbor).unwrap_or(&i32::MAX);
                if tentative_g < neighbor_g {
                    came_from.insert(neighbor, current.pos);
                    g_scores.insert(neighbor, tentative_g);

                    open_set.push(PathNode {
                        pos: neighbor,
                        g_cost: tentative_g,
                        f_cost: tentative_g + Self::heuristic(neighbor, goal),
                    });
                }
            }
        }

        None // No path found
    }

    /// Find path to nearest walkable tile when goal is blocked
    fn find_path_to_nearest(&self, start: TilePos, goal: TilePos) -> Option<Vec<TilePos>> {
        // Find the nearest walkable tile to the goal
        for radius in 1..10 {
            for dx in -radius..=radius {
                for dy in -radius..=radius {
                    let check = TilePos::new(goal.x + dx, goal.y + dy);
                    if self.is_walkable(check.x, check.y) {
                        if let Some(path) = self.find_path(start, check) {
                            return Some(path);
                        }
                    }
                }
            }
        }
        None
    }

    fn heuristic(a: TilePos, b: TilePos) -> i32 {
        // Diagonal distance heuristic
        let dx = (a.x - b.x).abs();
        let dy = (a.y - b.y).abs();
        10 * (dx + dy) + (14 - 2 * 10) * dx.min(dy)
    }

    fn reconstruct_path(
        came_from: &HashMap<TilePos, TilePos>,
        mut current: TilePos,
    ) -> Vec<TilePos> {
        let mut path = vec![current];
        while let Some(&prev) = came_from.get(&current) {
            path.push(prev);
            current = prev;
        }
        path.reverse();
        path
    }
}

/// Builds the walkability map from tiles
pub fn build_walkability_map(mut commands: Commands, tiles_query: Query<(&TilePos, &TileType)>) {
    let mut map = WalkabilityMap::new(MAP_SIZE, MAP_SIZE);

    for (pos, tile_type) in tiles_query.iter() {
        map.set_walkable(pos.x, pos.y, tile_type.is_walkable());
    }

    info!("Built walkability map ({}x{})", MAP_SIZE, MAP_SIZE);
    commands.insert_resource(map);
}
