use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

use crate::camera::{CameraMarker, VIEWPORT_METERS};
use crate::collision::CircleCollider;
use crate::player::{PlayerIntent, PlayerMarker};
use crate::simulation::{Altitude, Position, Velocity};

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_systems(Startup, spawn_debug_hud)
            .add_systems(
                Update,
                (
                    update_debug_hud,
                    draw_position_gizmos,
                    draw_collider_gizmos,
                    draw_player_gizmos,
                )
                    .chain(),
            );
    }
}

fn spawn_debug_hud(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                left: Val::Px(10.0),
                padding: UiRect::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.65)),
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Debug"),
                TextFont::from_font_size(15.0),
                TextColor(Color::srgb(0.9, 0.95, 0.9)),
            ));
        });
}

fn update_debug_hud(
    diagnostics: Res<DiagnosticsStore>,
    mut hud_text: Query<&mut Text>,
    player: Query<(&Position, &Altitude, &Velocity, &PlayerIntent), With<PlayerMarker>>,
) {
    let Ok(mut text) = hud_text.single_mut() else {
        return;
    };

    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);

    let Ok((pos, alt, vel, intent)) = player.single() else {
        **text = format!("FPS: {fps:.0}\n[F3] No player spawned");
        return;
    };

    **text = format!(
        "FPS: {fps:.0}\n\
         Pos:    ({:.2}, {:.2}) alt={:.2}\n\
         Vel:    ({:.2}, {:.2}) |{:.2}| v_alt={:.2}\n\
         Intent: ({:.2}, {:.2})\n\
         Facing: ({:.2}, {:.2})\n\
         Action: pressed={} just={}",
        pos.x,
        pos.y,
        **alt,
        vel.ground.x,
        vel.ground.y,
        vel.ground.length(),
        vel.altitude,
        intent.move_axis.x,
        intent.move_axis.y,
        intent.facing.x,
        intent.facing.y,
        intent.action.pressed,
        intent.action.just_pressed,
    );
}

fn draw_player_gizmos(
    mut gizmos: Gizmos,
    entities: Query<(&Position, &PlayerIntent), With<PlayerMarker>>,
) {
    for (position, intent) in &entities {
        let origin = **position;

        if intent.move_axis.length_squared() > 0.001 {
            gizmos.arrow_2d(
                origin,
                origin + intent.move_axis * 1.5,
                Color::srgb(0.2, 0.9, 0.3),
            );
        }
    }
}

fn draw_position_gizmos(
    mut gizmos: Gizmos,
    camera: Query<&Transform, With<CameraMarker>>,
    entities: Query<(&Position, &Altitude, Option<&Velocity>)>,
) {
    let cam_pos = camera
        .single()
        .map(|tf| tf.translation.truncate())
        .unwrap_or(Vec2::ZERO);
    let max_dist_sq = (VIEWPORT_METERS * 0.85).powi(2);

    for (position, altitude, velocity) in &entities {
        let origin = **position;
        if origin.distance_squared(cam_pos) > max_dist_sq {
            continue;
        }

        gizmos.circle_2d(origin, 0.02, Color::srgb(0.7, 0.1, 0.1));

        if **altitude > 0.005 {
            let lifted = origin + Vec2::Y * **altitude;
            gizmos.line_2d(origin, lifted, Color::srgba(0.9, 0.5, 0.1, 0.6));
            gizmos.circle_2d(lifted, 0.02, Color::srgb(0.95, 0.55, 0.1));
        }

        if let Some(velocity) = velocity
            && velocity.ground.length_squared() > 0.001
        {
            gizmos.arrow_2d(
                origin,
                origin + velocity.ground * 0.35,
                Color::srgb(0.2, 0.85, 1.0),
            );
        }
    }
}

fn draw_collider_gizmos(
    mut gizmos: Gizmos,
    camera: Query<&Transform, With<CameraMarker>>,
    colliders: Query<(&Position, &Altitude, &CircleCollider)>,
) {
    let cam_pos = camera
        .single()
        .map(|tf| tf.translation.truncate())
        .unwrap_or(Vec2::ZERO);
    let max_dist_sq = (VIEWPORT_METERS * 0.85).powi(2);

    for (position, altitude, collider) in &colliders {
        if collider.radius <= 0.0 {
            continue;
        }

        let ground = **position + collider.offset;
        if ground.distance_squared(cam_pos) > max_dist_sq {
            continue;
        }

        let (alt_min, alt_max) = collider.altitude_range(**altitude);

        gizmos.circle_2d(ground, collider.radius, Color::srgba(0.2, 0.4, 0.9, 0.35));

        let bottom = ground + Vec2::Y * alt_min;
        let top = ground + Vec2::Y * alt_max;
        gizmos.circle_2d(bottom, collider.radius, Color::srgba(0.95, 0.65, 0.1, 0.7));
        if alt_max > alt_min + 0.005 {
            gizmos.circle_2d(top, collider.radius, Color::srgba(0.95, 0.3, 0.1, 0.7));
            gizmos.line_2d(
                bottom - Vec2::X * collider.radius,
                top - Vec2::X * collider.radius,
                Color::srgba(0.95, 0.5, 0.1, 0.5),
            );
            gizmos.line_2d(
                bottom + Vec2::X * collider.radius,
                top + Vec2::X * collider.radius,
                Color::srgba(0.95, 0.5, 0.1, 0.5),
            );
        }
    }
}
