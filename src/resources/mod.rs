//! Resources module - handles resource nodes and player resource storage

mod components;
mod gathering;
mod storage;

use bevy::prelude::*;

use crate::map::generate_map;

pub use components::{ResourceNode, ResourceType};
pub use gathering::Gatherer;
pub use storage::PlayerResources;

/// Plugin for resource functionality
pub struct ResourcesPlugin;

impl Plugin for ResourcesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerResources>()
            .add_systems(
                Startup,
                components::spawn_resource_nodes.after(generate_map),
            )
            .add_systems(
                Update,
                (gathering::start_gathering, gathering::update_gatherers),
            );
    }
}
