//! Building components and types

use bevy::prelude::*;

use super::construction::UnderConstruction;
use crate::map::TilePos;
use crate::units::{Health, Owner};

/// Marker component for buildings
#[derive(Component)]
pub struct Building;

/// The type of building
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingType {
    TownCenter,
    House,
    LumberCamp,
    MiningCamp,
    Barracks,
    Tower,
}

impl BuildingType {
    /// Display color for this building type
    pub fn color(&self) -> Color {
        match self {
            BuildingType::TownCenter => Color::srgb(0.8, 0.6, 0.2), // Gold/tan
            BuildingType::House => Color::srgb(0.6, 0.4, 0.3),      // Brown
            BuildingType::LumberCamp => Color::srgb(0.5, 0.35, 0.2), // Dark brown
            BuildingType::MiningCamp => Color::srgb(0.5, 0.5, 0.5), // Gray
            BuildingType::Barracks => Color::srgb(0.6, 0.3, 0.3),   // Reddish
            BuildingType::Tower => Color::srgb(0.4, 0.4, 0.5),      // Dark gray
        }
    }

    /// Size of the building in tiles (width, height)
    pub fn tile_size(&self) -> (i32, i32) {
        match self {
            BuildingType::TownCenter => (3, 3),
            BuildingType::House => (2, 2),
            BuildingType::LumberCamp => (2, 2),
            BuildingType::MiningCamp => (2, 2),
            BuildingType::Barracks => (3, 3),
            BuildingType::Tower => (1, 1),
        }
    }

    /// Triangle size for rendering
    pub fn triangle_size(&self) -> f32 {
        match self {
            BuildingType::TownCenter => 50.0,
            BuildingType::House => 30.0,
            BuildingType::LumberCamp => 35.0,
            BuildingType::MiningCamp => 35.0,
            BuildingType::Barracks => 45.0,
            BuildingType::Tower => 25.0,
        }
    }

    /// Cost to build (food, wood, gold)
    pub fn cost(&self) -> (f32, f32, f32) {
        match self {
            BuildingType::TownCenter => (0.0, 0.0, 0.0), // Starting building
            BuildingType::House => (0.0, 30.0, 0.0),
            BuildingType::LumberCamp => (0.0, 100.0, 0.0),
            BuildingType::MiningCamp => (0.0, 100.0, 0.0),
            BuildingType::Barracks => (0.0, 150.0, 0.0),
            BuildingType::Tower => (0.0, 100.0, 50.0),
        }
    }

    /// Time to construct in seconds
    pub fn build_time(&self) -> f32 {
        match self {
            BuildingType::TownCenter => 0.0,
            BuildingType::House => 5.0,
            BuildingType::LumberCamp => 8.0,
            BuildingType::MiningCamp => 8.0,
            BuildingType::Barracks => 15.0,
            BuildingType::Tower => 20.0,
        }
    }

    /// Keyboard key to select this building for placement
    pub fn hotkey(&self) -> Option<KeyCode> {
        match self {
            BuildingType::TownCenter => None, // Can't build more
            BuildingType::House => Some(KeyCode::KeyH),
            BuildingType::LumberCamp => Some(KeyCode::KeyL),
            BuildingType::MiningCamp => Some(KeyCode::KeyM),
            BuildingType::Barracks => Some(KeyCode::KeyB),
            BuildingType::Tower => Some(KeyCode::KeyT),
        }
    }
}

/// Create a triangle mesh
pub fn create_triangle_mesh(size: f32) -> Mesh {
    use bevy::render::mesh::Indices;
    use bevy::render::render_resource::PrimitiveTopology;

    let half = size / 2.0;
    let height = size * 0.866; // sqrt(3)/2 for equilateral triangle

    let vertices = vec![
        [0.0, height / 2.0, 0.0],    // Top
        [-half, -height / 2.0, 0.0], // Bottom left
        [half, -height / 2.0, 0.0],  // Bottom right
    ];

    let normals = vec![[0.0, 0.0, 1.0]; 3];
    let uvs = vec![[0.5, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let indices = Indices::U32(vec![0, 1, 2]);

    Mesh::new(
        PrimitiveTopology::TriangleList,
        bevy::render::render_asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(indices)
}

/// Get max health for a building type
impl BuildingType {
    pub fn max_health(&self) -> f32 {
        match self {
            BuildingType::TownCenter => 600.0,
            BuildingType::House => 200.0,
            BuildingType::LumberCamp => 250.0,
            BuildingType::MiningCamp => 250.0,
            BuildingType::Barracks => 400.0,
            BuildingType::Tower => 300.0,
        }
    }
}

/// Spawn a completed building (like starting Town Center)
pub fn spawn_building(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    building_type: BuildingType,
    tile_pos: TilePos,
) -> Entity {
    let world_pos = tile_pos.to_world();
    let size = building_type.triangle_size();
    let color = building_type.color();

    let mesh = meshes.add(create_triangle_mesh(size));
    let material = materials.add(ColorMaterial::from(color));

    commands
        .spawn((
            Building,
            building_type,
            tile_pos,
            Owner::Player,
            Health::new(building_type.max_health()),
            Mesh2d(mesh),
            MeshMaterial2d(material),
            Transform::from_xyz(world_pos.x, world_pos.y, 8.0),
        ))
        .id()
}

/// Spawn a building under construction (starts dark, needs villagers to build)
pub fn spawn_building_construction(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    building_type: BuildingType,
    tile_pos: TilePos,
) -> Entity {
    let world_pos = tile_pos.to_world();
    let size = building_type.triangle_size();

    // Start with a darker color (30% brightness)
    let base = building_type.color().to_srgba();
    let dark_color = Color::srgb(base.red * 0.3, base.green * 0.3, base.blue * 0.3);

    let mesh = meshes.add(create_triangle_mesh(size));
    let material = materials.add(ColorMaterial::from(dark_color));

    commands
        .spawn((
            Building,
            building_type,
            tile_pos,
            Owner::Player,
            Health::new(building_type.max_health()),
            UnderConstruction::new(building_type.build_time()),
            Mesh2d(mesh),
            MeshMaterial2d(material),
            Transform::from_xyz(world_pos.x, world_pos.y, 8.0),
        ))
        .id()
}

/// Spawn the starting Town Center
pub fn spawn_starting_buildings(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let tile_pos = TilePos::new(10, 10);
    spawn_building(
        &mut commands,
        &mut meshes,
        &mut materials,
        BuildingType::TownCenter,
        tile_pos,
    );
    info!(
        "Spawned Town Center at tile ({}, {})",
        tile_pos.x, tile_pos.y
    );
}
