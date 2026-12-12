use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::simulation::{SimulationVelocity, integrate_velocity};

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
    base_anchor_y: Option<f32>,
}

impl Bounce {
    pub fn current_height(&self) -> f32 {
        if self.phase <= 0.0 || self.phase >= 1.0 {
            0.0
        } else {
            4.0 * self.arc_height * self.phase * (1.0 - self.phase)
        }
    }
}

pub struct BouncePlugin;

impl Plugin for BouncePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedPostUpdate, step_bounce.before(integrate_velocity));
    }
}

fn step_bounce(
    time: Res<Time>,
    mut query: Query<(&mut SimulationVelocity, &mut Bounce, &Sprite, &mut Anchor)>,
) {
    let delta_time = time.delta_secs();

    for (mut velocity, mut bounce, sprite, mut anchor) in &mut query {
        let base_y = *bounce.base_anchor_y.get_or_insert(anchor.0.y);
        let Some(size) = sprite.custom_size else {
            continue;
        };

        if bounce.phase > 0.0 {
            bounce.phase += delta_time / bounce.duration;
            if bounce.phase >= 1.0 {
                bounce.phase = 0.0;
            } else {
                velocity.0 = bounce.takeoff_velocity;
            }
        }

        if bounce.phase == 0.0 {
            let speed = velocity.length();
            if speed > 0.01 {
                bounce.takeoff_velocity = velocity.0;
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
        anchor.0.y = base_y - (height / size.y);
    }
}
