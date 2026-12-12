use bevy::prelude::*;

use crate::collision::{CircleCollider, CollisionLayer, LayerMask, StaticCollider, StaticIndex};
use crate::interpolation::project_2_5d;
use crate::simulation::{Altitude, Position, Velocity};
use crate::sprite::LoadedSprites;
use crate::state::GameState;

pub const MAX_FLAMES: usize = 12_000;
pub const MAX_SMOKE: usize = 10_000;

const FLAME_HIT_RADIUS: f32 = 0.12;
const FLAME_ALTITUDE_HALF: f32 = 0.08;

pub struct FirePlugin;

impl Plugin for FirePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FireRng>()
            .add_systems(FixedUpdate, randomize_flammables)
            .add_systems(
                FixedUpdate,
                (emit_flames, step_flames, step_flammables, step_smoke)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Flammable {
    pub heat: f32,
    pub ignition_heat: f32,
    pub cooling_rate: f32,
    pub fuel: f32,
    pub max_fuel: f32,
    pub burn_rate: f32,
    pub variance: f32,
    ignited: bool,
}

impl Flammable {
    pub fn new(ignition_heat: f32, fuel: f32, burn_rate: f32, variance: f32) -> Self {
        Self {
            heat: 0.0,
            ignition_heat,
            cooling_rate: 0.8,
            fuel,
            max_fuel: fuel,
            burn_rate,
            variance,
            ignited: false,
        }
    }
}

#[derive(Component, Debug, Clone, Copy)]
pub struct Burning {
    pub base_rate: f32,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct BurnedOut;

#[derive(Component, Clone)]
#[require(Position)]
pub struct FlameEmitter {
    pub offset: Vec2,
    pub altitude_offset: f32,
    pub spawn_radius: Vec2,
    pub altitude_spawn_radius: f32,
    pub velocity: Vec2,
    pub velocity_spread: Vec2,
    pub altitude_velocity: f32,
    pub altitude_spread: f32,
    pub drag: f32,
    pub scale_min: f32,
    pub scale_max: f32,
    pub lifetime_min: f32,
    pub lifetime_max: f32,
    pub rate_per_sec: f32,
    pub heat: f32,
    pub damage: f32,
    pub hit_mask: LayerMask,
    pub accum: f32,
    pub active: bool,
}

impl Default for FlameEmitter {
    fn default() -> Self {
        Self {
            offset: Vec2::ZERO,
            altitude_offset: 0.0,
            spawn_radius: Vec2::ZERO,
            altitude_spawn_radius: 0.0,
            velocity: Vec2::ZERO,
            velocity_spread: Vec2::new(0.25, 0.35),
            altitude_velocity: 0.9,
            altitude_spread: 0.25,
            drag: 3.5,
            scale_min: 0.8,
            scale_max: 1.2,
            lifetime_min: 0.3,
            lifetime_max: 0.5,
            rate_per_sec: 15.0,
            heat: 1.0,
            damage: 0.18,
            hit_mask: CollisionLayer::Tree.into(),
            active: true,
            accum: 0.0,
        }
    }
}

#[derive(Component)]
struct FlameParticle {
    source: Option<Entity>,
    drag: f32,
    heat: f32,
    damage: f32,
    hit_mask: LayerMask,
    age: f32,
    max_age: f32,
}

#[derive(Component)]
struct SmokeParticle {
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

fn randomize_flammables(
    mut rng: ResMut<FireRng>,
    mut query: Query<&mut Flammable, Added<Flammable>>,
) {
    for mut flammable in &mut query {
        if flammable.variance > 0.0 {
            let v = flammable.variance;
            flammable.ignition_heat *= rand_range(&mut rng.0, 1.0 - v, 1.0 + v);
            let fuel_scale = rand_range(&mut rng.0, 1.0 - v, 1.0 + v);
            flammable.max_fuel *= fuel_scale;
            flammable.fuel = flammable.max_fuel;
            flammable.burn_rate *= rand_range(&mut rng.0, 1.0 - v * 0.5, 1.0 + v * 0.5);
        }
    }
}

fn emit_flames(
    mut commands: Commands,
    time: Res<Time>,
    sprites: Res<LoadedSprites>,
    mut rng: ResMut<FireRng>,
    existing_flames: Query<(), With<FlameParticle>>,
    mut emitters: Query<(Entity, &Position, &Altitude, &mut FlameEmitter)>,
) {
    let delta_time = time.delta_secs();
    let mut active_flames = existing_flames.iter().len();
    let flame = sprites.get("flame");

    for (emitter_entity, position, entity_altitude, mut emitter) in &mut emitters {
        if !emitter.active || emitter.rate_per_sec <= 0.0 {
            continue;
        }

        emitter.accum += delta_time * emitter.rate_per_sec;

        while emitter.accum >= 1.0 {
            emitter.accum -= 1.0;
            if active_flames >= MAX_FLAMES {
                break;
            }
            active_flames += 1;

            let ground_pos = **position
                + emitter.offset
                + Vec2::new(
                    rand_signed(&mut rng.0) * emitter.spawn_radius.x,
                    rand_signed(&mut rng.0) * emitter.spawn_radius.y,
                );
            let altitude = (**entity_altitude
                + emitter.altitude_offset
                + rand_signed(&mut rng.0) * emitter.altitude_spawn_radius)
                .max(0.0);

            let ground_vel = Vec2::new(
                emitter.velocity.x + rand_signed(&mut rng.0) * emitter.velocity_spread.x,
                emitter.velocity.y + rand_signed(&mut rng.0) * emitter.velocity_spread.y,
            );
            let altitude_vel =
                emitter.altitude_velocity + rand_signed(&mut rng.0) * emitter.altitude_spread;

            let scale = rand_range(&mut rng.0, emitter.scale_min, emitter.scale_max);
            let max_age = rand_range(&mut rng.0, emitter.lifetime_min, emitter.lifetime_max);

            let screen_vel = Vec2::new(ground_vel.x, ground_vel.y + altitude_vel);
            let rotation = if screen_vel.length_squared() > 1e-6 {
                Quat::from_rotation_z(screen_vel.to_angle() - std::f32::consts::FRAC_PI_2)
            } else {
                Quat::IDENTITY
            };

            commands.spawn((
                FlameParticle {
                    source: Some(emitter_entity),
                    drag: emitter.drag,
                    heat: emitter.heat,
                    damage: emitter.damage,
                    hit_mask: emitter.hit_mask,
                    age: 0.0,
                    max_age,
                },
                Position::new(ground_pos),
                Altitude::new(altitude),
                Velocity::new(ground_vel, altitude_vel),
                Sprite::from(flame.image.clone()),
                flame.anchor,
                Transform::from_translation(project_2_5d(ground_pos, altitude))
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
    static_index: Res<StaticIndex>,
    existing_smoke: Query<(), (With<SmokeParticle>, Without<FlameParticle>)>,
    mut flames: Query<
        (
            Entity,
            &mut FlameParticle,
            &Position,
            &Altitude,
            &mut Velocity,
            &Transform,
            &mut Sprite,
        ),
        Without<SmokeParticle>,
    >,
    mut flammables: Query<(&mut Flammable, &CircleCollider, Has<Burning>)>,
) {
    let delta_time = time.delta_secs();
    let mut active_smoke = existing_smoke.iter().len();
    let smoke = sprites.get("smoke");

    for (entity, mut p, position, altitude, mut velocity, transform, mut sprite) in &mut flames {
        let damp = (1.0 - p.drag * delta_time).max(0.0);
        velocity.ground *= damp;
        velocity.altitude *= damp;
        p.age += delta_time;

        let ground_pos = **position;
        let alt = **altitude;
        let mut hit_target = false;

        static_index.for_each_overlap(
            ground_pos,
            FLAME_HIT_RADIUS,
            alt - FLAME_ALTITUDE_HALF,
            alt + FLAME_ALTITUDE_HALF,
            p.hit_mask,
            |hit| {
                if hit_target || p.source == Some(hit.entity) {
                    return;
                }

                if let Ok((mut flammable, collider, is_burning)) = flammables.get_mut(hit.entity) {
                    hit_target = true;
                    flammable.fuel = (flammable.fuel - p.damage).max(0.0);

                    if !is_burning && !flammable.ignited {
                        flammable.heat += p.heat;
                        if flammable.heat >= flammable.ignition_heat {
                            flammable.ignited = true;

                            let crown_mid = collider.altitude_offset + collider.height * 0.5;
                            let crown_half = collider.height * 0.5;
                            let base_rate = rand_range(&mut rng.0, 10.0, 16.0);

                            commands.entity(hit.entity).insert((
                                Burning { base_rate },
                                FlameEmitter {
                                    // Liten negativ y-bias på markplanet så lågorna syns framför kronan
                                    offset: collider.offset + Vec2::new(0.0, -0.04),
                                    altitude_offset: crown_mid,
                                    spawn_radius: Vec2::new(
                                        collider.radius * 0.75,
                                        collider.radius * 0.25,
                                    ),
                                    altitude_spawn_radius: crown_half * 0.65,
                                    velocity: Vec2::ZERO,
                                    velocity_spread: Vec2::new(
                                        rand_range(&mut rng.0, 0.7, 1.1),
                                        rand_range(&mut rng.0, 0.5, 0.9),
                                    ),
                                    altitude_velocity: rand_range(&mut rng.0, 0.5, 0.9),
                                    altitude_spread: 0.25,
                                    drag: rand_range(&mut rng.0, 2.2, 3.0),
                                    lifetime_min: 0.35,
                                    lifetime_max: 0.65,
                                    rate_per_sec: base_rate,
                                    heat: 0.7,
                                    damage: 0.1,
                                    active: true,
                                    ..default()
                                },
                            ));
                        }
                    }
                }
            },
        );

        if hit_target || p.age >= p.max_age {
            let scale = transform.scale.x * 0.9;
            commands.entity(entity).despawn();

            if active_smoke < MAX_SMOKE {
                active_smoke += 1;
                let smoke_ground_vel = Vec2::new(
                    rand_signed(&mut rng.0) * 0.25,
                    rand_signed(&mut rng.0) * 0.1,
                );
                let smoke_alt_vel = rand_range(&mut rng.0, 0.8, 1.4);

                commands.spawn((
                    SmokeParticle {
                        age: 0.0,
                        max_age: rand_range(&mut rng.0, 0.7, 1.2),
                    },
                    Position::new(ground_pos),
                    Altitude::new(alt),
                    Velocity::new(smoke_ground_vel, smoke_alt_vel),
                    Sprite::from(smoke.image.clone()),
                    smoke.anchor,
                    Transform::from_translation(project_2_5d(ground_pos, alt))
                        .with_scale(Vec3::new(scale, scale, 1.0)),
                ));
            }
        } else {
            let t = (p.age / p.max_age).clamp(0.0, 1.0);
            sprite.color.set_alpha(1.0 - t * t);
        }
    }
}

fn step_flammables(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(
        Entity,
        &mut Flammable,
        Option<&Burning>,
        Option<&mut FlameEmitter>,
    )>,
) {
    let delta_time = time.delta_secs();

    for (entity, mut flammable, burning, emitter) in &mut query {
        if let Some(burning) = burning {
            flammable.fuel = (flammable.fuel - flammable.burn_rate * delta_time).max(0.0);

            if let Some(mut emitter) = emitter {
                let fuel_ratio = (flammable.fuel / flammable.max_fuel.max(1e-4)).clamp(0.0, 1.0);
                let intensity = (fuel_ratio / 0.25).min(1.0);
                emitter.rate_per_sec = burning.base_rate * intensity;
            }
        } else if flammable.heat > 0.0 {
            flammable.heat = (flammable.heat - flammable.cooling_rate * delta_time).max(0.0);
        }

        if flammable.fuel <= 0.0 {
            commands
                .entity(entity)
                .remove::<(
                    Flammable,
                    Burning,
                    FlameEmitter,
                    CircleCollider,
                    StaticCollider,
                )>()
                .insert(BurnedOut);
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
