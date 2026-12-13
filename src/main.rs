use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use fastrand::Rng;

use crate::{
    background::BackgroundPlugin,
    bounce::BouncePlugin,
    camera::{CameraPlugin, CameraTargetMarker},
    collision::CollisionPlugin,
    end::EndPlugin,
    entity::{
        HumanMarker,
        dragon::{DragonPlugin, spawn_dragon},
        spawn_branch, spawn_human, spawn_rock,
        tree::{TreePlugin, spawn_tree},
    },
    fire::FirePlugin,
    input::PlayerInputPlugin,
    interpolation::InterpolationPlugin,
    player::{PlayerIntent, PlayerMarker, PlayerPlugin},
    simulation::{Position, SimulationPlugin, Velocity},
    sprite::{LoadedSprites, SpriteDefinition, SpritePlugin},
    state::GameState,
};

mod background;
mod bounce;
mod camera;
mod collision;
#[cfg(feature = "dev")]
mod debug;
mod end;
mod entity;
mod fire;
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
        CameraPlugin,
        BackgroundPlugin,
        PlayerInputPlugin,
        PlayerPlugin,
        BouncePlugin,
        SimulationPlugin,
        CollisionPlugin,
        FirePlugin,
        DragonPlugin,
        TreePlugin,
        EndPlugin,
        InterpolationPlugin::new(60.0),
        SpritePlugin::new(vec![
            SpriteDefinition::bottom_center("dragon"),
            SpriteDefinition::bottom_center("tree1"),
            SpriteDefinition::bottom_center("tree1_burnt"),
            SpriteDefinition::bottom_center("tree2"),
            SpriteDefinition::bottom_center("tree2_burnt"),
            SpriteDefinition::bottom_center("rock1"),
            SpriteDefinition::bottom_center("rock2"),
            SpriteDefinition::bottom_center("branch1"),
            SpriteDefinition::bottom_center("branch2"),
            SpriteDefinition::bottom_center("human"),
            SpriteDefinition::bottom_center("flame1"),
            SpriteDefinition::bottom_center("flame2"),
            SpriteDefinition::bottom_center("smoke1"),
            SpriteDefinition::bottom_center("smoke2"),
            SpriteDefinition::bottom_center("paper"),
            SpriteDefinition::bottom_center("the_end"),
        ]),
    ))
    .add_systems(Startup, setup_scene)
    .add_systems(
        FixedUpdate,
        human_velocity.run_if(in_state(GameState::Playing)),
    );

    #[cfg(feature = "dev")]
    app.add_plugins(debug::DebugPlugin);

    app.run();
}

fn setup_scene(mut commands: Commands, sprites: Res<LoadedSprites>) {
    spawn_dragon(&mut commands, &sprites).insert((
        PlayerMarker,
        PlayerIntent::default(),
        CameraTargetMarker,
    ));

    let mut rng = Rng::with_seed(12345);
    let min = -3.0;
    let max = 3.0;

    for _ in 0..200 {
        let min = min * 3.0;
        let max = max * 3.0;
        let x = min + rng.f32() * (max - min);
        let y = min + rng.f32() * (max - min);
        spawn_rock(&mut commands, &sprites, &mut rng).insert(Position::from_xy(x, y));
    }

    for _ in 0..100 {
        let min = min * 3.0;
        let max = max * 3.0;
        let x = min + rng.f32() * (max - min);
        let y = min + rng.f32() * (max - min);
        spawn_branch(&mut commands, &sprites, &mut rng).insert(Position::from_xy(x, y));
    }

    for _ in 0..5 {
        let x = min + rng.f32() * (max - min);
        let y = min + rng.f32() * (max - min);
        spawn_tree(&mut commands, &sprites, &mut rng).insert(Position::from_xy(x, y));
    }

    for _ in 0..10 {
        let x = min + rng.f32() * (max - min);
        let y = min + rng.f32() * (max - min);
        spawn_human(&mut commands, &sprites).insert(Position::from_xy(x, y));
    }
}

fn human_velocity(mut query: Query<&mut Velocity, With<HumanMarker>>) {
    for mut velocity in &mut query {
        if velocity.ground.x != 0.7 {
            velocity.ground.x = 0.7;
        }
    }
}
