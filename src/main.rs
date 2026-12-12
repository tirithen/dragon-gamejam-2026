use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;

use crate::{
    camera::{CameraPlugin, CameraTargetMarker},
    input::PlayerInputPlugin,
    interpolation::InterpolationPlugin,
    player::{PlayerIntent, PlayerMarker, PlayerPlugin},
    simulation::{SimulationPlugin, SimulationPosition},
    sprite::{LoadedSprites, SpritePlugin},
};

mod camera;
#[cfg(feature = "dev")]
mod debug;
mod input;
mod interpolation;
mod player;
mod simulation;
mod sprite;
mod state;

fn main() {
    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                // Wasm builds will check for meta files (that don't exist) if this isn't set.
                // This causes errors and even panics in web builds on itch.
                // See https://github.com/bevyengine/bevy_github_ci_template/issues/48.
                meta_check: AssetMetaCheck::Never,
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins((
        CameraPlugin {},
        PlayerInputPlugin {},
        PlayerPlugin {},
        SimulationPlugin {},
        InterpolationPlugin::new(30.0),
        SpritePlugin::new([
            "bucket", "dragon", "drop", "fire", "human", "smoke", "stone", "tree",
        ]),
    ))
    .add_systems(Startup, setup_scene)
    .add_systems(Update, apply_player_input);

    #[cfg(feature = "dev")]
    app.add_plugins(debug::DebugPlugin);

    app.run();
}

fn setup_scene(mut commands: Commands, sprites: Res<LoadedSprites>) {
    spawn_dragon(&mut commands, &sprites).insert((
        PlayerMarker {},
        PlayerIntent::default(),
        CameraTargetMarker {},
    ));
    spawn_stone(&mut commands, &sprites).insert(SimulationPosition::from_xy(4.0, 2.0));
}

fn apply_player_input() {}

#[derive(Component)]
struct DragonMarker {}

#[derive(Component)]
struct StoneMarker {}

/*
#[derive(Component)]
struct HumanMarker {}

#[derive(Component)]
struct FireMarker {}

#[derive(Component)]
struct SmokeMarker {}

#[derive(Component)]
struct TreeMarker {}

#[derive(Component)]
struct DropMarker {}

#[derive(Component)]
struct BucketMarker {}
*/

fn spawn_sprited_entity<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
    name: &str,
    extra: impl Bundle,
) -> EntityCommands<'a> {
    commands.spawn((
        Sprite::from(sprites.get(name)),
        Transform::default(),
        SimulationPosition::default(),
        extra,
    ))
}

fn spawn_dragon<'a>(
    commands: &'a mut Commands,
    sprites: &Res<LoadedSprites>,
) -> EntityCommands<'a> {
    spawn_sprited_entity(commands, sprites, "dragon", DragonMarker {})
}

fn spawn_stone<'a>(commands: &'a mut Commands, sprites: &Res<LoadedSprites>) -> EntityCommands<'a> {
    spawn_sprited_entity(commands, sprites, "stone", StoneMarker {})
}
