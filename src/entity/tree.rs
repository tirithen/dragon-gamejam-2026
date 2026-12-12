use bevy::prelude::*;

pub struct TreePlugin;

impl Plugin for TreePlugin {
    fn build(&self, app: &mut App) {
        // app.add_systems(FixedUpdate, sync_flame_emitter);
    }
}

#[derive(Component)]
pub struct TreeMarker;
