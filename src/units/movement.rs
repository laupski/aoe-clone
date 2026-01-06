//! Unit movement system - move units to target positions with pathfinding

use bevy::prelude::*;

use super::components::{Selected, Unit, UnitType};
use crate::input::CursorWorldPos;
use crate::map::{TilePos, WalkabilityMap};

/// Component indicating a unit has a movement path to follow
#[derive(Component)]
pub struct MovePath {
    pub waypoints: Vec<Vec2>,
    pub current_index: usize,
}

/// Component for simple direct movement (fallback when no pathfinding needed)
#[derive(Component)]
pub struct MoveTarget {
    pub position: Vec2,
}

/// Handles right-click to set movement target for selected units
pub fn set_move_target(
    mut commands: Commands,
    mouse_button: Res<ButtonInput<MouseButton>>,
    cursor_world: Res<CursorWorldPos>,
    walkability_map: Option<Res<WalkabilityMap>>,
    selected_query: Query<(Entity, &Transform), (With<Unit>, With<Selected>)>,
) {
    // Only process right clicks
    if !mouse_button.just_pressed(MouseButton::Right) {
        return;
    }

    let Some(target_pos) = cursor_world.pos else {
        return;
    };

    let goal_tile = TilePos::from_world(target_pos);

    let mut count = 0;
    for (entity, transform) in selected_query.iter() {
        let current_pos = transform.translation.truncate();
        let start_tile = TilePos::from_world(current_pos);

        // Try pathfinding if map is available
        if let Some(ref map) = walkability_map {
            if let Some(path) = map.find_path(start_tile, goal_tile) {
                // Convert tile path to world positions
                let waypoints: Vec<Vec2> = path.iter().map(|t| t.to_world()).collect();

                // Remove any existing movement components
                commands
                    .entity(entity)
                    .remove::<MoveTarget>()
                    .insert(MovePath {
                        waypoints,
                        current_index: 1, // Skip first waypoint (current position)
                    });
                count += 1;
                continue;
            }
        }

        // Fallback to direct movement if pathfinding unavailable or fails
        commands
            .entity(entity)
            .remove::<MovePath>()
            .insert(MoveTarget {
                position: target_pos,
            });
        count += 1;
    }

    if count > 0 {
        info!(
            "Moving {} unit(s) to tile ({}, {})",
            count, goal_tile.x, goal_tile.y
        );
    }
}

/// Moves units along their paths
pub fn move_units_along_path(
    mut commands: Commands,
    time: Res<Time>,
    mut units_query: Query<(Entity, &mut Transform, &UnitType, &mut MovePath), With<Unit>>,
) {
    for (entity, mut transform, unit_type, mut path) in units_query.iter_mut() {
        if path.current_index >= path.waypoints.len() {
            // Path complete
            commands.entity(entity).remove::<MovePath>();
            continue;
        }

        let current_pos = transform.translation.truncate();
        let target_pos = path.waypoints[path.current_index];

        let direction = target_pos - current_pos;
        let distance = direction.length();

        const WAYPOINT_THRESHOLD: f32 = 5.0;
        if distance < WAYPOINT_THRESHOLD {
            // Reached waypoint, move to next
            path.current_index += 1;
            continue;
        }

        let speed = unit_type.speed();
        let move_distance = speed * time.delta_secs();
        let actual_move = direction.normalize() * move_distance.min(distance);

        transform.translation.x += actual_move.x;
        transform.translation.y += actual_move.y;
    }
}

/// Moves units directly to target (fallback movement)
pub fn move_units_direct(
    mut commands: Commands,
    time: Res<Time>,
    mut units_query: Query<(Entity, &mut Transform, &UnitType, &MoveTarget), With<Unit>>,
) {
    for (entity, mut transform, unit_type, move_target) in units_query.iter_mut() {
        let current_pos = transform.translation.truncate();
        let target_pos = move_target.position;

        let direction = target_pos - current_pos;
        let distance = direction.length();

        const ARRIVAL_THRESHOLD: f32 = 2.0;
        if distance < ARRIVAL_THRESHOLD {
            commands.entity(entity).remove::<MoveTarget>();
            continue;
        }

        let speed = unit_type.speed();
        let move_distance = speed * time.delta_secs();
        let actual_move = direction.normalize() * move_distance.min(distance);

        transform.translation.x += actual_move.x;
        transform.translation.y += actual_move.y;
    }
}
