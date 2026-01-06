//! Building placement system

use bevy::prelude::*;

use crate::input::CursorWorldPos;
use crate::map::{TilePos, WalkabilityMap};
use crate::resources::PlayerResources;

use super::components::{create_triangle_mesh, spawn_building_construction, BuildingType};

/// Resource tracking the current placement mode
#[derive(Resource, Default)]
pub struct PlacementMode {
    pub active: bool,
    pub building_type: Option<BuildingType>,
}

/// Marker for the placement ghost (preview)
#[derive(Component)]
pub struct PlacementGhost;

/// Handle keyboard input to enter/exit placement mode
pub fn handle_placement_input(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut placement_mode: ResMut<PlacementMode>,
    player_resources: Res<PlayerResources>,
    ghost_query: Query<Entity, With<PlacementGhost>>,
) {
    // Check for building hotkeys
    let building_types = [
        BuildingType::House,
        BuildingType::LumberCamp,
        BuildingType::MiningCamp,
        BuildingType::Barracks,
        BuildingType::Tower,
    ];

    for building_type in building_types {
        if let Some(hotkey) = building_type.hotkey() {
            if keyboard.just_pressed(hotkey) {
                let (food, wood, gold) = building_type.cost();

                if player_resources.can_afford(food, wood, gold) {
                    // Remove existing ghost if any
                    for entity in ghost_query.iter() {
                        commands.entity(entity).despawn();
                    }

                    // Enter placement mode
                    placement_mode.active = true;
                    placement_mode.building_type = Some(building_type);

                    // Spawn ghost triangle
                    let size = building_type.triangle_size();
                    let mesh = meshes.add(create_triangle_mesh(size));
                    let color = building_type.color().with_alpha(0.5);
                    let material = materials.add(ColorMaterial::from(color));

                    commands.spawn((
                        PlacementGhost,
                        Mesh2d(mesh),
                        MeshMaterial2d(material),
                        Transform::from_xyz(0.0, 0.0, 15.0),
                    ));

                    info!(
                        "Placement mode: {:?} (cost: {} wood, {} gold)",
                        building_type, wood, gold
                    );
                } else {
                    info!(
                        "Cannot afford {:?} (need {} wood, {} gold)",
                        building_type, wood, gold
                    );
                }
                return;
            }
        }
    }

    // Escape to cancel placement
    if keyboard.just_pressed(KeyCode::Escape) && placement_mode.active {
        placement_mode.active = false;
        placement_mode.building_type = None;

        // Remove ghost
        for entity in ghost_query.iter() {
            commands.entity(entity).despawn();
        }

        info!("Placement cancelled");
    }
}

/// Update ghost position to follow cursor
pub fn update_placement_ghost(
    cursor_world: Res<CursorWorldPos>,
    placement_mode: Res<PlacementMode>,
    mut ghost_query: Query<&mut Transform, With<PlacementGhost>>,
) {
    if !placement_mode.active {
        return;
    }

    let Some(cursor_pos) = cursor_world.pos else {
        return;
    };

    // Snap to tile grid
    let tile_pos = TilePos::from_world(cursor_pos);
    let snapped_pos = tile_pos.to_world();

    for mut transform in ghost_query.iter_mut() {
        transform.translation.x = snapped_pos.x;
        transform.translation.y = snapped_pos.y;
    }
}

/// Check if a building can be placed at the given position
fn check_placement_valid(map: &WalkabilityMap, pos: TilePos, building_type: BuildingType) -> bool {
    let (width, height) = building_type.tile_size();

    // Check all tiles the building would occupy
    for dx in 0..width {
        for dy in 0..height {
            let check_x = pos.x + dx - width / 2;
            let check_y = pos.y + dy - height / 2;

            // Must be walkable (not water)
            if !map.is_walkable(check_x, check_y) {
                return false;
            }
        }
    }

    true
}

/// Place building when clicking in placement mode
pub fn place_building(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    cursor_world: Res<CursorWorldPos>,
    mut placement_mode: ResMut<PlacementMode>,
    mut player_resources: ResMut<PlayerResources>,
    walkability_map: Option<Res<WalkabilityMap>>,
    ghost_query: Query<Entity, With<PlacementGhost>>,
) {
    if !placement_mode.active {
        return;
    }

    if !mouse_button.just_pressed(MouseButton::Left) {
        return;
    }

    let Some(cursor_pos) = cursor_world.pos else {
        return;
    };

    let Some(building_type) = placement_mode.building_type else {
        return;
    };

    let tile_pos = TilePos::from_world(cursor_pos);

    // Check validity
    let is_valid = if let Some(ref map) = walkability_map {
        check_placement_valid(map, tile_pos, building_type)
    } else {
        true
    };

    if !is_valid {
        info!("Cannot place building here");
        return;
    }

    // Deduct cost
    let (food, wood, gold) = building_type.cost();
    if !player_resources.spend(food, wood, gold) {
        info!("Cannot afford building");
        return;
    }

    // Spawn building (under construction)
    spawn_building_construction(
        &mut commands,
        &mut meshes,
        &mut materials,
        building_type,
        tile_pos,
    );

    info!(
        "Placed {:?} at ({}, {}). Resources: Food={:.0}, Wood={:.0}, Gold={:.0}",
        building_type,
        tile_pos.x,
        tile_pos.y,
        player_resources.food,
        player_resources.wood,
        player_resources.gold
    );

    // Exit placement mode
    placement_mode.active = false;
    placement_mode.building_type = None;

    // Remove ghost
    for entity in ghost_query.iter() {
        commands.entity(entity).despawn();
    }
}
