//! Units module - handles unit spawning, selection, movement, and combat

pub mod combat;
mod components;
pub mod movement;
mod selection;
mod spawning;

use bevy::prelude::*;

pub use components::{Health, Owner, Selected, Unit, UnitType};
pub use movement::{MovePath, MoveTarget};
pub use spawning::spawn_unit;

/// Plugin for unit functionality
pub struct UnitsPlugin;

impl Plugin for UnitsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawning::spawn_initial_units)
            .add_systems(
                Update,
                (
                    selection::select_units,
                    selection::update_selection_visuals,
                    movement::set_move_target,
                    movement::move_units_along_path,
                    movement::move_units_direct,
                    combat::start_attack,
                    combat::process_attacks,
                    combat::auto_attack,
                ),
            );
    }
}
