use bevy::prelude::*;

use crate::{
    bounce::Bounce,
    entity::spawn_sprited_entity,
    fire::{FireSet, FlameEmitter},
    player::PlayerIntent,
    simulation::Velocity,
    sprite::LoadedSprites,
    state::AppState,
};

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum DragonSet {
    Sync,
}

pub struct DragonPlugin;

impl Plugin for DragonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            sync_flame_emitter
                .run_if(in_state(AppState::InGame))
                .in_set(DragonSet::Sync)
                .before(FireSet::Emit),
        );
    }
}

#[derive(Component)]
#[require(Velocity, Bounce)]
struct DragonMarker;

pub fn spawn_dragon<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
) -> EntityCommands<'a> {
    spawn_sprited_entity(
        commands,
        sprites,
        "dragon",
        false,
        (
            DragonMarker,
            FlameEmitter {
                velocity: Vec2::new(2.0, 0.0),
                velocity_spread: Vec2::new(0.25, 0.35),
                altitude_velocity: 0.0,
                altitude_spread: 0.12,
                lifetime_min: 0.6,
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
    mut query: Query<(&mut FlameEmitter, &PlayerIntent, &Sprite), With<DragonMarker>>,
) {
    for (mut emitter, intent, sprite) in &mut query {
        emitter.active = intent.action.pressed;

        let dir_x = if sprite.flip_x { -1.0 } else { 1.0 };
        let speed_x = emitter.velocity.x.abs();
        emitter.velocity.x = speed_x * dir_x;

        if let Some(size) = sprite.custom_size {
            emitter.offset = Vec2::new(size.x * 0.40 * dir_x, 0.0);
            emitter.altitude_offset = size.y * 0.79;
        }
    }
}
