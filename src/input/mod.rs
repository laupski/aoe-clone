//! Input module - handles mouse and keyboard input

mod mouse;

use bevy::prelude::*;

pub use mouse::{CursorTilePos, CursorWorldPos};

/// Plugin for input handling
pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CursorWorldPos>()
            .init_resource::<CursorTilePos>()
            .add_systems(
                Update,
                (
                    mouse::update_cursor_world_pos,
                    mouse::update_cursor_tile_pos.after(mouse::update_cursor_world_pos),
                    mouse::debug_click,
                ),
            );
    }
}
