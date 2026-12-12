use std::time::Duration;

use bevy::prelude::*;

use crate::simulation::SimulationPosition;

const Z_PER_METER: f32 = 0.001;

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

#[derive(Component)]
pub struct SkipYOrder;

fn init_spawned_transforms(
    mut query: Query<
        (
            &SimulationPosition,
            &mut Transform,
            Option<&mut Sprite>,
            Option<&SkipYOrder>,
        ),
        Added<SimulationPosition>,
    >,
) {
    for (position, mut transform, sprite, skip_y_order) in &mut query {
        transform.translation.x = position.x;
        transform.translation.y = position.y;

        if skip_y_order.is_none() {
            transform.translation.z = -position.y * Z_PER_METER;
            if let Some(mut sprite) = sprite {
                sprite.set_changed();
            }
        }
    }
}

fn interpolate_transforms(
    fixed_time: Res<Time<Fixed>>,
    mut query: Query<(
        &SimulationPosition,
        &mut Transform,
        Option<&mut Sprite>,
        Option<&SkipYOrder>,
    )>,
) {
    let alpha = fixed_time.overstep_fraction();
    for (position, mut transform, sprite, skip_y_order) in &mut query {
        let p = position.previous().lerp(**position, alpha);
        if transform.translation.x != p.x || transform.translation.y != p.y {
            transform.translation.x = p.x;
            transform.translation.y = p.y;

            if skip_y_order.is_none() {
                let old_z = transform.translation.z;
                let new_z = -p.y * Z_PER_METER;
                transform.translation.z = new_z;

                if new_z != old_z
                    && let Some(mut sprite) = sprite
                {
                    sprite.set_changed();
                }
            }
        }
    }
}
