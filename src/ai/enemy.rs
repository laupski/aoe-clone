//! Enemy AI - simple computer opponent

use bevy::prelude::*;

use crate::buildings::{Building, BuildingType};
use crate::map::{TilePos, WalkabilityMap};
use crate::units::combat::AttackTarget;
use crate::units::movement::MovePath;
use crate::units::{spawn_unit, Health, Owner, Unit, UnitType};

/// Resource tracking enemy AI state
#[derive(Resource)]
pub struct EnemyAI {
    /// Enemy's resources
    pub food: f32,
    pub wood: f32,
    pub gold: f32,
    /// Timer for decisions
    pub decision_timer: f32,
    /// Timer for attacks
    pub attack_timer: f32,
    /// Whether an attack is in progress
    pub attacking: bool,
}

impl Default for EnemyAI {
    fn default() -> Self {
        Self {
            food: 300.0, // Start with some resources
            wood: 300.0,
            gold: 150.0,
            decision_timer: 0.0,
            attack_timer: 0.0,
            attacking: false,
        }
    }
}

impl EnemyAI {
    pub fn can_afford(&self, food: f32, wood: f32, gold: f32) -> bool {
        self.food >= food && self.wood >= wood && self.gold >= gold
    }

    pub fn spend(&mut self, food: f32, wood: f32, gold: f32) -> bool {
        if self.can_afford(food, wood, gold) {
            self.food -= food;
            self.wood -= wood;
            self.gold -= gold;
            true
        } else {
            false
        }
    }
}

/// Set up the enemy AI
pub fn setup_enemy_ai(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.init_resource::<EnemyAI>();

    // Spawn enemy Town Center on opposite side of map
    let enemy_tc_pos = TilePos::new(25, 25);
    spawn_enemy_building(
        &mut commands,
        &mut meshes,
        &mut materials,
        BuildingType::TownCenter,
        enemy_tc_pos,
    );

    // Spawn initial enemy villagers
    for i in 0..3 {
        spawn_unit(
            &mut commands,
            &mut meshes,
            &mut materials,
            UnitType::Villager,
            TilePos::new(25 + i, 24),
            Owner::Enemy,
        );
    }

    // Spawn initial enemy military
    spawn_unit(
        &mut commands,
        &mut meshes,
        &mut materials,
        UnitType::Spearman,
        TilePos::new(24, 25),
        Owner::Enemy,
    );
    spawn_unit(
        &mut commands,
        &mut meshes,
        &mut materials,
        UnitType::Spearman,
        TilePos::new(26, 26),
        Owner::Enemy,
    );

    info!("Enemy AI initialized");
}

/// Spawn an enemy building
fn spawn_enemy_building(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    building_type: BuildingType,
    tile_pos: TilePos,
) -> Entity {
    use crate::buildings::create_triangle_mesh;

    let world_pos = tile_pos.to_world();
    let size = building_type.triangle_size();

    // Darker color for enemy buildings
    let base = building_type.color().to_srgba();
    let color = Color::srgb(base.red * 0.6, base.green * 0.6, base.blue * 0.6);

    let mesh = meshes.add(create_triangle_mesh(size));
    let material = materials.add(ColorMaterial::from(color));

    commands
        .spawn((
            Building,
            building_type,
            tile_pos,
            Owner::Enemy,
            Health::new(500.0),
            Mesh2d(mesh),
            MeshMaterial2d(material),
            Transform::from_xyz(world_pos.x, world_pos.y, 8.0),
        ))
        .id()
}

/// Timer for AI decision making
pub fn ai_decision_timer(time: Res<Time>, mut ai: ResMut<EnemyAI>) {
    ai.decision_timer += time.delta_secs();
    ai.attack_timer += time.delta_secs();

    // Simulate resource gathering (simplified - just give resources over time)
    // In a full implementation, villagers would actually gather
    ai.food += 5.0 * time.delta_secs();
    ai.wood += 3.0 * time.delta_secs();
    ai.gold += 2.0 * time.delta_secs();
}

/// AI manages villagers - for now just simulates gathering
pub fn ai_manage_villagers(
    _ai: Res<EnemyAI>,
    _enemy_villagers: Query<Entity, (With<Unit>, With<Owner>)>,
) {
    // Simplified - we're already simulating resource income in ai_decision_timer
    // A full implementation would send villagers to gather resources
}

/// AI trains military units periodically
pub fn ai_train_units(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut ai: ResMut<EnemyAI>,
    enemy_buildings: Query<(&BuildingType, &TilePos, &Owner), With<Building>>,
    enemy_units: Query<(&UnitType, &Owner), With<Unit>>,
) {
    // Only make decisions every 5 seconds
    if ai.decision_timer < 5.0 {
        return;
    }
    ai.decision_timer = 0.0;

    // Count enemy military units
    let military_count = enemy_units
        .iter()
        .filter(|(unit_type, owner)| **owner == Owner::Enemy && **unit_type != UnitType::Villager)
        .count();

    // Find enemy Town Center for spawn point
    let spawn_pos = enemy_buildings
        .iter()
        .find(|(bt, _, owner)| **bt == BuildingType::TownCenter && **owner == Owner::Enemy)
        .map(|(_, pos, _)| *pos);

    let Some(tc_pos) = spawn_pos else {
        return;
    };

    // Train units based on resources and current army size
    if military_count < 10 {
        // Prefer spearmen, occasionally archers
        let unit_to_train = if ai.gold > 100.0 && military_count % 3 == 2 {
            UnitType::Archer
        } else {
            UnitType::Spearman
        };

        let (food_cost, gold_cost) = match unit_to_train {
            UnitType::Spearman => (50.0, 25.0),
            UnitType::Archer => (40.0, 40.0),
            _ => (50.0, 25.0),
        };

        if ai.can_afford(food_cost, 0.0, gold_cost) {
            ai.spend(food_cost, 0.0, gold_cost);

            // Spawn near Town Center
            let spawn_tile = TilePos::new(tc_pos.x + 1, tc_pos.y + 1);
            spawn_unit(
                &mut commands,
                &mut meshes,
                &mut materials,
                unit_to_train,
                spawn_tile,
                Owner::Enemy,
            );
            info!("Enemy trained {:?}", unit_to_train);
        }
    }
}

/// AI attacks player periodically
pub fn ai_attack_player(
    mut commands: Commands,
    mut ai: ResMut<EnemyAI>,
    walkability: Option<Res<WalkabilityMap>>,
    enemy_units: Query<
        (Entity, &Transform, &UnitType, &Owner),
        (With<Unit>, Without<AttackTarget>),
    >,
    player_buildings: Query<(&Transform, &Owner), With<Building>>,
    player_units: Query<(Entity, &Transform, &Owner), With<Unit>>,
) {
    // Attack every 60 seconds
    if ai.attack_timer < 60.0 {
        return;
    }

    // Count available military units
    let available_military: Vec<_> = enemy_units
        .iter()
        .filter(|(_, _, ut, owner)| **owner == Owner::Enemy && **ut != UnitType::Villager)
        .collect();

    // Need at least 3 units to attack
    if available_military.len() < 3 {
        return;
    }

    ai.attack_timer = 0.0;
    ai.attacking = true;

    // Find player Town Center or any player building
    let target_pos = player_buildings
        .iter()
        .find(|(_, owner)| **owner == Owner::Player)
        .map(|(t, _)| t.translation.truncate());

    // Or find any player unit
    let target_pos = target_pos.or_else(|| {
        player_units
            .iter()
            .find(|(_, _, owner)| **owner == Owner::Player)
            .map(|(_, t, _)| t.translation.truncate())
    });

    let Some(target) = target_pos else {
        return;
    };

    let Some(ref map) = walkability else {
        return;
    };

    info!(
        "Enemy launching attack with {} units!",
        available_military.len()
    );

    // Send all military units to attack
    for (entity, transform, _unit_type, _) in available_military {
        let current_pos = transform.translation.truncate();
        let start_tile = TilePos::from_world(current_pos);
        let target_tile = TilePos::from_world(target);

        if let Some(path) = map.find_path(start_tile, target_tile) {
            let waypoints: Vec<Vec2> = path.iter().map(|t| t.to_world()).collect();

            commands.entity(entity).insert(MovePath {
                waypoints,
                current_index: 1,
            });
        }
    }
}
