//! Unit spawning systems

use bevy::prelude::*;

use super::components::{Health, Owner, Unit, UnitType};
use crate::map::TilePos;

/// Spawns some initial units for testing
pub fn spawn_initial_units(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Spawn a few villagers for the player
    spawn_unit(
        &mut commands,
        &mut meshes,
        &mut materials,
        UnitType::Villager,
        TilePos::new(10, 10),
        Owner::Player,
    );
    spawn_unit(
        &mut commands,
        &mut meshes,
        &mut materials,
        UnitType::Villager,
        TilePos::new(11, 10),
        Owner::Player,
    );
    spawn_unit(
        &mut commands,
        &mut meshes,
        &mut materials,
        UnitType::Villager,
        TilePos::new(10, 11),
        Owner::Player,
    );

    // Spawn a spearman
    spawn_unit(
        &mut commands,
        &mut meshes,
        &mut materials,
        UnitType::Spearman,
        TilePos::new(12, 12),
        Owner::Player,
    );

    // Spawn an enemy unit for later testing
    spawn_unit(
        &mut commands,
        &mut meshes,
        &mut materials,
        UnitType::Spearman,
        TilePos::new(20, 20),
        Owner::Enemy,
    );

    info!("Spawned initial units");
}

/// Spawn a single unit at the given tile position (as a circle)
pub fn spawn_unit(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    unit_type: UnitType,
    tile_pos: TilePos,
    owner: Owner,
) -> Entity {
    let world_pos = tile_pos.to_world();
    let size = unit_type.size();

    // Adjust color slightly for enemies
    let color = match owner {
        Owner::Player => unit_type.color(),
        Owner::Enemy => {
            let base = unit_type.color().to_srgba();
            Color::srgb(base.red * 0.7, base.green * 0.7, base.blue * 0.7)
        }
    };

    // Create circle mesh for units
    let mesh = meshes.add(Circle::new(size / 2.0));
    let material = materials.add(ColorMaterial::from(color));

    commands
        .spawn((
            Unit,
            unit_type,
            owner,
            Health::new(100.0),
            Mesh2d(mesh),
            MeshMaterial2d(material),
            Transform::from_xyz(world_pos.x, world_pos.y, 10.0),
        ))
        .id()
}
