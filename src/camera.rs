use bevy::camera::ScalingMode;
use bevy::prelude::*;

const VIEWPORT_METERS: f32 = 20.0;

pub struct CameraPlugin {}

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera)
            .add_systems(Update, follow_camera_targets);
    }
}

#[derive(Component)]
pub struct CameraMarker {}

#[derive(Component)]
pub struct CameraTargetMarker {}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMax {
                max_width: VIEWPORT_METERS,
                max_height: VIEWPORT_METERS,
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
    let blend = 1.0 - (-12.0 * time.delta_secs()).exp();
    let next = current.lerp(goal, blend);

    camera_transform.translation.x = next.x;
    camera_transform.translation.y = next.y;
}
