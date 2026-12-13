use bevy::prelude::*;

use crate::fire::FlameEmitter;
use crate::player::{PlayerIntent, PlayerMarker};
use crate::simulation::Velocity;
use crate::sprite::LoadedSprites;
use crate::state::GameState;

pub struct EndPlugin;

impl Plugin for EndPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Ended), (stop_player, spawn_end_overlay));
    }
}

#[derive(Component)]
pub struct EndScreenMarker;

fn stop_player(
    mut players: Query<
        (&mut Velocity, &mut PlayerIntent, Option<&mut FlameEmitter>),
        With<PlayerMarker>,
    >,
) {
    for (mut velocity, mut intent, emitter) in &mut players {
        velocity.ground = Vec2::ZERO;
        *intent = PlayerIntent::default();
        if let Some(mut emitter) = emitter {
            emitter.active = false;
        }
    }
}

fn spawn_end_overlay(mut commands: Commands, sprites: Res<LoadedSprites>) {
    commands
        .spawn((
            EndScreenMarker,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(100),
        ))
        .with_children(|parent| {
            parent.spawn((
                ImageNode::new(sprites.get("the_end").image),
                Node {
                    width: Val::Percent(65.0),
                    max_height: Val::Percent(85.0),
                    height: Val::Auto,
                    ..default()
                },
            ));
        });
}
