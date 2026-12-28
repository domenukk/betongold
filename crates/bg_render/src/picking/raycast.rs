//! Exact 3D ray-AABB building picking, world-space mesh bounding box resolution (respecting
//! cardinal road-facing yaw), roof-peak elevation lookup, and `y = GROUND_Y_M` tile fallback.

use bevy::prelude::*;
use bg_kernel::{
    Building, BuildingId, BuildingKind, CityGrid, GRID_SIZE_U8, GROUND_Y_M, SIDEWALK_CURB_M,
    SimState, TILE_SIZE_M, TileCoord, ToolMode, tile_center_world,
};

use crate::{
    materials::ForgeMeshCatalog,
    world::{asset_for_building, building_yaw_rad, roof_y_for_building},
};

/// Horizontal forgiveness padding (`m`) added to each side of a building's 3D picking AABB.
pub const PICK_HORIZONTAL_PAD_M: f32 = 0.08;

/// Maximum ray distance (`m`) accepted for cursor picking against buildings or the ground plane.
pub const MAX_PICK_DISTANCE_M: f32 = 360.0;

/// Minimum picking AABB height (`m`) ensuring low kiosks remain effortless to click.
const MIN_PICK_HEIGHT_M: f32 = 3.5;

/// World-space vertical offset (`m`) applied to every spawned building root entity.
const BUILDING_BASE_Y_M: f32 = GROUND_Y_M + SIDEWALK_CURB_M * 0.45;

/// Axis-aligned bounding box in world meters for exact 3D building ray picking.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldAabb {
    /// Minimum world-space corner `(min_x, min_y, min_z)`.
    pub min: Vec3,
    /// Maximum world-space corner `(max_x, max_y, max_z)`.
    pub max: Vec3,
}

/// Result of intersecting a cursor ray against non-road buildings and the ground plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PickHit {
    /// Hit building origin tile, or the intersected ground tile when no building was hit.
    pub tile: TileCoord,
    /// Hit non-road building identifier when a 3D building AABB was intersected.
    pub building_id: Option<BuildingId>,
    /// `true` when the ray struck a building's 3D AABB rather than `y = GROUND_Y_M`.
    pub is_building_hit: bool,
}

struct SlabAxis {
    origin: f32,
    dir: f32,
    min: f32,
    max: f32,
}

struct RotatedFootprint {
    offset_x: f32,
    offset_z: f32,
    half_x: f32,
    half_z: f32,
    max_y: f32,
}

#[derive(Clone, Copy)]
struct ClosestBuildingHit {
    t: f32,
    id: BuildingId,
    tile: TileCoord,
}

/// Intersects `ray` with the axis-aligned box `[min, max]` using a branch-safe slab method.
///
/// Handles zero or near-zero ray direction components cleanly without dividing by zero or
/// producing `NaN`. Returns `Some(t_enter.max(0.0))` when `t_exit >= 0.0 && t_enter <= t_exit`.
#[must_use]
pub fn ray_intersect_aabb(ray: Ray3d, min: Vec3, max: Vec3) -> Option<f32> {
    let dir = ray.direction.as_vec3();
    if !ray.origin.is_finite() || !dir.is_finite() || !min.is_finite() || !max.is_finite() {
        return None;
    }
    let axes = [
        SlabAxis {
            origin: ray.origin.x,
            dir: dir.x,
            min: min.x,
            max: max.x,
        },
        SlabAxis {
            origin: ray.origin.y,
            dir: dir.y,
            min: min.y,
            max: max.y,
        },
        SlabAxis {
            origin: ray.origin.z,
            dir: dir.z,
            min: min.z,
            max: max.z,
        },
    ];

    let mut t_enter = f32::NEG_INFINITY;
    let mut t_exit = f32::INFINITY;
    for axis in axes {
        if axis.dir.abs() <= 1.0e-8 {
            if axis.origin < axis.min || axis.origin > axis.max {
                return None;
            }
            continue;
        }
        let inv_d = axis.dir.recip();
        let t0 = (axis.min - axis.origin) * inv_d;
        let t1 = (axis.max - axis.origin) * inv_d;
        t_enter = t_enter.max(t0.min(t1));
        t_exit = t_exit.min(t0.max(t1));
    }

    if t_exit >= 0.0 && t_enter <= t_exit {
        Some(t_enter.max(0.0))
    } else {
        None
    }
}

/// Returns the world-space roof peak `Y` elevation (`m`) of `bldg` from its cached mesh bounds
/// (falling back to [`roof_y_for_building`] if no mesh entry exists).
#[must_use]
pub fn building_roof_top_y(bldg: &Building, catalog: &ForgeMeshCatalog) -> f32 {
    let local_top = asset_for_building(bldg)
        .and_then(|id| catalog.get(id))
        .map_or_else(
            || roof_y_for_building(bldg.kind, bldg.luxury),
            |cached| cached.aabb_max[1],
        );
    BUILDING_BASE_Y_M + local_top.max(0.0)
}

/// Computes the exact world-space 3D picking [`WorldAabb`] for `bldg`, swapping X/Z extents
/// when rotated by `±PI/2` and adding [`PICK_HORIZONTAL_PAD_M`] horizontal forgiveness padding.
#[must_use]
pub fn building_world_aabb(
    bldg: &Building,
    grid: &CityGrid,
    catalog: &ForgeMeshCatalog,
) -> WorldAabb {
    let center = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
    let fp = asset_for_building(bldg)
        .and_then(|id| catalog.get(id))
        .map_or_else(
            || RotatedFootprint {
                offset_x: 0.0,
                offset_z: 0.0,
                half_x: f32::from(bldg.w) * TILE_SIZE_M * 0.5,
                half_z: f32::from(bldg.h) * TILE_SIZE_M * 0.5,
                max_y: (BUILDING_BASE_Y_M + roof_y_for_building(bldg.kind, bldg.luxury))
                    .max(MIN_PICK_HEIGHT_M),
            },
            |cached| {
                let center_offset_x = f32::midpoint(cached.aabb_min[0], cached.aabb_max[0]);
                let center_offset_z = f32::midpoint(cached.aabb_min[2], cached.aabb_max[2]);
                let half_x = (cached.aabb_max[0] - cached.aabb_min[0]).abs() * 0.5;
                let half_z = (cached.aabb_max[2] - cached.aabb_min[2]).abs() * 0.5;
                let yaw = building_yaw_rad(bldg, grid);
                let sin_y = yaw.sin();
                let cos_y = yaw.cos();
                let max_y = (BUILDING_BASE_Y_M + cached.aabb_max[1]).max(MIN_PICK_HEIGHT_M);
                if sin_y.abs() > 0.5 {
                    let s = sin_y.signum();
                    RotatedFootprint {
                        offset_x: center_offset_z * s,
                        offset_z: -center_offset_x * s,
                        half_x: half_z,
                        half_z: half_x,
                        max_y,
                    }
                } else if cos_y < 0.0 {
                    RotatedFootprint {
                        offset_x: -center_offset_x,
                        offset_z: -center_offset_z,
                        half_x,
                        half_z,
                        max_y,
                    }
                } else {
                    RotatedFootprint {
                        offset_x: center_offset_x,
                        offset_z: center_offset_z,
                        half_x,
                        half_z,
                        max_y,
                    }
                }
            },
        );

    let pad = PICK_HORIZONTAL_PAD_M;
    let cx = center.x + fp.offset_x;
    let cz = center.z + fp.offset_z;
    WorldAabb {
        min: Vec3::new(cx - fp.half_x - pad, GROUND_Y_M, cz - fp.half_z - pad),
        max: Vec3::new(cx + fp.half_x + pad, fp.max_y, cz + fp.half_z + pad),
    }
}

/// Converts a world-space point `(world_x, world_z)` into a [`TileCoord`] if inside `[0, 64) m`.
#[must_use]
pub fn world_xz_to_tile(world_x: f32, world_z: f32) -> Option<TileCoord> {
    if !world_x.is_finite() || !world_z.is_finite() || world_x < 0.0 || world_z < 0.0 {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "world_x is checked non-negative and bounds-tested against GRID_SIZE_U8"
    )]
    let tx = (world_x / TILE_SIZE_M).floor() as i32;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "world_z is checked non-negative and bounds-tested against GRID_SIZE_U8"
    )]
    let tz = (world_z / TILE_SIZE_M).floor() as i32;
    if tx < 0 || tz < 0 || tx >= i32::from(GRID_SIZE_U8) || tz >= i32::from(GRID_SIZE_U8) {
        return None;
    }
    Some(TileCoord::new(
        u8::try_from(tx).unwrap_or(0),
        u8::try_from(tz).unwrap_or(0),
    ))
}

/// Picks the closest non-road building's 3D [`WorldAabb`] hit for `Inspect`, `MergeBlock`, or
/// `Demolish` tools, falling back to `y = GROUND_Y_M` when all buildings are missed (or directly
/// for `Build*` placement tools).
#[must_use]
pub fn ray_pick_building_or_tile(
    ray: Ray3d,
    sim: &SimState,
    catalog: &ForgeMeshCatalog,
) -> Option<PickHit> {
    let test_buildings_first = matches!(
        sim.active_tool,
        ToolMode::Inspect | ToolMode::MergeBlock | ToolMode::Demolish
    );
    if test_buildings_first {
        let mut best: Option<ClosestBuildingHit> = None;
        for bldg in &sim.grid.buildings {
            if bldg.kind == BuildingKind::Road {
                continue;
            }
            let aabb = building_world_aabb(bldg, &sim.grid, catalog);
            let Some(t) = ray_intersect_aabb(ray, aabb.min, aabb.max) else {
                continue;
            };
            if t < 0.0 || t >= MAX_PICK_DISTANCE_M {
                continue;
            }
            let replace = match best {
                None => true,
                Some(prev) => {
                    t < prev.t - 1.0e-5 || ((t - prev.t).abs() <= 1.0e-5 && bldg.id.0 < prev.id.0)
                }
            };
            if replace {
                best = Some(ClosestBuildingHit {
                    t,
                    id: bldg.id,
                    tile: TileCoord::new(bldg.x, bldg.z),
                });
            }
        }
        if let Some(hit) = best {
            return Some(PickHit {
                tile: hit.tile,
                building_id: Some(hit.id),
                is_building_hit: true,
            });
        }
    }

    let dir_y = ray.direction.y;
    if dir_y.abs() <= 1.0e-4 {
        return None;
    }
    let t_ground = (GROUND_Y_M - ray.origin.y) / dir_y;
    if t_ground > 0.25 && t_ground < MAX_PICK_DISTANCE_M {
        let hit_pt = ray.origin + ray.direction * t_ground;
        world_xz_to_tile(hit_pt.x, hit_pt.z).map(|tile| PickHit {
            tile,
            building_id: None,
            is_building_hit: false,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use bg_kernel::Archetype;

    use super::*;

    fn test_catalog() -> ForgeMeshCatalog {
        let mut meshes = Assets::<Mesh>::default();
        ForgeMeshCatalog::build_all(&mut meshes)
    }

    #[test]
    fn ray_intersect_aabb_handles_zero_directions_and_inside_origin() {
        let min = Vec3::new(-1.0, 0.0, -2.0);
        let max = Vec3::new(1.0, 4.0, 2.0);

        let hit_x = Ray3d::new(Vec3::new(-5.0, 2.0, 0.5), Dir3::X);
        assert!((ray_intersect_aabb(hit_x, min, max).expect("axis hit") - 4.0).abs() < 1.0e-5);

        let miss_x = Ray3d::new(Vec3::new(-5.0, 5.0, 0.5), Dir3::X);
        assert_eq!(ray_intersect_aabb(miss_x, min, max), None);

        let away_x = Ray3d::new(Vec3::new(-5.0, 2.0, 0.5), Dir3::NEG_X);
        assert_eq!(ray_intersect_aabb(away_x, min, max), None);

        let inside = Ray3d::new(Vec3::new(0.0, 1.0, 0.0), Dir3::NEG_Y);
        assert_eq!(ray_intersect_aabb(inside, min, max), Some(0.0));
    }

    #[test]
    fn ray_pick_hits_building_roof_before_ground_tile_behind() {
        let catalog = test_catalog();
        let mut sim = SimState::new_game(Archetype::RentShark, 2027);
        sim.active_tool = ToolMode::Inspect;

        let altbau = sim
            .grid
            .building_at(6, 6)
            .cloned()
            .expect("starter Altbau at (6, 6)");
        let aabb = building_world_aabb(&altbau, &sim.grid, &catalog);
        assert!(
            aabb.max.y >= 5.8,
            "starter Altbau AABB max.y={} must cover 5.8 m roof click",
            aabb.max.y
        );

        // Oblique 42° downward ray piercing the roof at y = 5.8 m above (6, 6) center (26, 26),
        // whose y = 0.0 ground plane intersection falls behind it on tile (5, 4).
        let roof_pt = Vec3::new(26.0, 5.8, 26.0);
        let pitch_rad = 42.0_f32.to_radians();
        let horiz_to_ground = Vec2::new(-2.1, -6.08).normalize();
        let dir_vec = Vec3::new(
            horiz_to_ground.x * pitch_rad.cos(),
            -pitch_rad.sin(),
            horiz_to_ground.y * pitch_rad.cos(),
        );
        let dir = Dir3::new(dir_vec).expect("unit ray direction");
        let origin = roof_pt - dir.as_vec3() * 24.0;
        let ray = Ray3d::new(origin, dir);

        let t_ground = (GROUND_Y_M - ray.origin.y) / ray.direction.y;
        let ground_pt = ray.origin + ray.direction * t_ground;
        assert_eq!(
            world_xz_to_tile(ground_pt.x, ground_pt.z),
            Some(TileCoord::new(5, 4))
        );

        let hit = ray_pick_building_or_tile(ray, &sim, &catalog).expect("roof ray hit");
        assert!(hit.is_building_hit);
        assert_eq!(hit.building_id, Some(altbau.id));
        assert_eq!(hit.tile, TileCoord::new(6, 6));

        // Build tools bypass 3D building AABBs so placement targets the ground plane behind.
        sim.active_tool = ToolMode::BuildNeubau;
        let build_hit = ray_pick_building_or_tile(ray, &sim, &catalog).expect("ground hit");
        assert!(!build_hit.is_building_hit);
        assert_eq!(build_hit.building_id, None);
        assert_eq!(build_hit.tile, TileCoord::new(5, 4));
    }

    #[test]
    fn ray_pick_prefers_closer_overlapping_building() {
        let catalog = test_catalog();
        let mut sim = SimState::new_game(Archetype::RentShark, 2027);
        sim.active_tool = ToolMode::Inspect;

        let b_west = sim
            .grid
            .building_at(6, 6)
            .cloned()
            .expect("starter Altbau at (6, 6)");
        let b_east = sim
            .grid
            .building_at(7, 6)
            .cloned()
            .expect("neighbor Altbau at (7, 6)");

        let ray_from_east = Ray3d::new(Vec3::new(34.0, 3.0, 26.0), Dir3::NEG_X);
        let hit_east = ray_pick_building_or_tile(ray_from_east, &sim, &catalog).expect("east hit");
        assert!(hit_east.is_building_hit);
        assert_eq!(hit_east.building_id, Some(b_east.id));
        assert_eq!(hit_east.tile, TileCoord::new(7, 6));

        let ray_from_west = Ray3d::new(Vec3::new(22.0, 3.0, 26.0), Dir3::X);
        let hit_west = ray_pick_building_or_tile(ray_from_west, &sim, &catalog).expect("west hit");
        assert!(hit_west.is_building_hit);
        assert_eq!(hit_west.building_id, Some(b_west.id));
        assert_eq!(hit_west.tile, TileCoord::new(6, 6));
    }
}
