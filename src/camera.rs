use bevy::anti_alias::fxaa::Fxaa;
use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowMode};

pub const VIEWPORT_METERS: f32 = 20.0;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera)
            .add_systems(Update, (follow_camera_targets, handle_fullscreen_keys));
    }
}

#[derive(Component)]
pub struct CameraMarker {}

#[derive(Component)]
pub struct CameraTargetMarker;

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Msaa::Sample8,
        Fxaa::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMax {
                max_width: VIEWPORT_METERS / 2.0,
                max_height: VIEWPORT_METERS / 2.0,
            },
            scale: 1.0,
            ..OrthographicProjection::default_2d()
        }),
        Camera {
            clear_color: ClearColorConfig::Custom(Color::WHITE),
            ..default()
        },
        CameraMarker {},
    ));
}

fn handle_fullscreen_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };

    if keys.just_pressed(KeyCode::F11) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
            _ => WindowMode::Windowed,
        };
    } else if keys.just_pressed(KeyCode::Escape) && window.mode != WindowMode::Windowed {
        window.mode = WindowMode::Windowed;
    }
}

fn follow_camera_targets(
    time: Res<Time>,
    targets: Query<&Transform, (With<CameraTargetMarker>, Without<CameraMarker>)>,
    mut camera: Query<&mut Transform, With<CameraMarker>>,
) {
    let Ok(mut camera_transform) = camera.single_mut() else {
        return;
    };

    let mut sum = Vec2::ZERO;
    let mut count = 0.0;
    for target in &targets {
        sum += target.translation.truncate();
        count += 1.0;
    }

    if count == 0.0 {
        return;
    }

    let goal = sum / count;
    let current = camera_transform.translation.truncate();
    let blend = 1.0 - (-0.8 * time.delta_secs()).exp();
    let next = current.lerp(goal, blend);

    camera_transform.translation.x = next.x;
    camera_transform.translation.y = next.y;
}
