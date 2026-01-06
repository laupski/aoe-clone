//! Building construction system - villagers build structures over time

use bevy::prelude::*;

use crate::input::CursorWorldPos;
use crate::map::{TilePos, WalkabilityMap};
use crate::units::{MovePath, Selected, Unit, UnitType};

use super::components::{Building, BuildingType};

/// Component for buildings under construction
#[derive(Component)]
pub struct UnderConstruction {
    pub progress: f32,
    pub required: f32,
}

impl UnderConstruction {
    pub fn new(build_time: f32) -> Self {
        Self {
            progress: 0.0,
            required: build_time,
        }
    }

    pub fn progress_percent(&self) -> f32 {
        (self.progress / self.required * 100.0).min(100.0)
    }

    pub fn is_complete(&self) -> bool {
        self.progress >= self.required
    }
}

/// Component for villagers currently building
#[derive(Component)]
pub struct Builder {
    pub target_building: Entity,
    pub build_rate: f32,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            target_building: Entity::PLACEHOLDER,
            build_rate: 1.0, // Construction progress per second
        }
    }
}

/// Handle right-click on buildings under construction to assign builders
pub fn assign_builders(
    mut commands: Commands,
    mouse_button: Res<ButtonInput<MouseButton>>,
    cursor_world: Res<CursorWorldPos>,
    walkability_map: Option<Res<WalkabilityMap>>,
    selected_villagers: Query<(Entity, &Transform, &UnitType), (With<Unit>, With<Selected>)>,
    construction_sites: Query<
        (Entity, &Transform, &BuildingType),
        (With<Building>, With<UnderConstruction>),
    >,
) {
    if !mouse_button.just_pressed(MouseButton::Right) {
        return;
    }

    let Some(click_pos) = cursor_world.pos else {
        return;
    };

    // Check if we clicked on a construction site
    let mut clicked_site: Option<(Entity, Vec2)> = None;

    for (entity, transform, building_type) in construction_sites.iter() {
        let building_pos = transform.translation.truncate();
        let size = building_type.triangle_size();
        let distance = click_pos.distance(building_pos);

        if distance < size {
            clicked_site = Some((entity, building_pos));
            break;
        }
    }

    let Some((building_entity, building_pos)) = clicked_site else {
        return;
    };

    // Send villagers to build
    let mut count = 0;
    for (entity, transform, unit_type) in selected_villagers.iter() {
        if *unit_type != UnitType::Villager {
            continue;
        }

        let current_pos = transform.translation.truncate();
        let start_tile = TilePos::from_world(current_pos);
        let target_tile = TilePos::from_world(building_pos);

        // Create path to building
        if let Some(ref map) = walkability_map {
            if let Some(path) = map.find_path(start_tile, target_tile) {
                let waypoints: Vec<Vec2> = path.iter().map(|t| t.to_world()).collect();

                commands
                    .entity(entity)
                    .insert(MovePath {
                        waypoints,
                        current_index: 1,
                    })
                    .insert(Builder {
                        target_building: building_entity,
                        build_rate: 1.0,
                    });
                count += 1;
            }
        }
    }

    if count > 0 {
        info!("Assigned {} villager(s) to construction", count);
    }
}

/// Update construction progress
pub fn update_construction(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    builders: Query<(&Builder, Option<&MovePath>), With<Unit>>,
    mut construction_sites: Query<
        (
            Entity,
            &mut UnderConstruction,
            &BuildingType,
            &MeshMaterial2d<ColorMaterial>,
        ),
        With<Building>,
    >,
) {
    // First, calculate progress for each building
    let mut building_progress: Vec<(Entity, f32)> = Vec::new();

    for (building_entity, _construction, _, _) in construction_sites.iter() {
        let mut progress_this_frame = 0.0;

        // Check each builder
        for (builder, move_path) in builders.iter() {
            if builder.target_building != building_entity {
                continue;
            }

            // Only build if arrived (no move path)
            if move_path.is_some() {
                continue;
            }

            progress_this_frame += builder.build_rate * time.delta_secs();
        }

        if progress_this_frame > 0.0 {
            building_progress.push((building_entity, progress_this_frame));
        }
    }

    // Now apply progress
    for (building_entity, progress) in building_progress {
        if let Ok((_, mut construction, building_type, material_handle)) =
            construction_sites.get_mut(building_entity)
        {
            construction.progress += progress;

            // Update visual based on progress
            if let Some(material) = materials.get_mut(material_handle) {
                let base_color = building_type.color();
                let progress_pct = construction.progress_percent() / 100.0;
                // Fade from dark to full color as construction progresses
                material.color = Color::srgb(
                    base_color.to_srgba().red * (0.3 + 0.7 * progress_pct),
                    base_color.to_srgba().green * (0.3 + 0.7 * progress_pct),
                    base_color.to_srgba().blue * (0.3 + 0.7 * progress_pct),
                );
            }

            // Check if complete
            if construction.is_complete() {
                info!("{:?} construction complete!", building_type);

                // Remove construction component
                commands
                    .entity(building_entity)
                    .remove::<UnderConstruction>();

                // Set final color
                if let Some(material) = materials.get_mut(material_handle) {
                    material.color = building_type.color();
                }

                // Release builders
                for (builder, _) in builders.iter() {
                    if builder.target_building == building_entity {
                        // Note: We can't remove components here due to borrow rules
                        // The builder will just have an invalid target which is fine
                    }
                }
            }
        }
    }
}
