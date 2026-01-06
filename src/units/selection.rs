//! Unit selection system - click to select units

use bevy::prelude::*;
use bevy::sprite::MeshMaterial2d;

use super::components::{Owner, Selected, Unit, UnitType};
use crate::input::CursorWorldPos;

/// Selection ring visual marker (reserved for future use)
#[derive(Component)]
#[allow(dead_code)]
pub struct SelectionRing;

/// Handles clicking to select/deselect units
pub fn select_units(
    mut commands: Commands,
    mouse_button: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    cursor_world: Res<CursorWorldPos>,
    units_query: Query<(Entity, &Transform, &UnitType, &Owner), With<Unit>>,
    selected_query: Query<Entity, With<Selected>>,
) {
    // Only process left clicks
    if !mouse_button.just_pressed(MouseButton::Left) {
        return;
    }

    let Some(click_pos) = cursor_world.pos else {
        return;
    };

    // Check if we clicked on a unit
    let mut clicked_unit: Option<Entity> = None;

    for (entity, transform, unit_type, owner) in units_query.iter() {
        // Only allow selecting player units
        if *owner != Owner::Player {
            continue;
        }

        let unit_pos = transform.translation.truncate();
        let unit_size = unit_type.size();

        // Simple circle collision check
        let distance = click_pos.distance(unit_pos);
        if distance < unit_size / 2.0 + 5.0 {
            // Add small buffer for easier clicking
            clicked_unit = Some(entity);
            break;
        }
    }

    // Check if shift is held (for multi-select)
    let shift_held = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);

    if let Some(entity) = clicked_unit {
        // Clicked on a unit
        if shift_held {
            // Toggle selection
            if selected_query.contains(entity) {
                commands.entity(entity).remove::<Selected>();
                info!("Deselected unit");
            } else {
                commands.entity(entity).insert(Selected);
                info!("Added unit to selection");
            }
        } else {
            // Clear previous selection and select this unit
            for selected_entity in selected_query.iter() {
                commands.entity(selected_entity).remove::<Selected>();
            }
            commands.entity(entity).insert(Selected);
            info!("Selected unit");
        }
    } else if !shift_held {
        // Clicked on empty space without shift - clear selection
        let count = selected_query.iter().count();
        for selected_entity in selected_query.iter() {
            commands.entity(selected_entity).remove::<Selected>();
        }
        if count > 0 {
            info!("Cleared selection ({} units)", count);
        }
    }
}

/// Updates the visual appearance of selected units (changes material color)
pub fn update_selection_visuals(
    mut materials: ResMut<Assets<ColorMaterial>>,
    units_query: Query<(&MeshMaterial2d<ColorMaterial>, &UnitType, Has<Selected>), With<Unit>>,
) {
    for (material_handle, unit_type, is_selected) in units_query.iter() {
        if let Some(material) = materials.get_mut(material_handle) {
            if is_selected {
                // Brighten selected units
                let base = unit_type.color().to_srgba();
                material.color = Color::srgb(
                    (base.red * 1.5).min(1.0),
                    (base.green * 1.5).min(1.0),
                    (base.blue * 1.5).min(1.0),
                );
            } else {
                // Reset to normal color
                material.color = unit_type.color();
            }
        }
    }
}
