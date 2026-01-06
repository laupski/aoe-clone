//! Age of Empires Clone
//!
//! A single-player 2D isometric RTS game built with Bevy.

use aoe_clone::GamePlugin;
use bevy::prelude::*;

fn main() {
    App::new()
        // Default Bevy plugins (window, input, rendering, etc.)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Age of Empires Clone".to_string(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        // Our game plugin
        .add_plugins(GamePlugin)
        .run();
}
