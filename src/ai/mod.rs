//! AI module - enemy computer opponent

mod enemy;

use bevy::prelude::*;

use crate::core::GameState;

pub use enemy::EnemyAI;

/// Plugin for AI systems
pub struct AIPlugin;

impl Plugin for AIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, enemy::setup_enemy_ai).add_systems(
            Update,
            (
                enemy::ai_decision_timer,
                enemy::ai_manage_villagers,
                enemy::ai_train_units,
                enemy::ai_attack_player,
            )
                .run_if(in_state(GameState::Playing)),
        );
    }
}
