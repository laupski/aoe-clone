//! HUD - resource display and selection info

use bevy::prelude::*;

use crate::buildings::{Building, BuildingType, ProductionQueue, UnderConstruction};
use crate::core::{Age, AgeResearch};
use crate::resources::PlayerResources;
use crate::units::{Health, Selected, Unit, UnitType};

/// Marker for the resource display text
#[derive(Component)]
pub struct ResourceDisplay;

/// Marker for the selection info text
#[derive(Component)]
pub struct SelectionDisplay;

/// Set up the HUD
pub fn setup_hud(mut commands: Commands) {
    // Resource display at top-left
    commands.spawn((
        ResourceDisplay,
        Text::new("Food: 0  Wood: 0  Gold: 0"),
        TextFont {
            font_size: 24.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
    ));

    // Selection info at bottom-left
    commands.spawn((
        SelectionDisplay,
        Text::new(""),
        TextFont {
            font_size: 20.0,
            ..default()
        },
        TextColor(Color::srgb(0.9, 0.9, 0.7)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
    ));

    // Controls help at bottom-right
    commands.spawn((
        Text::new("Controls: WASD=Camera  Scroll=Zoom\nH/L/M/B/T=Build  V=Villager\nLeft=Select  Right=Move/Attack"),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgb(0.7, 0.7, 0.7)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(10.0),
            right: Val::Px(10.0),
            ..default()
        },
    ));

    info!("HUD initialized");
}

/// Update the resource display
pub fn update_resource_display(
    player_resources: Res<PlayerResources>,
    age: Res<Age>,
    mut query: Query<&mut Text, With<ResourceDisplay>>,
) {
    for mut text in query.iter_mut() {
        **text = format!(
            "{}  |  Food: {:.0}  Wood: {:.0}  Gold: {:.0}",
            age.name(),
            player_resources.food,
            player_resources.wood,
            player_resources.gold
        );
    }
}

/// Update the selection display
pub fn update_selection_display(
    mut query: Query<&mut Text, With<SelectionDisplay>>,
    current_age: Res<Age>,
    selected_units: Query<(&UnitType, &Health), (With<Unit>, With<Selected>)>,
    selected_buildings: Query<
        (
            &BuildingType,
            Option<&ProductionQueue>,
            Option<&UnderConstruction>,
            Option<&AgeResearch>,
        ),
        (With<Building>, With<Selected>),
    >,
) {
    for mut text in query.iter_mut() {
        let mut lines: Vec<String> = Vec::new();

        // Count selected units by type
        let mut unit_counts: std::collections::HashMap<UnitType, (usize, f32, f32)> =
            std::collections::HashMap::new();

        for (unit_type, health) in selected_units.iter() {
            let entry = unit_counts.entry(*unit_type).or_insert((0, 0.0, 0.0));
            entry.0 += 1;
            entry.1 += health.current;
            entry.2 += health.max;
        }

        for (unit_type, (count, current_hp, max_hp)) in unit_counts.iter() {
            if *count == 1 {
                lines.push(format!(
                    "{:?} - HP: {:.0}/{:.0}",
                    unit_type, current_hp, max_hp
                ));
            } else {
                lines.push(format!("{:?} x{}", unit_type, count));
            }
        }

        // Show selected buildings
        for (building_type, production, construction, age_research) in selected_buildings.iter() {
            let mut line = format!("{:?}", building_type);

            if let Some(construction) = construction {
                line.push_str(&format!(
                    " (Building: {:.0}%)",
                    construction.progress_percent()
                ));
            } else if let Some(research) = age_research {
                line.push_str(&format!(
                    " - Advancing to {} ({:.0}%)",
                    research.target_age.name(),
                    research.progress_percent()
                ));
            } else if let Some(production) = production {
                if !production.queue.is_empty() {
                    let current = production.queue[0];
                    line.push_str(&format!(
                        " - Training {:?} ({} in queue)",
                        current,
                        production.queue.len()
                    ));
                } else {
                    line.push_str(" - Ready");
                }
            }

            lines.push(line);

            // Show age advancement hint for Town Center
            if *building_type == BuildingType::TownCenter
                && construction.is_none()
                && age_research.is_none()
            {
                if let Some((food_cost, gold_cost)) = current_age.advance_cost() {
                    lines.push(format!(
                        "  [U] Advance Age ({:.0} Food, {:.0} Gold)",
                        food_cost, gold_cost
                    ));
                }
            }
        }

        if lines.is_empty() {
            **text = String::new();
        } else {
            **text = lines.join("\n");
        }
    }
}
