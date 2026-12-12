use core::f32;

use bevy::prelude::*;

use crate::collision::{CircleCollider, CollisionLayer};
use crate::sprite::LoadedSprites;
use crate::state::GameState;

pub const MAX_FLAMES: usize = 12_000;
pub const MAX_SMOKE: usize = 10_000;

const SMOKE_Z: f32 = 1.0;
const FLAME_Z: f32 = 1.1;

pub struct FirePlugin;

impl Plugin for FirePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FireRng>().add_systems(
            Update,
            (emit_flames, step_flames, step_smoke)
                .chain()
                .run_if(in_state(GameState::Playing)),
        );
    }
}

#[derive(Component, Clone)]
pub struct FlameEmitter {
    pub offset: Vec2,
    pub velocity: Vec2,
    pub velocity_spread: Vec2,
    pub spawn_radius: Vec2,
    pub drag: f32,
    pub scale_min: f32,
    pub scale_max: f32,
    pub lifetime_min: f32,
    pub lifetime_max: f32,
    pub rate_per_sec: f32,
    pub accum: f32,
    pub active: bool,
}

impl Default for FlameEmitter {
    fn default() -> Self {
        Self {
            offset: Vec2::default(),
            velocity: Vec2::new(0.0, 1.2),
            velocity_spread: Vec2::new(0.25, 0.35),
            spawn_radius: Vec2::ZERO,
            drag: 3.5,
            scale_min: 0.8,
            scale_max: 1.2,
            lifetime_min: 0.3,
            lifetime_max: 0.5,
            rate_per_sec: 15.0,
            active: true,
            accum: 0.0,
        }
    }
}

#[derive(Component)]
struct FlameParticle {
    velocity: Vec2,
    drag: f32,
    age: f32,
    max_age: f32,
}

#[derive(Component)]
struct SmokeParticle {
    vel: Vec2,
    age: f32,
    max_age: f32,
}

#[derive(Resource)]
struct FireRng(fastrand::Rng);

impl Default for FireRng {
    fn default() -> Self {
        Self(fastrand::Rng::with_seed(8765433456))
    }
}

#[inline]
fn rand_range(rng: &mut fastrand::Rng, min: f32, max: f32) -> f32 {
    min + rng.f32() * (max - min)
}

#[inline]
fn rand_signed(rng: &mut fastrand::Rng) -> f32 {
    rng.f32() * 2.0 - 1.0
}

fn emit_flames(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<LoadedSprites>,
    mut rng: ResMut<FireRng>,
    existing_flames: Query<(), With<FlameParticle>>,
    mut emitters: Query<(&GlobalTransform, &mut FlameEmitter)>,
) {
    let delta_time = time.delta_secs();
    let mut active_flames = existing_flames.iter().len();
    let flame = sprites.get("flame");

    for (transform, mut emitter) in &mut emitters {
        if !emitter.active {
            continue;
        }

        emitter.accum += delta_time * emitter.rate_per_sec;
        let origin = transform.translation().truncate();

        while emitter.accum >= 1.0 {
            emitter.accum -= 1.0;
            if active_flames >= MAX_FLAMES {
                break;
            }
            active_flames += 1;

            let x = origin.x + emitter.offset.x + rand_signed(&mut rng.0) * emitter.spawn_radius.x;
            let y = origin.y + emitter.offset.y + rand_signed(&mut rng.0) * emitter.spawn_radius.y;
            let velocity = Vec2::new(
                emitter.velocity.x + rand_signed(&mut rng.0) * emitter.velocity_spread.x,
                emitter.velocity.y + rand_signed(&mut rng.0) * emitter.velocity_spread.y,
            );
            let scale = rand_range(&mut rng.0, emitter.scale_min, emitter.scale_max);
            let max_age = rand_range(&mut rng.0, emitter.lifetime_min, emitter.lifetime_max);

            let rotation = if velocity.length_squared() > 1e-6 {
                Quat::from_rotation_z(velocity.to_angle() - std::f32::consts::FRAC_PI_2)
            } else {
                Quat::IDENTITY
            };

            commands.spawn((
                FlameParticle {
                    velocity,
                    drag: emitter.drag,
                    age: 0.0,
                    max_age,
                },
                Sprite::from(flame.image.clone()),
                flame.anchor,
                Transform::from_xyz(x, y, FLAME_Z)
                    .with_scale(Vec3::new(scale, scale, 1.0))
                    .with_rotation(rotation),
            ));
        }
    }
}

fn step_flames(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<LoadedSprites>,
    mut rng: ResMut<FireRng>,
    existing_smoke: Query<(), (With<SmokeParticle>, Without<FlameParticle>)>,
    mut flames: Query<
        (Entity, &mut FlameParticle, &mut Transform, &mut Sprite),
        Without<SmokeParticle>,
    >,
) {
    let delta_time = time.delta_secs();
    let mut active_smoke = existing_smoke.iter().len();
    let smoke = sprites.get("smoke");

    for (entity, mut p, mut transform, mut sprite) in &mut flames {
        transform.translation.x += p.velocity.x * delta_time;
        transform.translation.y += p.velocity.y * delta_time;
        let damp = (1.0 - p.drag * delta_time).max(0.0);
        p.velocity *= damp;
        p.age += delta_time;

        if p.age >= p.max_age {
            let pos = transform.translation.truncate();
            let scale = transform.scale.x * 0.9;
            commands.entity(entity).despawn();

            if active_smoke < MAX_SMOKE {
                active_smoke += 1;
                commands.spawn((
                    SmokeParticle {
                        vel: Vec2::new(
                            rand_signed(&mut rng.0) * 0.25,
                            rand_range(&mut rng.0, 0.8, 1.4),
                        ),
                        age: 0.0,
                        max_age: rand_range(&mut rng.0, 0.7, 1.2),
                    },
                    Sprite::from(smoke.image.clone()),
                    smoke.anchor,
                    Transform::from_xyz(pos.x, pos.y, SMOKE_Z)
                        .with_scale(Vec3::new(scale, scale, 1.0)),
                ));
            }
        } else {
            let t = (p.age / p.max_age).clamp(0.0, 1.0);
            sprite.color.set_alpha(1.0 - t * t);
        }
    }
}

fn step_smoke(
    mut commands: Commands,
    time: Res<Time>,
    mut smoke: Query<(Entity, &mut SmokeParticle, &mut Transform, &mut Sprite)>,
) {
    let delta_time = time.delta_secs();

    for (entity, mut p, mut transform, mut sprite) in &mut smoke {
        transform.translation.x += p.vel.x * delta_time;
        transform.translation.y += p.vel.y * delta_time;
        let s = transform.scale.x + 0.45 * delta_time;
        transform.scale = Vec3::new(s, s, 1.0);
        p.age += delta_time;

        if p.age >= p.max_age {
            commands.entity(entity).despawn();
        } else {
            let t = (p.age / p.max_age).clamp(0.0, 1.0);
            sprite.color.set_alpha((t * 5.0).min(1.0) * (1.0 - t));
        }
    }
}
