use bevy::prelude::*;
use std::collections::HashMap;

use crate::state::GameState;

const SPRITE_PIXELS_PER_METER: f32 = 2000.0;

pub struct SpritePlugin {
    names: Vec<String>,
}

impl SpritePlugin {
    /// Accepts `["a", "b"]`, `&["a", "b"]`, `vec!["a", "b"]`, or `Vec<String>`.
    pub fn new<I, S>(names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            names: names.into_iter().map(Into::into).collect(),
        }
    }
}

impl Plugin for SpritePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<LoadedSprites>()
            .insert_resource(PendingSprites {
                names: self.names.clone(),
                remaining: Vec::with_capacity(self.names.len()),
            })
            .add_systems(OnEnter(GameState::Loading), queue_sprite_loads)
            .add_systems(
                Update,
                check_sprites_loaded.run_if(in_state(GameState::Loading)),
            )
            .add_systems(PostUpdate, apply_pixels_per_meter);
    }
}

#[derive(Resource, Default)]
pub struct LoadedSprites {
    handles: HashMap<String, Handle<Image>>,
}

impl LoadedSprites {
    pub fn get(&self, name: &str) -> Handle<Image> {
        self.handles[name].clone()
    }
}

#[derive(Resource)]
struct PendingSprites {
    names: Vec<String>,
    remaining: Vec<Handle<Image>>,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct TileRepeat(pub UVec2);

fn queue_sprite_loads(
    asset_server: Res<AssetServer>,
    mut pending: ResMut<PendingSprites>,
    mut loaded: ResMut<LoadedSprites>,
) {
    for raw_name in std::mem::take(&mut pending.names) {
        let key = raw_name
            .strip_suffix(".webp")
            .unwrap_or(&raw_name)
            .to_string();
        let path = format!("{key}.webp");

        let handle: Handle<Image> = asset_server.load(path);
        pending.remaining.push(handle.clone());
        loaded.handles.insert(key, handle);
    }
}

fn check_sprites_loaded(
    asset_server: Res<AssetServer>,
    mut pending: ResMut<PendingSprites>,
    mut next_state: ResMut<NextState<GameState>>,
    mut commands: Commands,
) {
    pending
        .remaining
        .retain(|handle| !asset_server.is_loaded_with_dependencies(handle));

    if pending.remaining.is_empty() {
        commands.remove_resource::<PendingSprites>();
        next_state.set(GameState::Playing);
    }
}

pub fn apply_pixels_per_meter(
    images: Res<Assets<Image>>,
    mut sprites: Query<(&mut Sprite, Option<&TileRepeat>)>,
) {
    for (mut sprite, repeat) in &mut sprites {
        if sprite.custom_size.is_none()
            && let Some(image) = images.get(&sprite.image)
        {
            let base_size = image.size_f32() / SPRITE_PIXELS_PER_METER;

            if let Some(repeat) = repeat {
                sprite.custom_size = Some(base_size * repeat.0.as_vec2());
                sprite.image_mode = SpriteImageMode::Tiled {
                    tile_x: true,
                    tile_y: true,
                    stretch_value: 1.0 / SPRITE_PIXELS_PER_METER,
                };
            } else {
                sprite.custom_size = Some(base_size);
            }
        }
    }
}
