//! Resource node components and spawning

use bevy::prelude::*;

use crate::map::{TilePos, TileType, TILE_HEIGHT, TILE_WIDTH};

/// The type of resource
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceType {
    Food, // From berry bushes, farms, hunting
    Wood, // From trees/forests
    Gold, // From gold mines
}

impl ResourceType {
    /// Color for this resource type
    pub fn color(&self) -> Color {
        match self {
            ResourceType::Food => Color::srgb(1.0, 0.2, 0.4), // Bright pink/red (berries)
            ResourceType::Wood => Color::srgb(0.8, 0.5, 0.2), // Bright orange-brown
            ResourceType::Gold => Color::srgb(1.0, 0.9, 0.0), // Bright gold
        }
    }
}

/// A resource node that can be harvested
#[derive(Component)]
pub struct ResourceNode {
    pub resource_type: ResourceType,
    pub amount: f32,
    pub max_amount: f32,
}

impl ResourceNode {
    pub fn new(resource_type: ResourceType, amount: f32) -> Self {
        Self {
            resource_type,
            amount,
            max_amount: amount,
        }
    }

    /// Returns true if this node is depleted
    pub fn is_depleted(&self) -> bool {
        self.amount <= 0.0
    }

    /// Harvest some resources, returns amount actually harvested
    pub fn harvest(&mut self, amount: f32) -> f32 {
        let harvested = amount.min(self.amount);
        self.amount -= harvested;
        harvested
    }
}

/// Marker for resource node entities
#[derive(Component)]
pub(crate) struct ResourceNodeMarker;

/// Spawn resource nodes on appropriate tiles
pub fn spawn_resource_nodes(mut commands: Commands, tiles_query: Query<(&TilePos, &TileType)>) {
    let mut food_count = 0;
    let mut wood_count = 0;
    let mut gold_count = 0;

    for (tile_pos, tile_type) in tiles_query.iter() {
        let (resource_type, amount) = match tile_type {
            TileType::Forest => (ResourceType::Wood, 200.0),
            TileType::Gold => (ResourceType::Gold, 400.0),
            _ => continue,
        };

        let world_pos = tile_pos.to_world();

        // Spawn a visual indicator for the resource
        commands.spawn((
            ResourceNodeMarker,
            ResourceNode::new(resource_type, amount),
            *tile_pos,
            Sprite {
                color: resource_type.color(),
                custom_size: Some(Vec2::new(TILE_WIDTH * 0.5, TILE_HEIGHT * 1.0)),
                ..default()
            },
            Transform::from_xyz(world_pos.x, world_pos.y, 5.0), // Above tiles, below units
        ));

        match resource_type {
            ResourceType::Food => food_count += 1,
            ResourceType::Wood => wood_count += 1,
            ResourceType::Gold => gold_count += 1,
        }
    }

    // Spawn some berry bushes (food) manually near starting area
    let berry_positions = [TilePos::new(8, 8), TilePos::new(8, 9), TilePos::new(9, 8)];

    for tile_pos in berry_positions {
        let world_pos = tile_pos.to_world();
        commands.spawn((
            ResourceNodeMarker,
            ResourceNode::new(ResourceType::Food, 150.0),
            tile_pos,
            Sprite {
                color: ResourceType::Food.color(),
                custom_size: Some(Vec2::new(TILE_WIDTH * 0.5, TILE_HEIGHT * 1.0)),
                ..default()
            },
            Transform::from_xyz(world_pos.x, world_pos.y, 5.0),
        ));
        food_count += 1;
    }

    info!(
        "Spawned resource nodes: {} food, {} wood, {} gold",
        food_count, wood_count, gold_count
    );
}
