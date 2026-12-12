use std::time::Duration;

use bevy::prelude::*;

use crate::simulation::{Altitude, Position};

pub const Z_PER_METER: f32 = 0.001;
pub const Z_PER_ALTITUDE: f32 = 0.000005;

#[inline]
pub fn project_2_5d(position: Vec2, altitude: f32) -> Vec3 {
    Vec3::new(
        position.x,
        position.y + altitude,
        -position.y * Z_PER_METER + altitude * Z_PER_ALTITUDE,
    )
}

pub struct InterpolationPlugin {
    simulation_hz: f64,
}

impl InterpolationPlugin {
    pub fn new(simulation_hz: f64) -> Self {
        Self { simulation_hz }
    }
}

impl Plugin for InterpolationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(self.simulation_hz))
            .insert_resource(Time::<Virtual>::from_max_delta(Duration::from_millis(100)))
            .add_systems(
                RunFixedMainLoop,
                (init_spawned_transforms, interpolate_transforms)
                    .chain()
                    .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
            );
    }
}

fn init_spawned_transforms(
    mut query: Query<(&Position, &Altitude, &mut Transform, Option<&mut Sprite>), Added<Position>>,
) {
    for (position, altitude, mut transform, sprite) in &mut query {
        let projected = project_2_5d(**position, **altitude);
        transform.translation = projected;
        if let Some(mut sprite) = sprite {
            sprite.set_changed();
        }
    }
}

fn interpolate_transforms(
    fixed_time: Res<Time<Fixed>>,
    mut query: Query<(&Position, &Altitude, &mut Transform, Option<&mut Sprite>)>,
) {
    let alpha = fixed_time.overstep_fraction();
    for (position, altitude, mut transform, sprite) in &mut query {
        let p = position.previous().lerp(**position, alpha);
        let alt = altitude.previous() + (**altitude - altitude.previous()) * alpha;
        let projected = project_2_5d(p, alt);

        if transform.translation.x != projected.x || transform.translation.y != projected.y {
            transform.translation.x = projected.x;
            transform.translation.y = projected.y;
        }

        if transform.translation.z != projected.z {
            transform.translation.z = projected.z;
            if let Some(mut sprite) = sprite {
                sprite.set_changed();
            }
        }
    }
}
