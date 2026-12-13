use bevy::{prelude::*, sprite::Anchor};
use std::collections::HashMap;

use crate::state::GameState;

const SPRITE_PIXELS_PER_METER: f32 = 2000.0;

pub struct SpritePlugin {
    definitions: Vec<SpriteDefinition>,
}

impl SpritePlugin {
    pub fn new(definitions: Vec<SpriteDefinition>) -> Self {
        Self { definitions }
    }
}

impl Plugin for SpritePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .init_resource::<LoadedSprites>()
            .insert_resource(PendingSprites {
                definitions: self.definitions.clone(),
                remaining: Vec::with_capacity(self.definitions.len()),
            })
            .add_systems(OnEnter(GameState::Loading), queue_sprite_loads)
            .add_systems(
                Update,
                check_sprites_loaded.run_if(in_state(GameState::Loading)),
            )
            .add_systems(PostUpdate, apply_pixels_per_meter);
    }
}

#[derive(Clone)]
pub struct SpriteDefinition {
    pub name: String,
    pub anchor: Anchor,
}

impl SpriteDefinition {
    pub fn bottom_center(name: &str) -> Self {
        Self {
            name: name.into(),
            anchor: Anchor::BOTTOM_CENTER,
        }
    }
}

#[derive(Clone)]
pub struct SpriteHandle {
    pub image: Handle<Image>,
    pub anchor: Anchor,
}

#[derive(Resource, Default)]
pub struct LoadedSprites {
    handles: HashMap<String, SpriteHandle>,
}

impl LoadedSprites {
    pub fn get(&self, name: &str) -> SpriteHandle {
        self.handles
            .get(name)
            .unwrap_or_else(|| panic!("unable to load sprite \"{name}\""))
            .clone()
    }
}

#[derive(Resource)]
struct PendingSprites {
    definitions: Vec<SpriteDefinition>,
    remaining: Vec<SpriteHandle>,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct TileRepeat(pub UVec2);

fn queue_sprite_loads(
    asset_server: Res<AssetServer>,
    mut pending: ResMut<PendingSprites>,
    mut loaded: ResMut<LoadedSprites>,
) {
    for raw_definition in std::mem::take(&mut pending.definitions) {
        let key = raw_definition
            .name
            .strip_suffix(".webp")
            .unwrap_or(&raw_definition.name)
            .to_string();
        let path = format!("{key}.webp");

        let image: Handle<Image> = asset_server.load(path);
        let handle = SpriteHandle {
            image,
            anchor: raw_definition.anchor,
        };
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
        .retain(|handle| !asset_server.is_loaded_with_dependencies(handle.image.id()));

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
