use std::ops::{BitOr, ControlFlow};

use bevy::prelude::*;
use rstar::{AABB, RTree, RTreeObject};

use crate::simulation::{Altitude, Position, SimulationSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CollisionLayer {
    Flame = 1 << 0,
    Tree = 1 << 2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct LayerMask(u8);

impl LayerMask {
    pub const NONE: Self = Self(0);
    pub const ALL: Self = Self(u8::MAX);

    #[inline]
    pub const fn contains(self, layer: CollisionLayer) -> bool {
        (self.0 & (layer as u8)) != 0
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl From<CollisionLayer> for LayerMask {
    #[inline]
    fn from(layer: CollisionLayer) -> Self {
        Self(layer as u8)
    }
}

impl BitOr for CollisionLayer {
    type Output = LayerMask;

    #[inline]
    fn bitor(self, rhs: Self) -> LayerMask {
        LayerMask((self as u8) | (rhs as u8))
    }
}

impl BitOr<CollisionLayer> for LayerMask {
    type Output = LayerMask;

    #[inline]
    fn bitor(self, rhs: CollisionLayer) -> LayerMask {
        LayerMask(self.0 | (rhs as u8))
    }
}

impl BitOr<LayerMask> for CollisionLayer {
    type Output = LayerMask;

    #[inline]
    fn bitor(self, rhs: LayerMask) -> LayerMask {
        LayerMask((self as u8) | rhs.0)
    }
}

impl BitOr for LayerMask {
    type Output = LayerMask;

    #[inline]
    fn bitor(self, rhs: Self) -> LayerMask {
        LayerMask(self.0 | rhs.0)
    }
}

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StaticIndex>()
            .init_resource::<DynamicIndex>()
            .add_systems(
                FixedPostUpdate,
                (
                    sync_static_index,
                    rebuild_dynamic_index,
                    resolve_solid_collisions,
                )
                    .chain()
                    .in_set(SimulationSet::Collision),
            );
    }
}

#[derive(Component, Clone, Copy, Debug)]
#[require(Position)]
pub struct CircleCollider {
    pub offset: Vec2,
    pub radius: f32,
    pub altitude_offset: f32,
    pub height: f32,
    pub layer: CollisionLayer,
}

impl CircleCollider {
    pub fn static_body(
        offset: Vec2,
        radius: f32,
        altitude_offset: f32,
        height: f32,
        layer: CollisionLayer,
    ) -> (Self, StaticCollider) {
        (
            Self {
                offset,
                radius,
                altitude_offset,
                height,
                layer,
            },
            StaticCollider,
        )
    }

    pub fn dynamic_body(
        offset: Vec2,
        radius: f32,
        altitude_offset: f32,
        height: f32,
        layer: CollisionLayer,
        solid_mask: impl Into<LayerMask>,
    ) -> (Self, DynamicCollider) {
        (
            Self {
                offset,
                radius,
                altitude_offset,
                height,
                layer,
            },
            DynamicCollider {
                solid_mask: solid_mask.into(),
            },
        )
    }

    #[inline]
    pub fn altitude_range(&self, base_altitude: f32) -> (f32, f32) {
        let min = base_altitude + self.altitude_offset;
        (min, min + self.height.max(0.0))
    }
}

#[derive(Component, Default, Clone, Copy, Debug)]
pub struct StaticCollider;

#[derive(Component, Default, Clone, Copy, Debug)]
pub struct DynamicCollider {
    pub solid_mask: LayerMask,
}

#[derive(Clone, Copy, Debug)]
pub struct SpatialEntry {
    pub entity: Entity,
    pub position: Vec2,
    pub radius: f32,
    pub altitude_min: f32,
    pub altitude_max: f32,
    pub layer: CollisionLayer,
}

impl RTreeObject for SpatialEntry {
    type Envelope = AABB<[f32; 2]>;

    #[inline]
    fn envelope(&self) -> Self::Envelope {
        AABB::from_center([self.position.x, self.position.y], self.radius)
    }
}

#[derive(Default)]
pub struct SpatialIndex {
    tree: RTree<SpatialEntry>,
}

#[derive(Resource, Default, Deref, DerefMut)]
pub struct StaticIndex(pub SpatialIndex);

#[derive(Resource, Default, Deref, DerefMut)]
pub struct DynamicIndex(pub SpatialIndex);

impl SpatialIndex {
    pub fn rebuild(&mut self, entries: Vec<SpatialEntry>) {
        self.tree = RTree::bulk_load(entries);
    }

    pub fn for_each_overlap(
        &self,
        position: Vec2,
        radius: f32,
        altitude_min: f32,
        altitude_max: f32,
        mask: impl Into<LayerMask>,
        mut f: impl FnMut(SpatialEntry),
    ) {
        let mask = mask.into();
        if mask.is_empty() {
            return;
        }
        let envelope = AABB::from_center([position.x, position.y], radius);
        let _ = self
            .tree
            .locate_in_envelope_intersecting_int(envelope, |&entry| {
                if mask.contains(entry.layer)
                    && entry.altitude_max >= altitude_min
                    && entry.altitude_min <= altitude_max
                {
                    let min_dist = radius + entry.radius;
                    if position.distance_squared(entry.position) < min_dist * min_dist {
                        f(entry);
                    }
                }
                ControlFlow::<()>::Continue(())
            });
    }

    pub fn first_overlap(
        &self,
        position: Vec2,
        radius: f32,
        altitude_min: f32,
        altitude_max: f32,
        mask: impl Into<LayerMask>,
    ) -> Option<SpatialEntry> {
        let mask = mask.into();
        if mask.is_empty() {
            return None;
        }
        let envelope = AABB::from_center([position.x, position.y], radius);
        match self
            .tree
            .locate_in_envelope_intersecting_int(envelope, |&entry| {
                if mask.contains(entry.layer)
                    && entry.altitude_max >= altitude_min
                    && entry.altitude_min <= altitude_max
                {
                    let min_dist = radius + entry.radius;
                    if position.distance_squared(entry.position) < min_dist * min_dist {
                        return ControlFlow::Break(entry);
                    }
                }
                ControlFlow::Continue(())
            }) {
            ControlFlow::Break(hit) => Some(hit),
            ControlFlow::Continue(()) => None,
        }
    }
}

fn sync_static_index(
    mut static_index: ResMut<StaticIndex>,
    mut removed: RemovedComponents<StaticCollider>,
    changed: Query<
        (),
        (
            With<StaticCollider>,
            Without<DynamicCollider>,
            Or<(
                Added<StaticCollider>,
                Changed<Position>,
                Changed<Altitude>,
                Changed<CircleCollider>,
            )>,
        ),
    >,
    all_static: Query<
        (Entity, &Position, &Altitude, &CircleCollider),
        (With<StaticCollider>, Without<DynamicCollider>),
    >,
) {
    let has_removed = removed.read().count() > 0;
    if !has_removed && changed.is_empty() {
        return;
    }

    let entries = all_static
        .iter()
        .filter(|(_, _, _, collider)| collider.radius > 0.0)
        .map(|(entity, position, altitude, collider)| {
            let (altitude_min, altitude_max) = collider.altitude_range(**altitude);
            SpatialEntry {
                entity,
                position: **position + collider.offset,
                radius: collider.radius,
                altitude_min,
                altitude_max,
                layer: collider.layer,
            }
        })
        .collect();

    static_index.rebuild(entries);
}

fn rebuild_dynamic_index(
    mut dynamic_index: ResMut<DynamicIndex>,
    movers: Query<(Entity, &Position, &Altitude, &CircleCollider), With<DynamicCollider>>,
) {
    let entries = movers
        .iter()
        .filter(|(_, _, _, collider)| collider.radius > 0.0)
        .map(|(entity, position, altitude, collider)| {
            let (altitude_min, altitude_max) = collider.altitude_range(**altitude);
            SpatialEntry {
                entity,
                position: **position + collider.offset,
                radius: collider.radius,
                altitude_min,
                altitude_max,
                layer: collider.layer,
            }
        })
        .collect();

    dynamic_index.rebuild(entries);
}

#[inline]
fn separation_push(
    position: Vec2,
    other_position: Vec2,
    min_distance: f32,
    entity: Entity,
    other_entity: Entity,
    factor: f32,
) -> Vec2 {
    let delta = position - other_position;
    let distance_squared = delta.length_squared();
    let (direction, distance) = if distance_squared > 1e-8 {
        let d = distance_squared.sqrt();
        (delta / d, d)
    } else if entity < other_entity {
        (Vec2::X, 0.0)
    } else {
        (Vec2::NEG_X, 0.0)
    };
    direction * ((min_distance - distance) * factor)
}

fn resolve_solid_collisions(
    static_index: Res<StaticIndex>,
    dynamic_index: Res<DynamicIndex>,
    mut movers: Query<(
        Entity,
        &mut Position,
        &Altitude,
        &CircleCollider,
        &DynamicCollider,
    )>,
) {
    for (entity, mut entity_position, altitude, collider, dynamic) in &mut movers {
        if dynamic.solid_mask.is_empty() || collider.radius <= 0.0 {
            continue;
        }

        let (altitude_min, altitude_max) = collider.altitude_range(**altitude);
        let mut position = **entity_position + collider.offset;
        let mut dynamic_push = Vec2::ZERO;

        dynamic_index.for_each_overlap(
            position,
            collider.radius,
            altitude_min,
            altitude_max,
            dynamic.solid_mask,
            |hit| {
                if hit.entity == entity {
                    return;
                }
                dynamic_push += separation_push(
                    position,
                    hit.position,
                    collider.radius + hit.radius,
                    entity,
                    hit.entity,
                    0.5,
                );
            },
        );

        position += dynamic_push;

        let mut static_push = Vec2::ZERO;
        static_index.for_each_overlap(
            position,
            collider.radius,
            altitude_min,
            altitude_max,
            dynamic.solid_mask,
            |hit| {
                static_push += separation_push(
                    position,
                    hit.position,
                    collider.radius + hit.radius,
                    entity,
                    hit.entity,
                    1.0,
                );
            },
        );

        position += static_push;
        **entity_position = position - collider.offset;
    }
}
