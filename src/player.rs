use bevy::prelude::*;

use crate::simulation::SimulationVelocity;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, update_velocity);
    }
}

fn update_velocity(mut query: Query<(&mut SimulationVelocity, &PlayerIntent)>) {
    for (mut velocity, intent) in &mut query {
        velocity.x = intent.move_axis.x * 1.0;
        velocity.y = intent.move_axis.y * 1.0;
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct ActionInput {
    pub pressed: bool,
    pub just_pressed: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct PlayerIntent {
    /// Analog or digital movement direction (-1.0..=1.0)
    pub move_axis: Vec2,
    pub facing: Vec2,
    /// Space or gamepad south (A / cross)
    pub action: ActionInput,
}

impl Default for PlayerIntent {
    fn default() -> Self {
        Self {
            move_axis: Vec2::ZERO,
            facing: Vec2::X,
            action: ActionInput::default(),
        }
    }
}

#[derive(Component, Default)]
#[require(PlayerIntent, SimulationVelocity)]
pub struct PlayerMarker;
