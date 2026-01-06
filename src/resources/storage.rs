//! Player resource storage

use bevy::prelude::*;

/// Tracks the player's current resources
#[derive(Resource, Debug)]
pub struct PlayerResources {
    pub food: f32,
    pub wood: f32,
    pub gold: f32,
}

impl Default for PlayerResources {
    fn default() -> Self {
        Self {
            // Starting resources
            food: 200.0,
            wood: 200.0,
            gold: 100.0,
        }
    }
}

impl PlayerResources {
    /// Check if player can afford a cost
    pub fn can_afford(&self, food: f32, wood: f32, gold: f32) -> bool {
        self.food >= food && self.wood >= wood && self.gold >= gold
    }

    /// Deduct resources, returns true if successful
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

    /// Add resources
    pub fn add(&mut self, food: f32, wood: f32, gold: f32) {
        self.food += food;
        self.wood += wood;
        self.gold += gold;
    }
}
