//! UI module - heads-up display and panels

mod hud;

use bevy::prelude::*;

/// Plugin for UI functionality
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, hud::setup_hud).add_systems(
            Update,
            (hud::update_resource_display, hud::update_selection_display),
        );
    }
}
