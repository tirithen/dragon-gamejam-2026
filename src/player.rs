use bevy::{prelude::*, sprite::Anchor};

use crate::simulation::Velocity;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, (update_velocity, flip_player_sprite));
    }
}

fn update_velocity(mut query: Query<(&mut Velocity, &PlayerIntent)>) {
    for (mut velocity, intent) in &mut query {
        velocity.ground = intent.move_axis * 1.0;
    }
}

fn flip_player_sprite(
    mut query: Query<
        (&Velocity, &mut Sprite, &mut Anchor),
        (With<PlayerMarker>, Changed<PlayerIntent>),
    >,
) {
    for (velocity, mut sprite, mut anchor) in &mut query {
        if velocity.ground.x.abs() > 0.01 {
            let should_flip = velocity.ground.x < 0.0;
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
#[require(PlayerIntent, Velocity)]
pub struct PlayerMarker;
