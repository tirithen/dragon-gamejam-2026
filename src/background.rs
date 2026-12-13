use bevy::prelude::*;

use crate::camera::VIEWPORT_METERS;
use crate::sprite::{LoadedSprites, TileRepeat, apply_pixels_per_meter};
use crate::state::AppState;

#[derive(Component)]
pub struct BackgroundGround;

pub struct BackgroundPlugin;

impl Plugin for BackgroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spawn_tiled_paper)
            .add_systems(
                PostUpdate,
                snap_ground_to_camera
                    .after(apply_pixels_per_meter)
                    .run_if(in_state(AppState::InGame)),
            );
    }
}

fn spawn_tiled_paper(mut commands: Commands, sprites: Res<LoadedSprites>) {
    commands.spawn((
        BackgroundGround,
        DespawnOnExit(AppState::InGame),
        TileRepeat(UVec2::splat((VIEWPORT_METERS * 1.3) as u32)),
        Sprite {
            image: sprites.get("paper").image,
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -10.0),
    ));
}

fn snap_ground_to_camera(
    camera: Single<&Transform, (With<Camera2d>, Without<BackgroundGround>)>,
    ground: Single<(&mut Transform, &Sprite, &TileRepeat), With<BackgroundGround>>,
) {
    let (mut ground_transform, sprite, repeat) = ground.into_inner();
    let Some(total_size) = sprite.custom_size else {
        return;
    };

    let tile_size = total_size / repeat.0.as_vec2();
    let cam_pos = camera.translation.truncate();
    let snapped = (cam_pos / tile_size).floor() * tile_size;

    ground_transform.translation.x = snapped.x;
    ground_transform.translation.y = snapped.y;
}
