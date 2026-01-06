//! Mouse input handling - cursor position and click detection

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::camera::MainCamera;
use crate::map::TilePos;

/// Resource tracking the cursor position in world coordinates
#[derive(Resource, Default, Debug)]
pub struct CursorWorldPos {
    pub pos: Option<Vec2>,
}

/// Resource tracking which tile the cursor is over
#[derive(Resource, Default, Debug)]
pub struct CursorTilePos {
    pub pos: Option<TilePos>,
}

/// Updates the cursor world position based on screen position and camera
pub fn update_cursor_world_pos(
    mut cursor_world: ResMut<CursorWorldPos>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    camera_query: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
) {
    let Ok(window) = window_query.get_single() else {
        return;
    };
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };

    cursor_world.pos = window.cursor_position().and_then(|cursor_pos| {
        camera
            .viewport_to_world_2d(camera_transform, cursor_pos)
            .ok()
    });
}

/// Updates the cursor tile position based on world position
pub fn update_cursor_tile_pos(
    cursor_world: Res<CursorWorldPos>,
    mut cursor_tile: ResMut<CursorTilePos>,
) {
    cursor_tile.pos = cursor_world.pos.map(TilePos::from_world);
}

/// Debug system - prints tile coordinates when clicking
pub fn debug_click(
    mouse_button: Res<ButtonInput<MouseButton>>,
    cursor_world: Res<CursorWorldPos>,
    cursor_tile: Res<CursorTilePos>,
) {
    if mouse_button.just_pressed(MouseButton::Left) {
        if let (Some(world_pos), Some(tile_pos)) = (cursor_world.pos, cursor_tile.pos) {
            info!(
                "Clicked at world ({:.1}, {:.1}) -> tile ({}, {})",
                world_pos.x, world_pos.y, tile_pos.x, tile_pos.y
            );
        }
    }
}
