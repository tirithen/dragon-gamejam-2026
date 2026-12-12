use bevy::prelude::*;

use crate::{entity::spawn_sprited_entity, sprite::LoadedSprites};

pub struct DragonPlugin {}

impl Plugin for DragonPlugin {
    fn build(&self, app: &mut App) {
        // app.add_systems(schedule, systems);
    }
}

#[derive(Component)]
struct DragonMarker {}

pub fn spawn_dragon<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
) -> EntityCommands<'a> {
    spawn_sprited_entity(commands, sprites, "dragon", DragonMarker {})
}
