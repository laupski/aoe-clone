//! Combat system - units can attack and take damage

use bevy::prelude::*;

use crate::input::CursorWorldPos;
use crate::map::{TilePos, WalkabilityMap};

use super::components::{Health, Owner, Selected, Unit, UnitType};
use super::movement::MovePath;

/// Component for units that are attacking a target
#[derive(Component)]
pub struct AttackTarget {
    pub target: Entity,
    pub attack_range: f32,
    pub attack_damage: f32,
    pub attack_cooldown: f32,
    pub cooldown_timer: f32,
}

impl AttackTarget {
    pub fn new(target: Entity, unit_type: UnitType) -> Self {
        let (range, damage, cooldown) = get_combat_stats(unit_type);
        Self {
            target,
            attack_range: range,
            attack_damage: damage,
            attack_cooldown: cooldown,
            cooldown_timer: 0.0,
        }
    }
}

/// Get combat stats for a unit type (range, damage, cooldown)
fn get_combat_stats(unit_type: UnitType) -> (f32, f32, f32) {
    match unit_type {
        UnitType::Villager => (20.0, 3.0, 2.0),       // Weak fighter
        UnitType::Spearman => (25.0, 8.0, 1.5),       // Melee
        UnitType::Archer => (100.0, 6.0, 2.0),        // Ranged
        UnitType::Scout => (20.0, 4.0, 1.8),          // Fast but weak
        UnitType::HeavyInfantry => (25.0, 12.0, 2.0), // Slow but strong
    }
}

/// Handle right-click on enemy units to attack
pub fn start_attack(
    mut commands: Commands,
    mouse_button: Res<ButtonInput<MouseButton>>,
    cursor_world: Res<CursorWorldPos>,
    walkability_map: Option<Res<WalkabilityMap>>,
    selected_units: Query<(Entity, &Transform, &UnitType, &Owner), (With<Unit>, With<Selected>)>,
    enemy_units: Query<(Entity, &Transform, &Owner), With<Unit>>,
) {
    if !mouse_button.just_pressed(MouseButton::Right) {
        return;
    }

    let Some(click_pos) = cursor_world.pos else {
        return;
    };

    // Check if we clicked on an enemy unit
    let mut clicked_enemy: Option<(Entity, Vec2)> = None;

    for (entity, transform, owner) in enemy_units.iter() {
        if *owner == Owner::Player {
            continue; // Skip own units
        }

        let enemy_pos = transform.translation.truncate();
        let distance = click_pos.distance(enemy_pos);

        if distance < 20.0 {
            clicked_enemy = Some((entity, enemy_pos));
            break;
        }
    }

    let Some((enemy_entity, enemy_pos)) = clicked_enemy else {
        return;
    };

    // Send selected units to attack
    let mut count = 0;
    for (entity, transform, unit_type, owner) in selected_units.iter() {
        if *owner != Owner::Player {
            continue;
        }

        let current_pos = transform.translation.truncate();
        let start_tile = TilePos::from_world(current_pos);
        let target_tile = TilePos::from_world(enemy_pos);

        // Create path to enemy
        if let Some(ref map) = walkability_map {
            if let Some(path) = map.find_path(start_tile, target_tile) {
                let waypoints: Vec<Vec2> = path.iter().map(|t| t.to_world()).collect();

                commands
                    .entity(entity)
                    .insert(MovePath {
                        waypoints,
                        current_index: 1,
                    })
                    .insert(AttackTarget::new(enemy_entity, *unit_type));
                count += 1;
            }
        }
    }

    if count > 0 {
        info!("Attacking with {} unit(s)", count);
    }
}

/// Process attacks - deal damage when in range
pub fn process_attacks(
    mut commands: Commands,
    time: Res<Time>,
    mut attackers: Query<(Entity, &Transform, &mut AttackTarget, Option<&MovePath>), With<Unit>>,
    mut targets: Query<(Entity, &Transform, &mut Health, &Owner), With<Unit>>,
) {
    for (attacker_entity, attacker_transform, mut attack, move_path) in attackers.iter_mut() {
        // Update cooldown
        if attack.cooldown_timer > 0.0 {
            attack.cooldown_timer -= time.delta_secs();
        }

        // Check if target still exists
        let Ok((target_entity, target_transform, mut target_health, _)) =
            targets.get_mut(attack.target)
        else {
            // Target is dead, stop attacking
            commands.entity(attacker_entity).remove::<AttackTarget>();
            continue;
        };

        let attacker_pos = attacker_transform.translation.truncate();
        let target_pos = target_transform.translation.truncate();
        let distance = attacker_pos.distance(target_pos);

        // Check if in range
        if distance <= attack.attack_range {
            // Stop moving when in range
            if move_path.is_some() {
                commands.entity(attacker_entity).remove::<MovePath>();
            }

            // Attack if cooldown is ready
            if attack.cooldown_timer <= 0.0 {
                target_health.current -= attack.attack_damage;
                attack.cooldown_timer = attack.attack_cooldown;

                info!(
                    "Hit for {:.0} damage! Target HP: {:.0}/{:.0}",
                    attack.attack_damage, target_health.current, target_health.max
                );

                // Check if target is dead
                if target_health.current <= 0.0 {
                    info!("Enemy destroyed!");
                    commands.entity(target_entity).try_despawn();
                    commands.entity(attacker_entity).remove::<AttackTarget>();
                }
            }
        }
    }
}

/// Auto-attack nearby enemies (for military units)
pub fn auto_attack(
    mut commands: Commands,
    units: Query<(Entity, &Transform, &UnitType, &Owner), (With<Unit>, Without<AttackTarget>)>,
    enemies: Query<(Entity, &Transform, &Owner), With<Unit>>,
) {
    const AUTO_ATTACK_RANGE: f32 = 80.0;

    for (unit_entity, unit_transform, unit_type, unit_owner) in units.iter() {
        // Villagers don't auto-attack
        if *unit_type == UnitType::Villager {
            continue;
        }

        let unit_pos = unit_transform.translation.truncate();

        // Find nearest enemy
        let mut nearest_enemy: Option<(Entity, f32)> = None;

        for (enemy_entity, enemy_transform, enemy_owner) in enemies.iter() {
            if unit_owner == enemy_owner {
                continue; // Same team
            }

            let enemy_pos = enemy_transform.translation.truncate();
            let distance = unit_pos.distance(enemy_pos);

            if distance < AUTO_ATTACK_RANGE {
                if nearest_enemy.is_none() || distance < nearest_enemy.unwrap().1 {
                    nearest_enemy = Some((enemy_entity, distance));
                }
            }
        }

        if let Some((enemy_entity, _)) = nearest_enemy {
            commands
                .entity(unit_entity)
                .insert(AttackTarget::new(enemy_entity, *unit_type));
        }
    }
}
