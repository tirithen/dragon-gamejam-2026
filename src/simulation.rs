use std::ops::{Deref, DerefMut};

use bevy::prelude::*;

pub struct SimulationPlugin {}

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedFirst, snapshot_previous_positions);
    }
}

fn snapshot_previous_positions(mut query: Query<&mut SimulationPosition>) {
    for mut position in &mut query {
        position.previous = position.current;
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
