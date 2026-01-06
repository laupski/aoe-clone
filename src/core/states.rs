//! Game states - menu, playing, paused

use bevy::prelude::*;

use crate::buildings::{Building, BuildingType};
use crate::units::Owner;

/// The current state of the game
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    Paused,
    Victory,
    Defeat,
}

/// Marker for menu UI elements
#[derive(Component)]
pub struct MenuUI;

/// Marker for pause menu UI elements
#[derive(Component)]
pub struct PauseMenuUI;

/// Set up the menu (creates hidden menu elements)
pub fn setup_menu(mut commands: Commands) {
    // Main menu container
    commands
        .spawn((
            MenuUI,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.1, 0.1, 0.2, 0.95)),
        ))
        .with_children(|parent| {
            // Title
            parent.spawn((
                Text::new("Age of Empires Clone"),
                TextFont {
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.8, 0.3)),
                Node {
                    margin: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                },
            ));

            // Instructions
            parent.spawn((
                Text::new("Press ENTER to Start"),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(20.0)),
                    ..default()
                },
            ));

            parent.spawn((
                Text::new("Press ESC to Pause during game"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(0.7, 0.7, 0.7)),
            ));
        });

    info!("Menu created");
}

/// Show the main menu
pub fn show_menu(mut query: Query<&mut Visibility, With<MenuUI>>) {
    for mut visibility in query.iter_mut() {
        *visibility = Visibility::Visible;
    }
}

/// Hide the main menu
pub fn hide_menu(mut query: Query<&mut Visibility, With<MenuUI>>) {
    for mut visibility in query.iter_mut() {
        *visibility = Visibility::Hidden;
    }
}

/// Handle menu input
pub fn handle_menu_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Enter) {
        info!("Starting game...");
        next_state.set(GameState::Playing);
    }
}

/// Handle pause input during gameplay
pub fn handle_pause_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        info!("Game paused");
        next_state.set(GameState::Paused);
    }
}

/// Handle input while paused
pub fn handle_paused_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) || keyboard.just_pressed(KeyCode::Enter) {
        info!("Game resumed");
        next_state.set(GameState::Playing);
    }
}

/// Show pause menu
pub fn show_pause_menu(mut commands: Commands) {
    commands
        .spawn((
            PauseMenuUI,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("PAUSED"),
                TextFont {
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(20.0)),
                    ..default()
                },
            ));

            parent.spawn((
                Text::new("Press ESC or ENTER to Resume"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
            ));
        });
}

/// Hide pause menu
pub fn hide_pause_menu(mut commands: Commands, query: Query<Entity, With<PauseMenuUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

/// Marker for game over UI
#[derive(Component)]
pub struct GameOverUI;

/// Check for victory/defeat conditions
pub fn check_win_conditions(
    mut next_state: ResMut<NextState<GameState>>,
    buildings: Query<(&BuildingType, &Owner), With<Building>>,
) {
    let mut player_has_tc = false;
    let mut enemy_has_tc = false;

    for (building_type, owner) in buildings.iter() {
        if *building_type == BuildingType::TownCenter {
            match owner {
                Owner::Player => player_has_tc = true,
                Owner::Enemy => enemy_has_tc = true,
            }
        }
    }

    if !player_has_tc {
        info!("Player Town Center destroyed - DEFEAT!");
        next_state.set(GameState::Defeat);
    } else if !enemy_has_tc {
        info!("Enemy Town Center destroyed - VICTORY!");
        next_state.set(GameState::Victory);
    }
}

/// Show victory screen
pub fn show_victory_screen(mut commands: Commands) {
    commands
        .spawn((
            GameOverUI,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.2, 0.0, 0.9)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("VICTORY!"),
                TextFont {
                    font_size: 72.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.85, 0.0)),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            parent.spawn((
                Text::new("You have destroyed the enemy!"),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                },
            ));

            parent.spawn((
                Text::new("Press ENTER to return to menu"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
            ));
        });
}

/// Show defeat screen
pub fn show_defeat_screen(mut commands: Commands) {
    commands
        .spawn((
            GameOverUI,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.3, 0.0, 0.0, 0.9)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("DEFEAT"),
                TextFont {
                    font_size: 72.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.2, 0.2)),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));

            parent.spawn((
                Text::new("Your Town Center has been destroyed!"),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(40.0)),
                    ..default()
                },
            ));

            parent.spawn((
                Text::new("Press ENTER to return to menu"),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.8, 0.8)),
            ));
        });
}

/// Hide game over screen
pub fn hide_game_over_screen(mut commands: Commands, query: Query<Entity, With<GameOverUI>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

/// Handle input on victory screen
pub fn handle_victory_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Menu);
    }
}

/// Handle input on defeat screen
pub fn handle_defeat_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Menu);
    }
}
