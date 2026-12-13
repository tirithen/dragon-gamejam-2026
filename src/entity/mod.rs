use bevy::prelude::*;
use fastrand::Rng;

use crate::{bounce::Bounce, simulation::Velocity, sprite::LoadedSprites};

pub mod dragon;
pub mod tree;

#[derive(Component)]
pub struct RockMarker;

#[derive(Component)]
pub struct BranchMarker;

#[derive(Component)]
#[require(Velocity, Bounce)]
pub struct HumanMarker;

fn spawn_sprited_entity<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
    name: &str,
    flip_x: bool,
    extra: impl Bundle,
) -> EntityCommands<'a> {
    let handle = sprites.get(name);
    commands.spawn((
        Sprite {
            image: handle.image,
            flip_x,
            ..default()
        },
        if flip_x {
            let mut anchor = handle.anchor.clone();
            anchor.x = -anchor.x;
            anchor
        } else {
            handle.anchor
        },
        Transform::default(),
        extra,
    ))
}

pub fn spawn_rock<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
    rng: &'a mut Rng,
) -> EntityCommands<'a> {
    let name = if rng.f32() < 0.5 { "rock1" } else { "rock2" };
    spawn_sprited_entity(commands, sprites, name, rng.bool(), RockMarker)
}

pub fn spawn_branch<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
    rng: &'a mut Rng,
) -> EntityCommands<'a> {
    let name = if rng.f32() < 0.5 {
        "branch1"
    } else {
        "branch2"
    };
    spawn_sprited_entity(commands, sprites, name, rng.bool(), BranchMarker)
}

pub fn spawn_human<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
) -> EntityCommands<'a> {
    spawn_sprited_entity(commands, sprites, "human1", false, HumanMarker)
}
