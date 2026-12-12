use bevy::prelude::*;

use crate::simulation::{Altitude, SimulationSet, Velocity};

const BASE_HOP_DURATION: f32 = 0.22;
const REFERENCE_HEIGHT: f32 = 0.25;
const REFERENCE_SPEED: f32 = 2.5;
const ARC_HEIGHT_FACTOR: f32 = 0.4;

#[derive(Component, Default, Debug, Clone, Copy)]
pub struct Bounce {
    phase: f32,
    duration: f32,
    arc_height: f32,
    takeoff_velocity: Vec2,
    last_height: f32,
}

pub struct BouncePlugin;

impl Plugin for BouncePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedPostUpdate, step_bounce.in_set(SimulationSet::Bounce));
    }
}

fn step_bounce(
    time: Res<Time>,
    mut query: Query<(&mut Velocity, &mut Bounce, &Sprite, &mut Altitude)>,
) {
    let delta_time = time.delta_secs();

    for (mut velocity, mut bounce, sprite, mut altitude) in &mut query {
        let Some(size) = sprite.custom_size else {
            continue;
        };

        if bounce.phase > 0.0 {
            bounce.phase += delta_time / bounce.duration;
            if bounce.phase >= 1.0 {
                bounce.phase = 0.0;
            } else {
                velocity.ground = bounce.takeoff_velocity;
            }
        }

        if bounce.phase == 0.0 {
            let speed = velocity.ground.length();
            if speed > 0.01 {
                bounce.takeoff_velocity = velocity.ground;
                let size_ratio = (size.y / REFERENCE_HEIGHT).max(0.1);
                let speed_ratio = (speed / REFERENCE_SPEED).clamp(0.15, 1.5);

                bounce.arc_height = size.y * ARC_HEIGHT_FACTOR * speed_ratio;
                bounce.duration =
                    (BASE_HOP_DURATION * size_ratio.sqrt() * speed_ratio.sqrt().max(0.6))
                        .max(delta_time);
                bounce.phase = (delta_time / bounce.duration).min(0.999);
            } else {
                bounce.takeoff_velocity = Vec2::ZERO;
                bounce.arc_height = 0.0;
            }
        }

        let height = 4.0 * bounce.arc_height * bounce.phase * (1.0 - bounce.phase);
        **altitude = (**altitude + height - bounce.last_height).max(0.0);
        bounce.last_height = height;
    }
}
