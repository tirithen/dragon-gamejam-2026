use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

use crate::player::{PlayerIntent, PlayerMarker};
use crate::simulation::{SimulationPosition, SimulationVelocity};

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_systems(Startup, spawn_debug_hud)
            .add_systems(
                Update,
                (update_debug_hud, draw_position_gizmos, draw_player_gizmos).chain(),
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
    player: Query<(&SimulationPosition, &SimulationVelocity, &PlayerIntent), With<PlayerMarker>>,
) {
    let Ok(mut text) = hud_text.single_mut() else {
        return;
    };

    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);

    let Ok((pos, vel, intent)) = player.single() else {
        **text = format!("FPS: {fps:.0}\n[F3] No player spawned");
        return;
    };

    **text = format!(
        "FPS: {fps:.0}\n\
         Pos:    ({:.2}, {:.2})\n\
         Vel:    ({:.2}, {:.2}) |{:.2}|\n\
         Intent: ({:.2}, {:.2})\n\
         Facing: ({:.2}, {:.2})\n\
         Action: pressed={} just={}",
        pos.x,
        pos.y,
        vel.x,
        vel.y,
        vel.length(),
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
    entities: Query<(&Transform, &PlayerIntent), With<PlayerMarker>>,
) {
    for (transform, intent) in entities {
        let origin = transform.translation.truncate();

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
    entities: Query<(&Transform, Option<&SimulationVelocity>)>,
) {
    for (transform, velocity) in entities {
        let origin = transform.translation.truncate();

        gizmos.circle_2d(origin, 0.02, Color::srgb(0.7, 0.1, 0.1));

        if let Some(velocity) = velocity
            && velocity.length_squared() > 0.001
        {
            gizmos.arrow_2d(
                origin,
                origin + velocity.0 * 0.35,
                Color::srgb(0.2, 0.85, 1.0),
            );
        }
    }
}
