//! Villager gathering system - harvest resources and return them

use bevy::prelude::*;

use crate::input::CursorWorldPos;
use crate::map::{TilePos, WalkabilityMap};
use crate::units::{MovePath, Selected, Unit, UnitType};

use super::components::{ResourceNode, ResourceNodeMarker, ResourceType};
use super::storage::PlayerResources;

/// Component for a unit that is gathering resources
#[derive(Component)]
pub struct Gatherer {
    pub state: GatherState,
    pub resource_type: Option<ResourceType>,
    pub carrying: f32,
    pub max_carry: f32,
    pub gather_rate: f32,
    pub target_resource: Option<Entity>,
    pub drop_off_pos: Option<Vec2>,
}

impl Default for Gatherer {
    fn default() -> Self {
        Self {
            state: GatherState::Idle,
            resource_type: None,
            carrying: 0.0,
            max_carry: 10.0,
            gather_rate: 5.0, // Resources per second
            target_resource: None,
            drop_off_pos: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GatherState {
    Idle,
    MovingToResource,
    Harvesting,
    ReturningToDropOff,
}

/// Handles right-click on resource nodes to start gathering
pub fn start_gathering(
    mut commands: Commands,
    mouse_button: Res<ButtonInput<MouseButton>>,
    cursor_world: Res<CursorWorldPos>,
    walkability_map: Option<Res<WalkabilityMap>>,
    selected_villagers: Query<(Entity, &Transform, &UnitType), (With<Unit>, With<Selected>)>,
    resource_nodes: Query<(Entity, &Transform, &ResourceNode), With<ResourceNodeMarker>>,
) {
    if !mouse_button.just_pressed(MouseButton::Right) {
        return;
    }

    let Some(click_pos) = cursor_world.pos else {
        return;
    };

    // Check if we clicked on a resource node
    let mut clicked_resource: Option<(Entity, Vec2, ResourceType)> = None;

    for (entity, transform, resource_node) in resource_nodes.iter() {
        let node_pos = transform.translation.truncate();
        let distance = click_pos.distance(node_pos);

        if distance < 20.0 {
            clicked_resource = Some((entity, node_pos, resource_node.resource_type));
            break;
        }
    }

    let Some((resource_entity, resource_pos, resource_type)) = clicked_resource else {
        return;
    };

    // Find drop-off point (for now, use a fixed position near start)
    // In future, this would be the Town Center or appropriate camp
    let drop_off_pos = TilePos::new(10, 10).to_world();

    // Send villagers to gather
    for (entity, transform, unit_type) in selected_villagers.iter() {
        if *unit_type != UnitType::Villager {
            continue;
        }

        let current_pos = transform.translation.truncate();
        let start_tile = TilePos::from_world(current_pos);
        let target_tile = TilePos::from_world(resource_pos);

        // Create path to resource
        if let Some(ref map) = walkability_map {
            if let Some(path) = map.find_path(start_tile, target_tile) {
                let waypoints: Vec<Vec2> = path.iter().map(|t| t.to_world()).collect();

                commands
                    .entity(entity)
                    .insert(MovePath {
                        waypoints,
                        current_index: 1,
                    })
                    .insert(Gatherer {
                        state: GatherState::MovingToResource,
                        resource_type: Some(resource_type),
                        target_resource: Some(resource_entity),
                        drop_off_pos: Some(drop_off_pos),
                        ..default()
                    });
            }
        }
    }

    info!("Villagers sent to gather {:?}", resource_type);
}

/// Update gatherer state machine
pub fn update_gatherers(
    mut commands: Commands,
    time: Res<Time>,
    mut player_resources: ResMut<PlayerResources>,
    walkability_map: Option<Res<WalkabilityMap>>,
    mut gatherers: Query<(Entity, &Transform, &mut Gatherer, Option<&MovePath>), With<Unit>>,
    mut resource_nodes: Query<(Entity, &Transform, &mut ResourceNode), With<ResourceNodeMarker>>,
) {
    for (entity, transform, mut gatherer, move_path) in gatherers.iter_mut() {
        let pos = transform.translation.truncate();

        match gatherer.state {
            GatherState::Idle => {
                // Do nothing
            }

            GatherState::MovingToResource => {
                // Check if we've arrived (no more move path)
                if move_path.is_none() {
                    // Check if we're near the resource
                    if let Some(resource_entity) = gatherer.target_resource {
                        if let Ok((_, res_transform, _)) = resource_nodes.get(resource_entity) {
                            let distance = pos.distance(res_transform.translation.truncate());
                            if distance < 30.0 {
                                gatherer.state = GatherState::Harvesting;
                                info!("Started harvesting");
                            }
                        } else {
                            // Resource no longer exists
                            gatherer.state = GatherState::Idle;
                            gatherer.target_resource = None;
                        }
                    }
                }
            }

            GatherState::Harvesting => {
                // Harvest resources
                if let Some(resource_entity) = gatherer.target_resource {
                    if let Ok((_, _, mut resource_node)) = resource_nodes.get_mut(resource_entity) {
                        let harvest_amount = gatherer.gather_rate * time.delta_secs();
                        let harvested = resource_node.harvest(harvest_amount);
                        gatherer.carrying += harvested;

                        // Check if we're full or resource is depleted
                        if gatherer.carrying >= gatherer.max_carry || resource_node.is_depleted() {
                            // Head back to drop off
                            if let Some(drop_off) = gatherer.drop_off_pos {
                                let start_tile = TilePos::from_world(pos);
                                let target_tile = TilePos::from_world(drop_off);

                                if let Some(ref map) = walkability_map {
                                    if let Some(path) = map.find_path(start_tile, target_tile) {
                                        let waypoints: Vec<Vec2> =
                                            path.iter().map(|t| t.to_world()).collect();
                                        commands.entity(entity).insert(MovePath {
                                            waypoints,
                                            current_index: 1,
                                        });
                                    }
                                }
                            }
                            gatherer.state = GatherState::ReturningToDropOff;
                            info!(
                                "Carrying {:.1} {:?}, returning to drop off",
                                gatherer.carrying, gatherer.resource_type
                            );
                        }

                        // Mark depleted resources for removal
                        if resource_node.is_depleted() {
                            commands.entity(resource_entity).try_despawn();
                            gatherer.target_resource = None;
                        }
                    } else {
                        // Resource no longer exists
                        if gatherer.carrying > 0.0 {
                            gatherer.state = GatherState::ReturningToDropOff;
                        } else {
                            gatherer.state = GatherState::Idle;
                        }
                        gatherer.target_resource = None;
                    }
                }
            }

            GatherState::ReturningToDropOff => {
                // Check if we've arrived
                if move_path.is_none() {
                    if let Some(drop_off) = gatherer.drop_off_pos {
                        let distance = pos.distance(drop_off);
                        if distance < 30.0 {
                            // Deposit resources
                            if let Some(resource_type) = gatherer.resource_type {
                                match resource_type {
                                    ResourceType::Food => {
                                        player_resources.food += gatherer.carrying
                                    }
                                    ResourceType::Wood => {
                                        player_resources.wood += gatherer.carrying
                                    }
                                    ResourceType::Gold => {
                                        player_resources.gold += gatherer.carrying
                                    }
                                }
                                info!(
                                    "Deposited {:.1} {:?}. Total: Food={:.0}, Wood={:.0}, Gold={:.0}",
                                    gatherer.carrying,
                                    resource_type,
                                    player_resources.food,
                                    player_resources.wood,
                                    player_resources.gold
                                );
                            }
                            gatherer.carrying = 0.0;

                            // Go back to resource if it still exists
                            if let Some(resource_entity) = gatherer.target_resource {
                                if let Ok((_, res_transform, res_node)) =
                                    resource_nodes.get(resource_entity)
                                {
                                    if !res_node.is_depleted() {
                                        let start_tile = TilePos::from_world(pos);
                                        let target_tile = TilePos::from_world(
                                            res_transform.translation.truncate(),
                                        );

                                        if let Some(ref map) = walkability_map {
                                            if let Some(path) =
                                                map.find_path(start_tile, target_tile)
                                            {
                                                let waypoints: Vec<Vec2> =
                                                    path.iter().map(|t| t.to_world()).collect();
                                                commands.entity(entity).insert(MovePath {
                                                    waypoints,
                                                    current_index: 1,
                                                });
                                            }
                                        }
                                        gatherer.state = GatherState::MovingToResource;
                                        continue;
                                    }
                                }
                            }

                            // No more resource to gather
                            gatherer.state = GatherState::Idle;
                            gatherer.target_resource = None;
                        }
                    }
                }
            }
        }
    }
}
