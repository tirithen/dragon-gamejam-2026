use bevy::prelude::*;

use crate::{
    collision::{CircleCollider, CollisionLayer},
    entity::spawn_sprited_entity,
    sprite::LoadedSprites,
};

pub struct TreePlugin;

impl Plugin for TreePlugin {
    fn build(&self, app: &mut App) {
        // app.add_systems(FixedUpdate, sync_flame_emitter);
    }
}

#[derive(Component)]
pub struct TreeMarker;

pub fn spawn_tree<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
) -> EntityCommands<'a> {
    spawn_sprited_entity(
        commands,
        sprites,
        "tree",
        (
            TreeMarker,
            CircleCollider::static_body(Vec2::default(), 1.5, CollisionLayer::Tree),
        ),
    )
}
