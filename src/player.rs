use bevy::{prelude::*, sprite::Anchor};

use crate::{entity::dragon::DragonSet, simulation::Velocity, state::GameState};

const PLAYER_SPEED: f32 = 1.0;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (update_velocity, flip_player_sprite)
                .chain()
                .before(DragonSet::Sync)
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn update_velocity(mut query: Query<(&mut Velocity, &PlayerIntent)>) {
    for (mut velocity, intent) in &mut query {
        let target = intent.move_axis * PLAYER_SPEED;
        if velocity.ground != target {
            velocity.ground = target;
        }
    }
}

fn flip_player_sprite(
    mut query: Query<
        (&PlayerIntent, &mut Sprite, &mut Anchor),
        (With<PlayerMarker>, Changed<PlayerIntent>),
    >,
) {
    for (intent, mut sprite, mut anchor) in &mut query {
        if intent.move_axis.x.abs() > 0.01 {
            let should_flip = intent.move_axis.x < 0.0;
            if sprite.flip_x != should_flip {
                sprite.flip_x = should_flip;
                if anchor.0.x != 0.0 {
                    anchor.0.x = -anchor.0.x;
                }
            }
        }
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionInput {
    pub pressed: bool,
    pub just_pressed: bool,
}

#[derive(Component, Debug, Clone, Copy, PartialEq)]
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
