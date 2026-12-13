use std::ops::{Deref, DerefMut};

use bevy::prelude::*;

use crate::state::AppState;

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum SimulationSet {
    Bounce,
    Integrate,
    Collision,
}

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            FixedPostUpdate,
            (
                SimulationSet::Bounce,
                SimulationSet::Integrate,
                SimulationSet::Collision,
            )
                .chain()
                .run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            FixedFirst,
            snapshot_previous.run_if(in_state(AppState::InGame)),
        )
        .add_systems(
            FixedPostUpdate,
            integrate_velocity.in_set(SimulationSet::Integrate),
        );
    }
}

fn snapshot_previous(mut positions: Query<&mut Position>, mut altitudes: Query<&mut Altitude>) {
    for mut position in &mut positions {
        if position.previous != position.current {
            let current = position.current;
            position.bypass_change_detection().previous = current;
        }
    }
    for mut altitude in &mut altitudes {
        if altitude.previous != altitude.current {
            let current = altitude.current;
            altitude.bypass_change_detection().previous = current;
        }
    }
}

fn integrate_velocity(
    time: Res<Time>,
    mut query: Query<(&Velocity, &mut Position, &mut Altitude)>,
) {
    let delta_time = time.delta_secs();
    for (velocity, mut position, mut altitude) in &mut query {
        if velocity.ground != Vec2::ZERO {
            position.current += velocity.ground * delta_time;
        }
        if velocity.altitude != 0.0 {
            let next = (altitude.current + velocity.altitude * delta_time).max(0.0);
            if next != altitude.current {
                altitude.current = next;
            }
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
#[require(Altitude)]
pub struct Position {
    previous: Vec2,
    current: Vec2,
}

impl Position {
    pub fn new(position: Vec2) -> Self {
        Self {
            previous: position,
            current: position,
        }
    }

    pub fn from_xy(x: f32, y: f32) -> Self {
        Self::new(Vec2::new(x, y))
    }

    pub fn previous(&self) -> Vec2 {
        self.previous
    }
}

impl Deref for Position {
    type Target = Vec2;

    fn deref(&self) -> &Self::Target {
        &self.current
    }
}

impl DerefMut for Position {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.current
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Altitude {
    previous: f32,
    current: f32,
}

impl Altitude {
    pub fn new(altitude: f32) -> Self {
        let clamped = altitude.max(0.0);
        Self {
            previous: clamped,
            current: clamped,
        }
    }

    pub fn previous(&self) -> f32 {
        self.previous
    }
}

impl Deref for Altitude {
    type Target = f32;

    fn deref(&self) -> &Self::Target {
        &self.current
    }
}

impl DerefMut for Altitude {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.current
    }
}

#[derive(Component, Default, Debug, Clone, Copy)]
#[require(Position)]
pub struct Velocity {
    pub ground: Vec2,
    pub altitude: f32,
}

impl Velocity {
    pub fn new(ground: Vec2, altitude: f32) -> Self {
        Self { ground, altitude }
    }
}
