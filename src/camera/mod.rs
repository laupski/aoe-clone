//! Camera module - handles the isometric camera with pan and zoom

mod systems;

use bevy::prelude::*;

pub use systems::MainCamera;

/// Plugin for camera functionality
pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, systems::spawn_camera)
            .add_systems(Update, (systems::camera_pan, systems::camera_zoom));
    }
}
