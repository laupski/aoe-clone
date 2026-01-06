//! Unit components - data attached to unit entities

use bevy::prelude::*;

/// Marker component indicating this entity is a unit
#[derive(Component)]
pub struct Unit;

/// The type of unit
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitType {
    Villager,
    Spearman,
    Archer,
    Scout,
    HeavyInfantry,
}

impl UnitType {
    /// Get the display color for this unit type (placeholder graphics)
    pub fn color(&self) -> Color {
        match self {
            UnitType::Villager => Color::srgb(0.8, 0.6, 0.4), // Tan/brown
            UnitType::Spearman => Color::srgb(0.6, 0.6, 0.9), // Light blue
            UnitType::Archer => Color::srgb(0.2, 0.8, 0.2),   // Green
            UnitType::Scout => Color::srgb(0.9, 0.9, 0.2),    // Yellow
            UnitType::HeavyInfantry => Color::srgb(0.7, 0.2, 0.2), // Red
        }
    }

    /// Get the size of this unit (for rendering)
    pub fn size(&self) -> f32 {
        match self {
            UnitType::Villager => 20.0,
            UnitType::Spearman => 22.0,
            UnitType::Archer => 20.0,
            UnitType::Scout => 18.0,
            UnitType::HeavyInfantry => 26.0,
        }
    }

    /// Get the movement speed of this unit
    pub fn speed(&self) -> f32 {
        match self {
            UnitType::Villager => 80.0,
            UnitType::Spearman => 70.0,
            UnitType::Archer => 75.0,
            UnitType::Scout => 120.0,
            UnitType::HeavyInfantry => 50.0,
        }
    }
}

/// Component marking a unit as selected
#[derive(Component)]
pub struct Selected;

/// Health component
#[derive(Component)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub fn new(max: f32) -> Self {
        Self { current: max, max }
    }
}

/// Which player owns this unit
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Player,
    Enemy,
}
