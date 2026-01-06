//! Core module - game states and main flow

mod ages;
mod states;

use bevy::prelude::*;

pub use ages::{Age, AgeResearch};
pub use states::GameState;

/// Plugin for core game functionality
pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<Age>()
            .add_systems(Startup, states::setup_menu)
            .add_systems(
                Update,
                (
                    states::handle_menu_input.run_if(in_state(GameState::Menu)),
                    states::handle_pause_input.run_if(in_state(GameState::Playing)),
                    states::handle_paused_input.run_if(in_state(GameState::Paused)),
                    states::handle_victory_input.run_if(in_state(GameState::Victory)),
                    states::handle_defeat_input.run_if(in_state(GameState::Defeat)),
                    ages::start_age_advancement.run_if(in_state(GameState::Playing)),
                    ages::process_age_advancement.run_if(in_state(GameState::Playing)),
                    states::check_win_conditions.run_if(in_state(GameState::Playing)),
                ),
            )
            .add_systems(OnEnter(GameState::Menu), states::show_menu)
            .add_systems(OnExit(GameState::Menu), states::hide_menu)
            .add_systems(OnEnter(GameState::Paused), states::show_pause_menu)
            .add_systems(OnExit(GameState::Paused), states::hide_pause_menu)
            .add_systems(OnEnter(GameState::Victory), states::show_victory_screen)
            .add_systems(OnExit(GameState::Victory), states::hide_game_over_screen)
            .add_systems(OnEnter(GameState::Defeat), states::show_defeat_screen)
            .add_systems(OnExit(GameState::Defeat), states::hide_game_over_screen);
    }
}
