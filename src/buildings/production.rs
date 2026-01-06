//! Unit production system - buildings can train units

use bevy::prelude::*;

use crate::map::TilePos;
use crate::resources::PlayerResources;
use crate::units::{Selected, UnitType};

use super::components::{Building, BuildingType};
use super::construction::UnderConstruction;

/// Component for buildings that can produce units
#[derive(Component)]
pub struct ProductionQueue {
    pub queue: Vec<UnitType>,
    pub current_progress: f32,
    pub rally_point: Option<Vec2>,
}

impl Default for ProductionQueue {
    fn default() -> Self {
        Self {
            queue: Vec::new(),
            current_progress: 0.0,
            rally_point: None,
        }
    }
}

/// Training time for each unit type
fn get_training_time(unit_type: UnitType) -> f32 {
    match unit_type {
        UnitType::Villager => 5.0,
        UnitType::Spearman => 8.0,
        UnitType::Archer => 10.0,
        UnitType::Scout => 6.0,
        UnitType::HeavyInfantry => 12.0,
    }
}

/// Get unit cost (food, wood, gold)
fn get_unit_cost(unit_type: UnitType) -> (f32, f32, f32) {
    match unit_type {
        UnitType::Villager => (50.0, 0.0, 0.0),
        UnitType::Spearman => (50.0, 0.0, 25.0),
        UnitType::Archer => (40.0, 0.0, 40.0),
        UnitType::Scout => (80.0, 0.0, 0.0),
        UnitType::HeavyInfantry => (60.0, 0.0, 40.0),
    }
}

/// Which building can train which units
fn can_train(building_type: BuildingType, unit_type: UnitType) -> bool {
    match building_type {
        BuildingType::TownCenter => matches!(unit_type, UnitType::Villager),
        BuildingType::Barracks => matches!(
            unit_type,
            UnitType::Spearman | UnitType::Archer | UnitType::Scout | UnitType::HeavyInfantry
        ),
        _ => false,
    }
}

/// Handle keyboard input to queue units from selected buildings
pub fn queue_unit_production(
    mut player_resources: ResMut<PlayerResources>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut buildings: Query<
        (&BuildingType, &mut ProductionQueue),
        (With<Building>, With<Selected>, Without<UnderConstruction>),
    >,
) {
    // Unit hotkeys (avoid WASD which are camera controls)
    let unit_keys = [
        (KeyCode::KeyV, UnitType::Villager),
        (KeyCode::KeyE, UnitType::Spearman),
        (KeyCode::KeyR, UnitType::Archer),
        (KeyCode::KeyF, UnitType::Scout),
        (KeyCode::KeyG, UnitType::HeavyInfantry),
    ];

    for (key, unit_type) in unit_keys {
        if keyboard.just_pressed(key) {
            for (building_type, mut production) in buildings.iter_mut() {
                if !can_train(*building_type, unit_type) {
                    continue;
                }

                let (food, wood, gold) = get_unit_cost(unit_type);

                if player_resources.spend(food, wood, gold) {
                    production.queue.push(unit_type);
                    info!(
                        "Queued {:?} at {:?} (queue size: {})",
                        unit_type,
                        building_type,
                        production.queue.len()
                    );
                } else {
                    info!(
                        "Cannot afford {:?} (need {} food, {} gold)",
                        unit_type, food, gold
                    );
                }
            }
        }
    }
}

/// Process production queues and spawn units
pub fn process_production(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut buildings: Query<
        (&Transform, &BuildingType, &mut ProductionQueue),
        (With<Building>, Without<UnderConstruction>),
    >,
) {
    for (transform, building_type, mut production) in buildings.iter_mut() {
        if production.queue.is_empty() {
            continue;
        }

        let unit_type = production.queue[0];
        let training_time = get_training_time(unit_type);

        production.current_progress += time.delta_secs();

        if production.current_progress >= training_time {
            // Unit complete - spawn it
            let building_pos = transform.translation.truncate();
            let spawn_pos = production
                .rally_point
                .unwrap_or(building_pos + Vec2::new(40.0, -20.0));
            let spawn_tile = TilePos::from_world(spawn_pos);

            // Spawn the unit
            crate::units::spawn_unit(
                &mut commands,
                &mut meshes,
                &mut materials,
                unit_type,
                spawn_tile,
                crate::units::Owner::Player,
            );

            info!("{:?} trained from {:?}!", unit_type, building_type);

            // Remove from queue and reset progress
            production.queue.remove(0);
            production.current_progress = 0.0;
        }
    }
}

/// Add ProductionQueue to buildings that can produce
pub fn setup_production_buildings(
    mut commands: Commands,
    buildings: Query<
        (Entity, &BuildingType),
        (
            With<Building>,
            Without<ProductionQueue>,
            Without<UnderConstruction>,
        ),
    >,
) {
    for (entity, building_type) in buildings.iter() {
        match building_type {
            BuildingType::TownCenter | BuildingType::Barracks => {
                commands.entity(entity).insert(ProductionQueue::default());
            }
            _ => {}
        }
    }
}

/// Allow selecting buildings
pub fn select_buildings(
    mut commands: Commands,
    mouse_button: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    cursor_world: Res<crate::input::CursorWorldPos>,
    buildings: Query<
        (Entity, &Transform, &BuildingType),
        (With<Building>, Without<UnderConstruction>),
    >,
    selected: Query<Entity, With<Selected>>,
) {
    if !mouse_button.just_pressed(MouseButton::Left) {
        return;
    }

    let Some(click_pos) = cursor_world.pos else {
        return;
    };

    // Check if we clicked on a building
    let mut clicked_building: Option<Entity> = None;

    for (entity, transform, building_type) in buildings.iter() {
        let building_pos = transform.translation.truncate();
        let size = building_type.triangle_size();
        let distance = click_pos.distance(building_pos);

        if distance < size * 0.7 {
            clicked_building = Some(entity);
            break;
        }
    }

    let shift_held = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);

    if let Some(entity) = clicked_building {
        if !shift_held {
            // Clear previous selection
            for e in selected.iter() {
                commands.entity(e).remove::<Selected>();
            }
        }
        commands.entity(entity).insert(Selected);
        info!("Selected building");
    }
}
