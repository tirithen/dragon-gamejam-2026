use std::ops::{Deref, DerefMut};

use bevy::prelude::*;

use crate::bounce::Bounce;

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedFirst,
            (snapshot_previous_positions, integrate_velocity).chain(),
        );
    }
}

fn snapshot_previous_positions(mut query: Query<&mut SimulationPosition>) {
    for mut position in &mut query {
        position.previous = position.current;
    }
}

pub fn integrate_velocity(
    time: Res<Time>,
    mut query: Query<(&SimulationVelocity, &mut SimulationPosition)>,
) {
    let delta_time = time.delta_secs();
    for (velocity, mut position) in &mut query {
        let p: &mut Vec2 = &mut position;
        *p += velocity.0 * delta_time;
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct SimulationPosition {
    previous: Vec2,
    current: Vec2,
}

impl SimulationPosition {
    pub fn new(position: Vec2) -> Self {
        Self {
            previous: position,
            current: position,
        }
    }

    pub fn from_xy(x: f32, y: f32) -> Self {
        Self::new(Vec2::new(x, y))
    }

    // pub fn teleport(&mut self, position: Vec2) {
    //     self.previous = position;
    //     self.current = position;
    // }

    pub fn previous(&self) -> Vec2 {
        self.previous
    }
}

impl Deref for SimulationPosition {
    type Target = Vec2;

    fn deref(&self) -> &Self::Target {
        &self.current
    }
}

impl DerefMut for SimulationPosition {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.current
    }
}

#[derive(Component, Default, Debug, Clone, Copy, Deref, DerefMut)]
#[require(Bounce, SimulationPosition)]
pub struct SimulationVelocity(pub Vec2);
