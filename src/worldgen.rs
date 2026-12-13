use std::f32::consts::{SQRT_2, TAU};

use bevy::prelude::*;
use fastrand::Rng;

use crate::{
    camera::CameraTargetMarker,
    entity::{dragon::spawn_dragon, spawn_branch, spawn_rock, tree::spawn_tree},
    player::{PlayerIntent, PlayerMarker},
    simulation::Position,
    sprite::LoadedSprites,
    state::AppState,
};

pub struct WorldGenPlugin;

impl Plugin for WorldGenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldGenConfig>()
            .add_systems(OnEnter(AppState::InGame), spawn_world);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct IslandLobe {
    pub center: Vec2,
    pub radius: f32,
}

#[derive(Debug, Clone)]
pub struct ForestIsland {
    pub lobes: Vec<IslandLobe>,
}

impl ForestIsland {
    /// Smooth metaball potential (> 0.28 is inside the organic island footprint).
    pub fn field(&self, p: Vec2, y_squash: f32) -> f32 {
        let mut sum = 0.0;
        for lobe in &self.lobes {
            let d = p - lobe.center;
            let dy = d.y / y_squash;
            let u = (d.x * d.x + dy * dy) / (lobe.radius * lobe.radius);
            if u < 1.0 {
                let t = 1.0 - u;
                sum += t * t;
            }
        }
        sum
    }

    pub fn contains(&self, p: Vec2, y_squash: f32) -> bool {
        self.field(p, y_squash) >= ISLAND_THRESHOLD
    }
}

#[derive(Resource, Debug, Clone)]
pub struct WorldGenConfig {
    pub seed: u64,
    pub half_extent: Vec2,
    pub dragon_spawn: Vec2,
    pub spawn_clear_radius: f32,

    pub island_count: usize,
    pub island_zone: Vec2,
    pub lobes_per_island: (usize, usize),
    pub lobe_radius: (f32, f32),
    pub island_gap: f32,

    pub tree_spacing_x: f32,
    pub tree_y_squash: f32,
    pub max_trees: usize,

    pub branches_per_tree: (usize, usize),
    pub branch_ring: (f32, f32),
    pub stray_branch_count: usize,

    pub stone_field_count: usize,
    pub stones_per_field: (usize, usize),
    pub stone_field_radius: (f32, f32),
    pub stone_scale_center: (f32, f32),
    pub stone_scale_edge: (f32, f32),
    pub stray_pebble_count: usize,
}

impl Default for WorldGenConfig {
    fn default() -> Self {
        Self {
            seed: 8754323267,
            half_extent: Vec2::new(7.2, 4.8),
            dragon_spawn: Vec2::new(-3.3, -0.1),
            spawn_clear_radius: 1.0,

            island_count: 4,
            island_zone: Vec2::new(2.7, 1.8),
            lobes_per_island: (2, 3),
            lobe_radius: (0.95, 1.35),
            island_gap: 0.55,

            tree_spacing_x: 0.34,
            tree_y_squash: 0.64,
            max_trees: 135,

            branches_per_tree: (0, 1),
            branch_ring: (0.12, 0.42),
            stray_branch_count: 10,

            stone_field_count: 7,
            stones_per_field: (8, 15),
            stone_field_radius: (0.95, 1.6),
            stone_scale_center: (1.15, 1.50),
            stone_scale_edge: (0.42, 0.68),
            stray_pebble_count: 14,
        }
    }
}

const ISLAND_THRESHOLD: f32 = 0.28;
const PERSPECTIVE_Y_SQUASH: f32 = 0.65;

const SALT_ISLANDS: u64 = 0x9E37_79B9_7F4A_7C15;
const SALT_TREES: u64 = 0xBF58_476D_1CE4_E5B9;
const SALT_ROCKS: u64 = 0x94D0_49BB_1331_11EB;
const SALT_BRANCHES: u64 = 0xD6E8_FEB8_6659_FD93;
const SALT_VARIANTS: u64 = 0xE703_7ED1_A0B4_28DB;

#[derive(Clone, Copy)]
struct PlacedProp {
    pos: Vec2,
    scale: f32,
    radius: f32,
}

fn spawn_world(mut commands: Commands, sprites: Res<LoadedSprites>, cfg: Res<WorldGenConfig>) {
    spawn_dragon(&mut commands, &sprites).insert((
        PlayerMarker,
        PlayerIntent::default(),
        CameraTargetMarker,
        Position::new(Vec2::ZERO),
        DespawnOnExit(AppState::InGame),
    ));

    let islands = generate_islands(&cfg);
    let trees = generate_trees(&cfg, &islands);
    let rocks = generate_stone_fields(&cfg, &islands, &trees);
    let branches = generate_branches(&cfg, &trees, &rocks);

    let mut variant_rng = Rng::with_seed(cfg.seed ^ SALT_VARIANTS);

    for rock in rocks {
        spawn_rock(&mut commands, &sprites, &mut variant_rng).insert((
            Position::new(rock.pos),
            Transform::from_scale(Vec3::splat(rock.scale)),
            DespawnOnExit(AppState::InGame),
        ));
    }

    for branch in branches {
        spawn_branch(&mut commands, &sprites, &mut variant_rng).insert((
            Position::new(branch.pos),
            Transform::from_scale(Vec3::splat(branch.scale)),
            DespawnOnExit(AppState::InGame),
        ));
    }

    for tree in trees {
        spawn_tree(&mut commands, &sprites, &mut variant_rng).insert((
            Position::new(tree.pos),
            Transform::from_scale(Vec3::splat(tree.scale)),
            DespawnOnExit(AppState::InGame),
        ));
    }
}

#[inline]
fn rand_range(rng: &mut Rng, min: f32, max: f32) -> f32 {
    min + rng.f32() * (max - min)
}

#[inline]
fn in_bounds(p: Vec2, half_extent: Vec2, margin: f32) -> bool {
    p.x.abs() <= half_extent.x - margin && p.y.abs() <= half_extent.y - margin
}

fn overlaps_any(props: &[PlacedProp], pos: Vec2, radius: f32, y_squash: f32) -> bool {
    props.iter().any(|other| {
        let d = pos - other.pos;
        let dy = d.y / y_squash;
        let min_d = radius + other.radius;
        d.x * d.x + dy * dy < min_d * min_d
    })
}

/// 1. Build organic multi-lobe forest islands distributed around the central zone.
fn generate_islands(cfg: &WorldGenConfig) -> Vec<ForestIsland> {
    let mut rng = Rng::with_seed(cfg.seed ^ SALT_ISLANDS);
    let mut islands: Vec<ForestIsland> = Vec::with_capacity(cfg.island_count);
    let base_angle = rng.f32() * TAU;

    let lobe_clear_of_existing = |lobe: IslandLobe, existing: &[ForestIsland]| -> bool {
        for island in existing {
            for other in &island.lobes {
                let d = lobe.center - other.center;
                let dy = d.y / PERSPECTIVE_Y_SQUASH;
                let min_sep = (lobe.radius + other.radius) * 0.72 + cfg.island_gap;
                if d.x * d.x + dy * dy < min_sep * min_sep {
                    return false;
                }
            }
        }
        true
    };

    for i in 0..cfg.island_count {
        let mut anchor = None;

        if i == 0 {
            // Core island right in the middle of the map.
            let radius = rand_range(&mut rng, cfg.lobe_radius.0 * 1.05, cfg.lobe_radius.1 * 1.1);
            let center = Vec2::new(
                rand_range(&mut rng, -0.4, 0.5),
                rand_range(&mut rng, -0.3, 0.3),
            );
            anchor = Some(IslandLobe { center, radius });
        } else {
            let outer_count = (cfg.island_count - 1).max(1) as f32;
            let sector_angle = base_angle + ((i - 1) as f32 / outer_count) * TAU;

            for _ in 0..40 {
                let angle = sector_angle + rand_range(&mut rng, -0.45, 0.45);
                let radius = rand_range(&mut rng, cfg.lobe_radius.0, cfg.lobe_radius.1);
                let t = rand_range(&mut rng, 0.65, 1.0);
                let center = Vec2::new(
                    angle.cos() * cfg.island_zone.x * t,
                    angle.sin() * cfg.island_zone.y * t,
                );

                if center.distance(cfg.dragon_spawn) < cfg.spawn_clear_radius + radius * 0.75 {
                    continue;
                }
                let candidate = IslandLobe { center, radius };
                if !lobe_clear_of_existing(candidate, &islands) {
                    continue;
                }
                anchor = Some(candidate);
                break;
            }
        }

        let Some(first_lobe) = anchor else {
            continue;
        };

        let target_lobes = rng.usize(cfg.lobes_per_island.0..=cfg.lobes_per_island.1);
        let mut lobes = vec![first_lobe];

        for _ in 1..target_lobes {
            let parent = lobes[rng.usize(0..lobes.len())];
            for _ in 0..24 {
                let radius = rand_range(&mut rng, cfg.lobe_radius.0 * 0.85, cfg.lobe_radius.1);
                let angle = rng.f32() * TAU;
                let step = (parent.radius + radius) * rand_range(&mut rng, 0.42, 0.56);
                let center = parent.center
                    + Vec2::new(
                        angle.cos() * step,
                        angle.sin() * step * PERSPECTIVE_Y_SQUASH,
                    );

                if !in_bounds(center, cfg.island_zone + Vec2::splat(0.7), 0.2) {
                    continue;
                }
                if center.distance(cfg.dragon_spawn) < cfg.spawn_clear_radius + radius * 0.7 {
                    continue;
                }
                let candidate = IslandLobe { center, radius };
                if !lobe_clear_of_existing(candidate, &islands) {
                    continue;
                }
                lobes.push(candidate);
                break;
            }
        }

        islands.push(ForestIsland { lobes });
    }

    islands
}

/// 2. Elliptical Bridson Poisson sampling inside all forest islands simultaneously.
///    Running in Y-stretched space enforces tighter vertical spacing to match fire spread.
fn generate_trees(cfg: &WorldGenConfig, islands: &[ForestIsland]) -> Vec<PlacedProp> {
    if islands.is_empty() || cfg.max_trees == 0 {
        return Vec::new();
    }

    let mut rng = Rng::with_seed(cfg.seed ^ SALT_TREES);
    let r = cfg.tree_spacing_x;
    let r_sq = r * r;
    let y_squash = cfg.tree_y_squash;

    let to_iso = |p: Vec2| Vec2::new(p.x, p.y / y_squash);
    let to_world = |p: Vec2| Vec2::new(p.x, p.y * y_squash);

    let iso_half = Vec2::new(cfg.half_extent.x, cfg.half_extent.y / y_squash);
    let cell_size = r / SQRT_2;
    let grid_w = ((iso_half.x * 2.0) / cell_size).ceil() as usize + 1;
    let grid_h = ((iso_half.y * 2.0) / cell_size).ceil() as usize + 1;

    let mut grid: Vec<Option<usize>> = vec![None; grid_w * grid_h];
    let mut iso_points: Vec<Vec2> = Vec::with_capacity(cfg.max_trees);
    let mut placed_trees: Vec<PlacedProp> = Vec::with_capacity(cfg.max_trees);
    let mut active: Vec<usize> = Vec::new();

    let to_cell = |iso: Vec2| -> Option<(usize, usize)> {
        let gx = ((iso.x + iso_half.x) / cell_size).floor() as isize;
        let gy = ((iso.y + iso_half.y) / cell_size).floor() as isize;
        if gx >= 0 && gy >= 0 && (gx as usize) < grid_w && (gy as usize) < grid_h {
            Some((gx as usize, gy as usize))
        } else {
            None
        }
    };

    let has_neighbor = |grid: &[Option<usize>], pts: &[Vec2], iso: Vec2, gx: usize, gy: usize| {
        let min_x = gx.saturating_sub(2);
        let max_x = (gx + 2).min(grid_w - 1);
        let min_y = gy.saturating_sub(2);
        let max_y = (gy + 2).min(grid_h - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if let Some(idx) = grid[y * grid_w + x]
                    && pts[idx].distance_squared(iso) < r_sq
                {
                    return true;
                }
            }
        }
        false
    };

    let island_field = |world: Vec2| -> f32 {
        islands
            .iter()
            .map(|isl| isl.field(world, PERSPECTIVE_Y_SQUASH))
            .fold(0.0f32, f32::max)
    };

    // Seed each lobe center so every island and sub-lobe fills evenly.
    for island in islands {
        for lobe in &island.lobes {
            if iso_points.len() >= cfg.max_trees {
                break;
            }
            let jitter = Vec2::from_angle(rng.f32() * TAU) * (rng.f32() * r * 0.25);
            let seed_pt = lobe.center + Vec2::new(jitter.x, jitter.y * y_squash);
            let f = island_field(seed_pt);
            if f < ISLAND_THRESHOLD || seed_pt.length() < cfg.spawn_clear_radius {
                continue;
            }

            let iso = to_iso(seed_pt);
            let Some((gx, gy)) = to_cell(iso) else {
                continue;
            };
            if has_neighbor(&grid, &iso_points, iso, gx, gy) {
                continue;
            }

            let depth = ((f - ISLAND_THRESHOLD) / 0.75).clamp(0.0, 1.0);
            let scale = (0.90 + depth * 0.16) * rand_range(&mut rng, 0.94, 1.06);
            let idx = iso_points.len();
            iso_points.push(iso);
            placed_trees.push(PlacedProp {
                pos: seed_pt,
                scale,
                radius: 0.22 * scale,
            });
            active.push(idx);
            grid[gy * grid_w + gx] = Some(idx);
        }
    }

    const K_ATTEMPTS: usize = 30;

    while !active.is_empty() && iso_points.len() < cfg.max_trees {
        let slot = rng.usize(0..active.len());
        let base_iso = iso_points[active[slot]];
        let mut added = false;

        for _ in 0..K_ATTEMPTS {
            let angle = rng.f32() * TAU;
            let dist = (r_sq + rng.f32() * (3.0 * r_sq)).sqrt();
            let cand_iso = base_iso + Vec2::from_angle(angle) * dist;
            let cand_world = to_world(cand_iso);

            if !in_bounds(cand_world, cfg.half_extent, 0.4)
                || cand_world.length() < cfg.spawn_clear_radius
            {
                continue;
            }

            let f = island_field(cand_world);
            if f < ISLAND_THRESHOLD {
                continue;
            }
            if f < ISLAND_THRESHOLD + 0.12 && rng.f32() < 0.35 {
                continue;
            }

            let Some((gx, gy)) = to_cell(cand_iso) else {
                continue;
            };
            if has_neighbor(&grid, &iso_points, cand_iso, gx, gy) {
                continue;
            }

            let depth = ((f - ISLAND_THRESHOLD) / 0.75).clamp(0.0, 1.0);
            let scale = (0.90 + depth * 0.16) * rand_range(&mut rng, 0.94, 1.06);
            let idx = iso_points.len();
            iso_points.push(cand_iso);
            placed_trees.push(PlacedProp {
                pos: cand_world,
                scale,
                radius: 0.22 * scale,
            });
            active.push(idx);
            grid[gy * grid_w + gx] = Some(idx);
            added = true;
            break;
        }

        if !added {
            active.swap_remove(slot);
        }
    }

    placed_trees
}

/// 3. Clustered stone fields with large boulders in the core and smaller rocks on the edges,
///    plus a few tiny stray pebbles in open ground.
fn generate_stone_fields(
    cfg: &WorldGenConfig,
    islands: &[ForestIsland],
    trees: &[PlacedProp],
) -> Vec<PlacedProp> {
    let mut rng = Rng::with_seed(cfg.seed ^ SALT_ROCKS);
    let mut field_centers: Vec<(Vec2, f32)> = Vec::with_capacity(cfg.stone_field_count);

    for _ in 0..(cfg.stone_field_count * 45) {
        if field_centers.len() >= cfg.stone_field_count {
            break;
        }
        let radius = rand_range(&mut rng, cfg.stone_field_radius.0, cfg.stone_field_radius.1);
        let center = Vec2::new(
            rand_range(
                &mut rng,
                -(cfg.half_extent.x - radius),
                cfg.half_extent.x - radius,
            ),
            rand_range(
                &mut rng,
                -(cfg.half_extent.y - radius),
                cfg.half_extent.y - radius,
            ),
        );

        // Keep out of the dragon's immediate spawn and deep inside forest islands.
        if center.length() < cfg.spawn_clear_radius * 0.9 {
            continue;
        }
        if islands
            .iter()
            .any(|isl| isl.contains(center, PERSPECTIVE_Y_SQUASH))
        {
            continue;
        }
        if field_centers
            .iter()
            .any(|&(c, r)| c.distance(center) < (r + radius) * 1.15)
        {
            continue;
        }
        field_centers.push((center, radius));
    }

    let mut rocks: Vec<PlacedProp> = Vec::new();
    const BASE_ROCK_RADIUS: f32 = 0.24;

    for (center, field_radius) in field_centers {
        let count = rng.usize(cfg.stones_per_field.0..=cfg.stones_per_field.1);
        let field_angle = rng.f32() * TAU;
        let stretch_x = rand_range(&mut rng, 1.0, 1.35);
        let rot = Vec2::from_angle(field_angle);

        for i in 0..count {
            // First 1–2 rocks anchor the center as large boulders; the rest taper outward.
            let is_core = i < 2;

            for _ in 0..14 {
                let t = if is_core {
                    rand_range(&mut rng, 0.0, 0.28)
                } else {
                    rng.f32().powf(1.2)
                };

                let angle = rng.f32() * TAU;
                let local = Vec2::new(angle.cos() * stretch_x, angle.sin()) * (t * field_radius);
                let rotated = rot.rotate(local);
                let pos = center + Vec2::new(rotated.x, rotated.y * PERSPECTIVE_Y_SQUASH);

                if !in_bounds(pos, cfg.half_extent, 0.3) || pos.length() < 0.75 {
                    continue;
                }

                // Size grading: large in the middle (t -> 0), small toward the edges (t -> 1).
                let center_s =
                    rand_range(&mut rng, cfg.stone_scale_center.0, cfg.stone_scale_center.1);
                let edge_s = rand_range(&mut rng, cfg.stone_scale_edge.0, cfg.stone_scale_edge.1);
                let scale = center_s + (edge_s - center_s) * t;
                let rock_r = BASE_ROCK_RADIUS * scale;

                if overlaps_any(trees, pos, rock_r + 0.14, PERSPECTIVE_Y_SQUASH)
                    || overlaps_any(&rocks, pos, rock_r, PERSPECTIVE_Y_SQUASH)
                {
                    continue;
                }

                rocks.push(PlacedProp {
                    pos,
                    scale,
                    radius: rock_r,
                });
                break;
            }
        }
    }

    // Sparse tiny pebbles in open areas so clearings have gentle ground texture.
    for _ in 0..(cfg.stray_pebble_count * 6) {
        if rocks.len() >= cfg.stone_field_count * cfg.stones_per_field.1 + cfg.stray_pebble_count {
            break;
        }
        let pos = Vec2::new(
            rand_range(&mut rng, -cfg.half_extent.x + 0.4, cfg.half_extent.x - 0.4),
            rand_range(&mut rng, -cfg.half_extent.y + 0.4, cfg.half_extent.y - 0.4),
        );
        if pos.length() < 0.8
            || islands
                .iter()
                .any(|isl| isl.contains(pos, PERSPECTIVE_Y_SQUASH))
        {
            continue;
        }
        let scale = rand_range(&mut rng, 0.40, 0.62);
        let rock_r = BASE_ROCK_RADIUS * scale;
        if overlaps_any(trees, pos, rock_r + 0.15, PERSPECTIVE_Y_SQUASH)
            || overlaps_any(&rocks, pos, rock_r + 0.35, PERSPECTIVE_Y_SQUASH)
        {
            continue;
        }
        rocks.push(PlacedProp {
            pos,
            scale,
            radius: rock_r,
        });
    }

    rocks
}

/// 4. Place most branches tucked in rings under trees, plus a few near forest rims.
fn generate_branches(
    cfg: &WorldGenConfig,
    trees: &[PlacedProp],
    rocks: &[PlacedProp],
) -> Vec<PlacedProp> {
    let mut rng = Rng::with_seed(cfg.seed ^ SALT_BRANCHES);
    let mut branches: Vec<PlacedProp> = Vec::new();
    let r_in_sq = cfg.branch_ring.0 * cfg.branch_ring.0;
    let r_out_sq = cfg.branch_ring.1 * cfg.branch_ring.1;

    // Under-tree branches.
    for tree in trees {
        let count = rng.usize(cfg.branches_per_tree.0..=cfg.branches_per_tree.1);
        for _ in 0..count {
            for _ in 0..8 {
                let angle = rng.f32() * TAU;
                let dist = (r_in_sq + rng.f32() * (r_out_sq - r_in_sq)).sqrt();
                let pos = tree.pos
                    + Vec2::new(
                        angle.cos() * dist,
                        angle.sin() * dist * PERSPECTIVE_Y_SQUASH,
                    );

                if !in_bounds(pos, cfg.half_extent, 0.3) {
                    continue;
                }
                let scale = rand_range(&mut rng, 0.78, 1.12);
                let br = 0.16 * scale;
                if overlaps_any(rocks, pos, br + 0.05, PERSPECTIVE_Y_SQUASH)
                    || overlaps_any(&branches, pos, br + 0.10, PERSPECTIVE_Y_SQUASH)
                {
                    continue;
                }
                branches.push(PlacedProp {
                    pos,
                    scale,
                    radius: br,
                });
                break;
            }
        }
    }

    // A few stray wind-blown branches just outside tree canopies.
    if !trees.is_empty() {
        for _ in 0..cfg.stray_branch_count {
            let tree = trees[rng.usize(0..trees.len())];
            for _ in 0..8 {
                let angle = rng.f32() * TAU;
                let dist = rand_range(&mut rng, cfg.branch_ring.1 + 0.15, cfg.branch_ring.1 + 1.1);
                let pos = tree.pos
                    + Vec2::new(
                        angle.cos() * dist,
                        angle.sin() * dist * PERSPECTIVE_Y_SQUASH,
                    );
                if !in_bounds(pos, cfg.half_extent, 0.3) || pos.length() < 0.7 {
                    continue;
                }
                let scale = rand_range(&mut rng, 0.70, 1.0);
                let br = 0.16 * scale;
                if overlaps_any(rocks, pos, br + 0.08, PERSPECTIVE_Y_SQUASH)
                    || overlaps_any(&branches, pos, br + 0.15, PERSPECTIVE_Y_SQUASH)
                {
                    continue;
                }
                branches.push(PlacedProp {
                    pos,
                    scale,
                    radius: br,
                });
                break;
            }
        }
    }

    branches
}
