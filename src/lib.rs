//! Age of Empires Clone - Main Library
//!
//! This module contains all game systems organized as Bevy plugins.

pub mod ai;
pub mod buildings;
pub mod camera;
pub mod core;
pub mod input;
pub mod map;
pub mod resources;
pub mod ui;
pub mod units;

use bevy::prelude::*;

/// Main game plugin that registers all sub-plugins
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            core::CorePlugin,
            camera::CameraPlugin,
            map::MapPlugin,
            input::InputPlugin,
            units::UnitsPlugin,
            resources::ResourcesPlugin,
            buildings::BuildingsPlugin,
            ui::UiPlugin,
            ai::AIPlugin,
        ));

        info!("Game initialized!");
    }
}
