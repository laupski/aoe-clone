//! Buildings module - handles building placement, construction, and production

mod components;
mod construction;
mod placement;
mod production;

use bevy::prelude::*;

pub use components::{create_triangle_mesh, Building, BuildingType};
pub use construction::UnderConstruction;
pub use placement::PlacementMode;
pub use production::ProductionQueue;

/// Plugin for building functionality
pub struct BuildingsPlugin;

impl Plugin for BuildingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlacementMode>()
            .add_systems(Startup, components::spawn_starting_buildings)
            .add_systems(
                Update,
                (
                    placement::handle_placement_input,
                    placement::update_placement_ghost,
                    placement::place_building,
                    construction::assign_builders,
                    construction::update_construction,
                    production::setup_production_buildings,
                    production::select_buildings,
                    production::queue_unit_production,
                    production::process_production,
                ),
            );
    }
}
