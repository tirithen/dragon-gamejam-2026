use bevy::prelude::*;

use crate::player::{ActionInput, PlayerIntent, PlayerMarker};
use crate::state::PlayState;

const STICK_DEADZONE: f32 = 0.18;

pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            RunFixedMainLoop,
            gather_intent
                .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop)
                .run_if(in_state(PlayState::Playing)),
        )
        .add_systems(
            FixedLast,
            clear_consumed_intent.run_if(in_state(PlayState::Playing)),
        )
        .add_systems(OnExit(PlayState::Playing), reset_intent);
    }
}

fn gather_intent(
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    intent: Single<&mut PlayerIntent, With<PlayerMarker>>,
) {
    let mut intent = intent.into_inner();

    let keyboard_x = (keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight)) as i8
        - (keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft)) as i8;
    let keyboard_y = (keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp)) as i8
        - (keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown)) as i8;
    let keyboard_axis = Vec2::new(keyboard_x as f32, keyboard_y as f32).normalize_or_zero();

    let pad_axis: Vec2 = gamepads
        .iter()
        .map(|gamepad| {
            let raw = Vec2::new(
                gamepad.get(GamepadAxis::LeftStickX).unwrap_or(0.0),
                gamepad.get(GamepadAxis::LeftStickY).unwrap_or(0.0),
            );
            let len = raw.length();
            if len > STICK_DEADZONE {
                raw.normalize() * ((len - STICK_DEADZONE) / (1.0 - STICK_DEADZONE))
            } else {
                Vec2::ZERO
            }
        })
        .sum();

    let move_axis = (keyboard_axis + pad_axis).clamp_length_max(1.0);
    let facing = move_axis.try_normalize().unwrap_or(intent.facing);

    let pad_pressed = gamepads
        .iter()
        .any(|gamepad| gamepad.pressed(GamepadButton::South));
    let pad_just_pressed = gamepads
        .iter()
        .any(|gamepad| gamepad.just_pressed(GamepadButton::South));

    let next = PlayerIntent {
        move_axis,
        facing,
        action: ActionInput {
            pressed: keys.pressed(KeyCode::Space) || pad_pressed,
            just_pressed: intent.action.just_pressed
                || keys.just_pressed(KeyCode::Space)
                || pad_just_pressed,
        },
    };

    intent.set_if_neq(next);
}

fn clear_consumed_intent(intent: Single<&mut PlayerIntent, With<PlayerMarker>>) {
    let mut intent = intent.into_inner();
    if intent.action.just_pressed {
        intent.action.just_pressed = false;
    }
}

fn reset_intent(mut intents: Query<&mut PlayerIntent, With<PlayerMarker>>) {
    for mut intent in &mut intents {
        let facing = intent.facing;
        *intent = PlayerIntent {
            facing,
            ..default()
        };
    }
}
