use bevy::{prelude::*, sprite::Anchor};

use crate::simulation::SimulationVelocity;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, update_velocity);
        app.add_systems(FixedUpdate, flip_player_sprite);
    }
}

fn update_velocity(mut query: Query<(&mut SimulationVelocity, &PlayerIntent)>) {
    for (mut velocity, intent) in &mut query {
        velocity.x = intent.move_axis.x * 1.0;
        velocity.y = intent.move_axis.y * 1.0;
    }
}

fn flip_player_sprite(
    query: Query<
        (&SimulationVelocity, &mut Sprite, &mut Anchor),
        (With<PlayerMarker>, Changed<PlayerIntent>),
    >,
) {
    for (velocity, mut sprite, mut anchor) in query {
        if velocity.x.abs() > 0.01 {
            let should_flip = velocity.x < 0.0;
            if sprite.flip_x != should_flip {
                sprite.flip_x = should_flip;
                anchor.0.x = -anchor.0.x;
            }
        }
    }
}

#[derive(Default, Debug, Clone, Copy)]
pub struct ActionInput {
    pub pressed: bool,
    pub just_pressed: bool,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct PlayerIntent {
    pub move_axis: Vec2,
    pub facing: Vec2,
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
