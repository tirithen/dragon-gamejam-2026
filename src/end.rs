use bevy::prelude::*;

use crate::sprite::LoadedSprites;
use crate::state::PlayState;

pub struct EndPlugin;

impl Plugin for EndPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(PlayState::Ended), spawn_end_overlay);
    }
}

#[derive(Component)]
pub struct EndScreenMarker;

fn spawn_end_overlay(mut commands: Commands, sprites: Res<LoadedSprites>) {
    commands
        .spawn((
            EndScreenMarker,
            DespawnOnExit(PlayState::Ended),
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
