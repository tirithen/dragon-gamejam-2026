use bevy::prelude::*;

use crate::{
    collision::{CircleCollider, CollisionLayer},
    entity::spawn_sprited_entity,
    fire::{BurnedOut, Flammable},
    sprite::{LoadedSprites, apply_pixels_per_meter},
    state::GameState,
};

pub struct TreePlugin;

impl Plugin for TreePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            sync_tree_crown_collider.after(apply_pixels_per_meter),
        )
        .add_systems(
            Update,
            on_tree_burned_out.run_if(in_state(GameState::Playing)),
        );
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
        "tree1",
        (
            TreeMarker,
            Flammable::new(35.0, 20.0, 1.0, 0.2),
            CircleCollider::static_body(Vec2::ZERO, 0.0, 0.0, CollisionLayer::Tree),
        ),
    )
}

fn sync_tree_crown_collider(
    mut trees: Query<(&Sprite, &mut CircleCollider), (With<TreeMarker>, Changed<Sprite>)>,
) {
    for (sprite, mut collider) in &mut trees {
        if collider.radius == 0.0
            && let Some(size) = sprite.custom_size
        {
            collider.altitude_offset = size.y * 0.74;
            collider.radius = size.x * 0.42;
        }
    }
}

fn on_tree_burned_out(
    mut trees: Query<&mut Sprite, (With<TreeMarker>, Added<BurnedOut>)>,
    sprites: Res<LoadedSprites>,
) {
    for mut sprite in &mut trees {
        sprite.image = sprites.get("tree1_burnt").image;
        sprite.custom_size = None;
    }
}
