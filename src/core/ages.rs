//! Age advancement system

use bevy::prelude::*;

use crate::buildings::{Building, BuildingType, UnderConstruction};
use crate::resources::PlayerResources;
use crate::units::Selected;

/// The current age of the player
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Age {
    #[default]
    StoneAge,
    BronzeAge,
}

impl Age {
    pub fn name(&self) -> &'static str {
        match self {
            Age::StoneAge => "Stone Age",
            Age::BronzeAge => "Bronze Age",
        }
    }

    pub fn next(&self) -> Option<Age> {
        match self {
            Age::StoneAge => Some(Age::BronzeAge),
            Age::BronzeAge => None, // Max age
        }
    }

    /// Cost to advance to next age (food, gold)
    pub fn advance_cost(&self) -> Option<(f32, f32)> {
        match self {
            Age::StoneAge => Some((500.0, 500.0)),
            Age::BronzeAge => None, // Already max
        }
    }
}

/// Component for tracking age advancement research
#[derive(Component)]
pub struct AgeResearch {
    pub target_age: Age,
    pub progress: f32,
    pub required: f32,
}

impl AgeResearch {
    pub fn new(target_age: Age) -> Self {
        Self {
            target_age,
            progress: 0.0,
            required: 30.0, // 30 seconds to advance
        }
    }

    pub fn progress_percent(&self) -> f32 {
        (self.progress / self.required * 100.0).min(100.0)
    }

    pub fn is_complete(&self) -> bool {
        self.progress >= self.required
    }
}

/// Handle keyboard input to start age advancement
pub fn start_age_advancement(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    current_age: Res<Age>,
    mut player_resources: ResMut<PlayerResources>,
    selected_buildings: Query<
        (Entity, &BuildingType),
        (
            With<Building>,
            With<Selected>,
            Without<UnderConstruction>,
            Without<AgeResearch>,
        ),
    >,
) {
    // Press U to advance age
    if !keyboard.just_pressed(KeyCode::KeyU) {
        return;
    }

    // Check if there's a next age
    let Some(next_age) = current_age.next() else {
        info!("Already at maximum age!");
        return;
    };

    // Check cost
    let Some((food_cost, gold_cost)) = current_age.advance_cost() else {
        return;
    };

    // Must have Town Center selected
    for (entity, building_type) in selected_buildings.iter() {
        if *building_type != BuildingType::TownCenter {
            continue;
        }

        if !player_resources.can_afford(food_cost, 0.0, gold_cost) {
            info!(
                "Cannot afford age advancement (need {} food, {} gold)",
                food_cost, gold_cost
            );
            return;
        }

        // Deduct resources and start research
        player_resources.spend(food_cost, 0.0, gold_cost);
        commands.entity(entity).insert(AgeResearch::new(next_age));

        info!(
            "Advancing to {}! (Cost: {} food, {} gold)",
            next_age.name(),
            food_cost,
            gold_cost
        );
        return;
    }
}

/// Process age advancement research
pub fn process_age_advancement(
    mut commands: Commands,
    time: Res<Time>,
    mut current_age: ResMut<Age>,
    mut researching: Query<(Entity, &mut AgeResearch), With<Building>>,
) {
    for (entity, mut research) in researching.iter_mut() {
        research.progress += time.delta_secs();

        if research.is_complete() {
            *current_age = research.target_age;
            commands.entity(entity).remove::<AgeResearch>();
            info!("Advanced to {}!", current_age.name());
        }
    }
}
