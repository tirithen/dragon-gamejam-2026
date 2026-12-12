use bevy::prelude::*;

use crate::{
    bounce::Bounce, entity::spawn_sprited_entity, fire::FlameEmitter, player::PlayerIntent,
    sprite::LoadedSprites,
};

pub struct DragonPlugin;

impl Plugin for DragonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, sync_flame_emitter);
    }
}

#[derive(Component)]
struct DragonMarker;

#[derive(Component)]
struct DragonMouthMarker;

pub fn spawn_dragon<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
) -> EntityCommands<'a> {
    spawn_sprited_entity(
        commands,
        sprites,
        "dragon",
        (
            DragonMarker,
            FlameEmitter {
                velocity: Vec2::new(2.0, 0.0),
                lifetime_min: 1.0,
                lifetime_max: 2.0,
                drag: 0.6,
                rate_per_sec: 25.0,
                active: false,
                ..default()
            },
        ),
    )
}

fn sync_flame_emitter(
    mut query: Query<
        (&mut FlameEmitter, &PlayerIntent, &Sprite, Option<&Bounce>),
        With<DragonMarker>,
    >,
) {
    for (mut emitter, intent, sprite, bounce) in &mut query {
        emitter.active = intent.action.pressed;

        let dir_x = if sprite.flip_x { -1.0 } else { 1.0 };
        let speed_x = emitter.velocity.x.abs();
        emitter.velocity.x = speed_x * dir_x;

        if let Some(size) = sprite.custom_size {
            let hop_y = bounce.map_or(0.0, |b| b.current_height());
            emitter.offset = Vec2::new(size.x * 0.35 * dir_x, size.y * 0.77 + hop_y);
        }
    }
}
