use bevy::prelude::*;

use crate::{entity::tree::TreeMarker, simulation::SimulationVelocity, sprite::LoadedSprites};

pub mod dragon;
pub mod tree;

#[derive(Component)]
pub struct RockMarker;

#[derive(Component)]
#[require(SimulationVelocity)]
pub struct HumanMarker;

/*
#[derive(Component)]
struct DropMarker;

#[derive(Component)]
struct FireMarker;

#[derive(Component)]
struct SmokeMarker;

#[derive(Component)]
struct BucketMarker;
*/

fn spawn_sprited_entity<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
    name: &str,
    extra: impl Bundle,
) -> EntityCommands<'a> {
    let handle = sprites.get(name);
    commands.spawn((
        Sprite::from(handle.image),
        handle.anchor,
        Transform::default(),
        extra,
    ))
}

pub fn spawn_rock<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
) -> EntityCommands<'a> {
    spawn_sprited_entity(commands, sprites, "rock", RockMarker)
}

pub fn spawn_tree<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
) -> EntityCommands<'a> {
    spawn_sprited_entity(commands, sprites, "tree", TreeMarker)
}

pub fn spawn_human<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
) -> EntityCommands<'a> {
    spawn_sprited_entity(commands, sprites, "human", HumanMarker)
}
