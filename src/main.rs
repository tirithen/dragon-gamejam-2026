use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;

use crate::{
    background::BackgroundPlugin,
    bounce::BouncePlugin,
    camera::CameraPlugin,
    collision::CollisionPlugin,
    end::EndPlugin,
    entity::{dragon::DragonPlugin, tree::TreePlugin},
    fire::FirePlugin,
    input::PlayerInputPlugin,
    interpolation::InterpolationPlugin,
    player::PlayerPlugin,
    simulation::SimulationPlugin,
    sprite::{SpriteDefinition, SpritePlugin},
    state::StatePlugin,
    worldgen::WorldGenPlugin,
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
mod worldgen;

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
        StatePlugin,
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
        WorldGenPlugin,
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
            SpriteDefinition::bottom_center("flame1"),
            SpriteDefinition::bottom_center("smoke1"),
            SpriteDefinition::bottom_center("smoke2"),
            SpriteDefinition::bottom_center("paper"),
            SpriteDefinition::bottom_center("the_end"),
        ]),
    ));
    // .add_systems(OnEnter(AppState::InGame), setup_scene);

    #[cfg(feature = "dev")]
    app.add_plugins(debug::DebugPlugin);

    app.run();
}
