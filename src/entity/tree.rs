use std::fmt::Display;

use bevy::prelude::*;
use fastrand::Rng;

use crate::{
    collision::{CircleCollider, CollisionLayer},
    entity::spawn_sprited_entity,
    fire::{BurnedOut, Flammable},
    sprite::{LoadedSprites, apply_pixels_per_meter},
    state::PlayState,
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
            (on_tree_burned_out, check_all_trees_burned)
                .chain()
                .run_if(in_state(PlayState::Playing)),
        );
    }
}

#[derive(Component, PartialEq, Eq)]
pub enum TreeMarker {
    Tree1,
    Tree2,
}

impl Display for TreeMarker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Tree1 => "tree1",
                Self::Tree2 => "tree2",
            }
        )
    }
}

pub fn spawn_tree<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
    rng: &mut Rng,
) -> EntityCommands<'a> {
    let marker = if rng.f32() < 0.5 {
        TreeMarker::Tree1
    } else {
        TreeMarker::Tree2
    };
    spawn_sprited_entity(
        commands,
        sprites,
        &marker.to_string(),
        rng.bool(),
        (
            marker,
            Flammable::new(10.0, 20.0, 1.0, 0.2),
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
    mut trees: Query<(&mut Sprite, &TreeMarker), Added<BurnedOut>>,
    sprites: Res<LoadedSprites>,
) {
    for (mut sprite, marker) in &mut trees {
        let new_name = if marker == &TreeMarker::Tree1 {
            "tree1_burnt"
        } else {
            "tree2_burnt"
        };
        sprite.image = sprites.get(new_name).image;
        sprite.custom_size = None;
    }
}

fn check_all_trees_burned(
    all_trees: Query<(), With<TreeMarker>>,
    unburned_trees: Query<(), (With<TreeMarker>, Without<BurnedOut>)>,
    mut next_state: ResMut<NextState<PlayState>>,
) {
    if !all_trees.is_empty() && unburned_trees.is_empty() {
        next_state.set(PlayState::Ended);
    }
}
