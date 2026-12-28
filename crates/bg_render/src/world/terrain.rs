//! Static `16×16` Berlin terrain: sunlit courtyard/garden empty lots, seamless sandstone
//! sidewalks, lush gravel-path parks with timber benches & `ParkFountain`, Spree embankments
//! with coping & cast-iron railings, `QuayPier` waterfront docks, roads with tram tracks &
//! crosswalks, and both bridges.

use bevy::{light::NotShadowCaster, prelude::*};
use bg_forge::{AssetMeshId, QUAY_PIER_EMBED_Y_M, SPREE_BRIDGE_EMBED_Y_M};
use bg_kernel::{
    BuildingKind, COPING_Y_M, CityGrid, GRID_SIZE_U8, GROUND_Y_M, HERO_BRIDGE_X, RATHAUS_ORIGIN_X,
    RATHAUS_ORIGIN_Z, RIVERBED_Y_M, SIDEWALK_CURB_M, TILE_SIZE_M, TRAM_BRIDGE_X, TerrainKind,
    WORLD_SIZE_M, is_spree_channel, spree_north_row, tile_index,
};

use crate::{
    materials::{
        BerlinMaterialPalette, ForgeMeshCatalog, SpawnMeshStyle, spawn_contact_ao_quad,
        spawn_forge_mesh_children,
    },
    world::mesh_util::{BoxSpec, MeshBatch, build_spree_water_mesh},
};

#[derive(Debug, Clone, Copy)]
struct TileRect {
    x0: f32,
    z0: f32,
    x1: f32,
    z1: f32,
}

/// Marker component for static terrain/bridge entities rebuilt whenever the road or lot layout changes.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct TerrainScopedEntity;

/// Marker component for the one-shot static Spree water + riverbed + outer horizon ring.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct StaticRiverEntity;

#[derive(Debug, Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Four cardinal compass neighbor flags are clearer than raw bitmasks"
)]
struct RoadNeighbors {
    north: bool,
    south: bool,
    east: bool,
    west: bool,
}

impl RoadNeighbors {
    fn count(self) -> u8 {
        u8::from(self.north) + u8::from(self.south) + u8::from(self.east) + u8::from(self.west)
    }

    fn is_straight_ns(self) -> bool {
        self.count() == 2 && self.north && self.south
    }

    fn is_straight_ew(self) -> bool {
        self.count() == 2 && self.east && self.west
    }
}

fn is_road_or_bridge(grid: &CityGrid, x: i16, z: i16) -> bool {
    let (Ok(ux), Ok(uz)) = (u8::try_from(x), u8::try_from(z)) else {
        // Treat edge-aligned outer horizon avenues as continuing connections (zero dead-end stubs!).
        if x < 0 || x >= i16::from(GRID_SIZE_U8) {
            return matches!(z, 3 | 7 | 13);
        }
        if z < 0 || z >= i16::from(GRID_SIZE_U8) {
            return matches!(x, 2 | 5 | 12 | 14 | 17);
        }
        return false;
    };
    let Some(idx) = tile_index(ux, uz) else {
        return false;
    };
    let Some(cell) = grid.tiles.get(idx) else {
        return false;
    };
    if cell.terrain == TerrainKind::Bridge {
        return true;
    }
    let Some(bid) = cell.building_id else {
        return false;
    };
    grid.buildings
        .iter()
        .find(|b| b.id == bid)
        .is_some_and(|b| b.kind == BuildingKind::Road)
}

fn road_neighbors(grid: &CityGrid, x: u8, z: u8) -> RoadNeighbors {
    let ix = i16::from(x);
    let iz = i16::from(z);
    RoadNeighbors {
        north: is_road_or_bridge(grid, ix, iz - 1),
        south: is_road_or_bridge(grid, ix, iz + 1),
        east: is_road_or_bridge(grid, ix + 1, iz),
        west: is_road_or_bridge(grid, ix - 1, iz),
    }
}

fn is_water_at(x: i16, z: i16) -> bool {
    let col = if x < 0 {
        0_u8
    } else if x >= i16::from(GRID_SIZE_U8) {
        GRID_SIZE_U8 - 1
    } else {
        u8::try_from(x).unwrap_or(0)
    };
    let north = i16::from(spree_north_row(col));
    z == north || z == north + 1
}

/// Spawns the continuous Spree river water ribbon and deep dark riverbed slab once at startup.
pub fn spawn_static_river(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
) {
    let water_mesh = meshes.add(build_spree_water_mesh());
    commands.spawn((
        StaticRiverEntity,
        Mesh3d(water_mesh),
        MeshMaterial3d(palette.spree_water.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));

    let mut bed = MeshBatch::with_capacity(8, 12);
    bed.push_top_quad(-296.0, 360.0, 30.0, 58.0, RIVERBED_Y_M, 8.0);
    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(bed.into_mesh(false))),
        MeshMaterial3d(palette.riverbed.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
}

struct TerrainBatches {
    sidewalk: MeshBatch,
    asphalt: MeshBatch,
    park: MeshBatch,
    courtyard_grass: MeshBatch,
    courtyard_curb: MeshBatch,
    park_gravel: MeshBatch,
    bench_wood: MeshBatch,
    embankment: MeshBatch,
    waterline: MeshBatch,
    coping: MeshBatch,
    railing: MeshBatch,
    marking: MeshBatch,
    rail: MeshBatch,
    groove: MeshBatch,
    bridge_stone: MeshBatch,
}

impl TerrainBatches {
    fn new() -> Self {
        Self {
            sidewalk: MeshBatch::with_capacity(4096, 6144),
            asphalt: MeshBatch::with_capacity(2048, 3072),
            park: MeshBatch::with_capacity(1024, 1536),
            courtyard_grass: MeshBatch::with_capacity(1024, 1536),
            courtyard_curb: MeshBatch::with_capacity(1024, 1536),
            park_gravel: MeshBatch::with_capacity(1024, 1536),
            bench_wood: MeshBatch::with_capacity(256, 384),
            embankment: MeshBatch::with_capacity(1024, 1536),
            waterline: MeshBatch::with_capacity(512, 768),
            coping: MeshBatch::with_capacity(1024, 1536),
            railing: MeshBatch::with_capacity(2048, 3072),
            marking: MeshBatch::with_capacity(2048, 3072),
            rail: MeshBatch::with_capacity(1024, 1536),
            groove: MeshBatch::with_capacity(1024, 1536),
            bridge_stone: MeshBatch::with_capacity(1024, 1536),
        }
    }
}

/// Computes a deterministic fingerprint of terrain, roads, and empty-vs-occupied buildable lots.
#[must_use]
pub fn compute_terrain_fingerprint(grid: &CityGrid) -> u64 {
    let mut hash = crate::config::FNV1A_OFFSET_BASIS;
    for (idx, cell) in grid.tiles.iter().enumerate() {
        let t_tag = match cell.terrain {
            TerrainKind::Land => 1_u64,
            TerrainKind::Water => 2_u64,
            TerrainKind::Bridge => 3_u64,
            TerrainKind::Park => 4_u64,
            TerrainKind::Landmark => 5_u64,
            TerrainKind::Reserve => 6_u64,
        };
        let occupied = cell.building_id.is_some();
        let is_road = cell.building_id.is_some_and(|bid| {
            grid.buildings
                .iter()
                .find(|b| b.id == bid)
                .is_some_and(|b| b.kind == BuildingKind::Road)
        });
        let bits =
            t_tag | (u64::from(is_road) << 4) | (u64::from(occupied) << 5) | ((idx as u64) << 8);
        hash = crate::config::fnv1a_mix_u64(hash, bits);
    }
    hash
}

/// Rebuilds all `16×16` base terrain tiles, garden plots, roads, parks, embankments, piers, and bridges.
pub fn rebuild_terrain(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    let mut b = TerrainBatches::new();

    for tz in 0..GRID_SIZE_U8 {
        for tx in 0..GRID_SIZE_U8 {
            let Some(idx) = tile_index(tx, tz) else {
                continue;
            };
            let Some(cell) = grid.tiles.get(idx) else {
                continue;
            };
            if is_spree_channel(tx, tz) {
                continue;
            }
            let x0 = f32::from(tx) * TILE_SIZE_M;
            let z0 = f32::from(tz) * TILE_SIZE_M;
            let rect = TileRect {
                x0,
                z0,
                x1: x0 + TILE_SIZE_M,
                z1: z0 + TILE_SIZE_M,
            };
            let has_road = cell.building_id.is_some_and(|bid| {
                grid.buildings
                    .iter()
                    .find(|bl| bl.id == bid)
                    .is_some_and(|bl| bl.kind == BuildingKind::Road)
            });

            if has_road {
                append_road_tile(&mut b, grid, tx, tz, rect);
            } else if cell.terrain == TerrainKind::Reserve {
                // Rendered by `world::reserve::spawn_landmark_reserve`.
            } else if cell.terrain == TerrainKind::Park {
                append_park_tile(&mut b, grid, tx, tz, rect);
            } else if cell.terrain == TerrainKind::Land && cell.building_id.is_none() {
                append_empty_garden_lot(&mut b, grid, tx, tz, rect);
            } else {
                b.sidewalk.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(rect.x0, GROUND_Y_M - 0.15, rect.z0),
                    max: Vec3::new(rect.x1, SIDEWALK_CURB_M * 0.45, rect.z1),
                    uv_scale: 2.4,
                });
            }

            append_embankments_if_waterfront(&mut b, grid, tx, tz, rect, has_road);
        }
    }

    let has_east_bridge = grid
        .tile(17, spree_north_row(17))
        .is_some_and(|c| c.terrain == TerrainKind::Bridge);
    append_horizon_embankments(&mut b);
    append_tram_bridge(&mut b);
    if has_east_bridge {
        append_east_bridge(&mut b);
    }
    spawn_terrain_batches(commands, meshes, palette, b);
    spawn_hero_bridge_and_bridge_deck(commands, palette, catalog);
    spawn_plaza_fountain_and_quay_piers(commands, palette, catalog);
}

fn is_empty_buildable_land(grid: &CityGrid, x: i16, z: i16) -> bool {
    let (Ok(ux), Ok(uz)) = (u8::try_from(x), u8::try_from(z)) else {
        return false;
    };
    tile_index(ux, uz)
        .and_then(|idx| grid.tiles.get(idx))
        .is_some_and(|c| c.terrain == TerrainKind::Land && c.building_id.is_none())
}

fn append_empty_garden_lot(b: &mut TerrainBatches, grid: &CityGrid, tx: u8, tz: u8, r: TileRect) {
    // Seamlessly merge adjacent empty buildable Land tiles into lush soft meadow lots (no waffle grid!).
    let base_top = SIDEWALK_CURB_M * 0.45;
    let ix = i16::from(tx);
    let iz = i16::from(tz);
    let jn = is_empty_buildable_land(grid, ix, iz - 1);
    let js = is_empty_buildable_land(grid, ix, iz + 1);
    let je = is_empty_buildable_land(grid, ix + 1, iz);
    let jw = is_empty_buildable_land(grid, ix - 1, iz);
    let edge = 0.24_f32;
    let gx0 = if jw { r.x0 } else { r.x0 + edge };
    let gx1 = if je { r.x1 } else { r.x1 - edge };
    let gz0 = if jn { r.z0 } else { r.z0 + edge };
    let gz1 = if js { r.z1 } else { r.z1 - edge };

    b.courtyard_grass
        .push_top_quad(gx0, gx1, gz0, gz1, base_top + 0.018, 2.4);
    if !jw {
        b.sidewalk.push_box_no_bottom(BoxSpec {
            min: Vec3::new(r.x0, GROUND_Y_M - 0.15, r.z0),
            max: Vec3::new(r.x0 + edge, base_top + 0.012, r.z1),
            uv_scale: 2.4,
        });
    }
    if !je {
        b.sidewalk.push_box_no_bottom(BoxSpec {
            min: Vec3::new(r.x1 - edge, GROUND_Y_M - 0.15, r.z0),
            max: Vec3::new(r.x1, base_top + 0.012, r.z1),
            uv_scale: 2.4,
        });
    }
    if !jn {
        b.sidewalk.push_box_no_bottom(BoxSpec {
            min: Vec3::new(r.x0, GROUND_Y_M - 0.15, r.z0),
            max: Vec3::new(r.x1, base_top + 0.012, r.z0 + edge),
            uv_scale: 2.4,
        });
    }
    if !js {
        b.sidewalk.push_box_no_bottom(BoxSpec {
            min: Vec3::new(r.x0, GROUND_Y_M - 0.15, r.z1 - edge),
            max: Vec3::new(r.x1, base_top + 0.012, r.z1),
            uv_scale: 2.4,
        });
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Flat declarative road tile asphalt, curb, crosswalk, and tram-rail batching"
)]
fn append_road_tile(b: &mut TerrainBatches, grid: &CityGrid, tx: u8, tz: u8, r: TileRect) {
    let x0 = r.x0;
    let z0 = r.z0;
    let x1 = r.x1;
    let z1 = r.z1;
    let n = road_neighbors(grid, tx, tz);
    let curb_w = 0.52_f32;
    let road_y = GROUND_Y_M + 0.02;
    let curb_top = SIDEWALK_CURB_M;

    b.asphalt.push_top_quad(x0, x1, z0, z1, road_y, 2.4);

    let corners = [
        [x0, x0 + curb_w, z0, z0 + curb_w],
        [x1 - curb_w, x1, z0, z0 + curb_w],
        [x0, x0 + curb_w, z1 - curb_w, z1],
        [x1 - curb_w, x1, z1 - curb_w, z1],
    ];
    for c in corners {
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(c[0], road_y - 0.05, c[2]),
            max: Vec3::new(c[1], curb_top, c[3]),
            uv_scale: 4.0,
        });
    }
    if !n.north {
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x0 + curb_w, road_y - 0.05, z0),
            max: Vec3::new(x1 - curb_w, curb_top, z0 + curb_w),
            uv_scale: 4.0,
        });
    }
    if !n.south {
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x0 + curb_w, road_y - 0.05, z1 - curb_w),
            max: Vec3::new(x1 - curb_w, curb_top, z1),
            uv_scale: 4.0,
        });
    }
    if !n.west {
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x0, road_y - 0.05, z0 + curb_w),
            max: Vec3::new(x0 + curb_w, curb_top, z1 - curb_w),
            uv_scale: 4.0,
        });
    }
    if !n.east {
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x1 - curb_w, road_y - 0.05, z0 + curb_w),
            max: Vec3::new(x1, curb_top, z1 - curb_w),
            uv_scale: 4.0,
        });
    }

    let mark_y = road_y + 0.018;
    let cx = f32::midpoint(x0, x1);
    let cz = f32::midpoint(z0, z1);
    let count = n.count();
    let has_ns_tram = (tx == HERO_BRIDGE_X || tx == TRAM_BRIDGE_X) && (n.north || n.south);
    let has_ew_tram = matches!(tz, 3 | 7 | 13) && (n.east || n.west);

    if n.is_straight_ns() || (count == 1 && (n.north || n.south)) {
        b.marking
            .push_top_quad(cx - 0.036, cx + 0.036, z0 + 0.50, z0 + 1.48, mark_y, 1.0);
        b.marking
            .push_top_quad(cx - 0.036, cx + 0.036, z0 + 2.50, z0 + 3.48, mark_y, 1.0);
    } else if n.is_straight_ew() || (count == 1 && (n.east || n.west)) {
        b.marking
            .push_top_quad(x0 + 0.50, x0 + 1.48, cz - 0.036, cz + 0.036, mark_y, 1.0);
        b.marking
            .push_top_quad(x0 + 2.50, x0 + 3.48, cz - 0.036, cz + 0.036, mark_y, 1.0);
    } else if count >= 3 {
        append_crosswalk_stripes(b, n, x0, z0, x1, z1, mark_y, has_ns_tram, has_ew_tram);
    }

    // Crisp non-overlapping tram rails seated in distinct vertical strata (zero Z-fighting at 90° crossings).
    let groove_ew_y = mark_y + 0.008;
    let rail_ew_y = mark_y + 0.014;
    let groove_ns_y = mark_y + 0.011;
    let rail_ns_y = mark_y + 0.018;
    if has_ns_tram {
        for offset in [-0.42_f32, 0.42] {
            b.groove.push_top_quad(
                cx + offset - 0.052,
                cx + offset + 0.052,
                z0,
                z1,
                groove_ns_y,
                1.0,
            );
            b.rail.push_top_quad(
                cx + offset - 0.022,
                cx + offset + 0.022,
                z0,
                z1,
                rail_ns_y,
                1.0,
            );
        }
    }
    if has_ew_tram {
        for offset in [-0.42_f32, 0.42] {
            b.groove.push_top_quad(
                x0,
                x1,
                cz + offset - 0.052,
                cz + offset + 0.052,
                groove_ew_y,
                1.0,
            );
            b.rail.push_top_quad(
                x0,
                x1,
                cz + offset - 0.022,
                cz + offset + 0.022,
                rail_ew_y,
                1.0,
            );
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "Flat crosswalk helper skipping tram-track slots cleanly"
)]
fn append_crosswalk_stripes(
    b: &mut TerrainBatches,
    n: RoadNeighbors,
    x0: f32,
    z0: f32,
    x1: f32,
    z1: f32,
    y: f32,
    has_ns_tram: bool,
    has_ew_tram: bool,
) {
    let offsets = [0.88_f32, 1.44, 2.00, 2.56, 3.12];
    let clears_rail = |off: f32| (off - 1.58).abs() > 0.24 && (off - 2.42).abs() > 0.24;
    if n.north {
        for off in offsets {
            if has_ns_tram && !clears_rail(off) {
                continue;
            }
            b.marking.push_top_quad(
                x0 + off - 0.13,
                x0 + off + 0.13,
                z0 + 0.12,
                z0 + 0.60,
                y,
                1.0,
            );
        }
    }
    if n.south {
        for off in offsets {
            if has_ns_tram && !clears_rail(off) {
                continue;
            }
            b.marking.push_top_quad(
                x0 + off - 0.13,
                x0 + off + 0.13,
                z1 - 0.60,
                z1 - 0.12,
                y,
                1.0,
            );
        }
    }
    if n.west {
        for off in offsets {
            if has_ew_tram && !clears_rail(off) {
                continue;
            }
            b.marking.push_top_quad(
                x0 + 0.12,
                x0 + 0.60,
                z0 + off - 0.13,
                z0 + off + 0.13,
                y,
                1.0,
            );
        }
    }
    if n.east {
        for off in offsets {
            if has_ew_tram && !clears_rail(off) {
                continue;
            }
            b.marking.push_top_quad(
                x1 - 0.60,
                x1 - 0.12,
                z0 + off - 0.13,
                z0 + off + 0.13,
                y,
                1.0,
            );
        }
    }
}

fn is_mergeable_lawn_park(grid: &CityGrid, x: i16, z: i16) -> bool {
    let (Ok(ux), Ok(uz)) = (u8::try_from(x), u8::try_from(z)) else {
        return false;
    };
    let is_plaza =
        (ux == RATHAUS_ORIGIN_X || ux == RATHAUS_ORIGIN_X + 1) && uz == RATHAUS_ORIGIN_Z + 2;
    if is_plaza {
        return false;
    }
    tile_index(ux, uz)
        .and_then(|idx| grid.tiles.get(idx))
        .is_some_and(|c| c.terrain == TerrainKind::Park)
}

#[expect(
    clippy::too_many_lines,
    reason = "Flat declarative park tile seamless lawn, curb, gravel, bench, and bollard batching"
)]
fn append_park_tile(b: &mut TerrainBatches, grid: &CityGrid, tx: u8, tz: u8, r: TileRect) {
    let is_rathaus_plaza =
        (tx == RATHAUS_ORIGIN_X || tx == RATHAUS_ORIGIN_X + 1) && tz == RATHAUS_ORIGIN_Z + 2;
    let curb_top = SIDEWALK_CURB_M * 0.85;

    if is_rathaus_plaza {
        // Seamless grand warm cream gravel Rathaus forecourt plaza hosting the ParkFountain.
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(r.x0, GROUND_Y_M - 0.15, r.z0),
            max: Vec3::new(r.x1, curb_top, r.z1),
            uv_scale: 4.0,
        });
        let left_in = if tx == RATHAUS_ORIGIN_X { 0.18 } else { 0.0 };
        let right_in = if tx == RATHAUS_ORIGIN_X + 1 {
            0.18
        } else {
            0.0
        };
        b.park_gravel.push_top_quad(
            r.x0 + left_in,
            r.x1 - right_in,
            r.z0 + 0.18,
            r.z1 - 0.18,
            curb_top + 0.02,
            4.0,
        );
        let inner_x0 = if tx == RATHAUS_ORIGIN_X {
            r.x0 + 0.28
        } else {
            r.x1 - 1.35
        };
        b.park.push_box_no_bottom(BoxSpec {
            min: Vec3::new(inner_x0, curb_top, r.z0 + 0.28),
            max: Vec3::new(inner_x0 + 1.05, curb_top + 0.07, r.z0 + 1.35),
            uv_scale: 3.0,
        });
        append_park_bench(b, f32::midpoint(r.x0, r.x1), r.z1 - 0.52, curb_top + 0.02);
        // Dark-iron architectural bollards lining the south edge of the Rathaus forecourt.
        for bx in [r.x0 + 0.55, r.x0 + 1.55, r.x0 + 2.55, r.x0 + 3.45] {
            b.railing.push_box_no_bottom(BoxSpec {
                min: Vec3::new(bx - 0.05, curb_top, r.z1 - 0.22),
                max: Vec3::new(bx + 0.05, curb_top + 0.34, r.z1 - 0.12),
                uv_scale: 1.0,
            });
        }
        return;
    }

    // Seamlessly merge adjacent Park tiles (no cream waffle crossbars slicing the park!).
    let ix = i16::from(tx);
    let iz = i16::from(tz);
    let join_n = is_mergeable_lawn_park(grid, ix, iz - 1);
    let join_s = is_mergeable_lawn_park(grid, ix, iz + 1);
    let join_e = is_mergeable_lawn_park(grid, ix + 1, iz);
    let join_w = is_mergeable_lawn_park(grid, ix - 1, iz);
    let curb_w = 0.22_f32;
    let gx0 = if join_w { r.x0 } else { r.x0 + curb_w };
    let gx1 = if join_e { r.x1 } else { r.x1 - curb_w };
    let gz0 = if join_n { r.z0 } else { r.z0 + curb_w };
    let gz1 = if join_s { r.z1 } else { r.z1 - curb_w };
    let turf_top = SIDEWALK_CURB_M * 1.15;

    // Continuous deep warm Berlin lawn pad (zero internal seams!).
    b.park.push_box_no_bottom(BoxSpec {
        min: Vec3::new(gx0, SIDEWALK_CURB_M * 0.45, gz0),
        max: Vec3::new(gx1, turf_top, gz1),
        uv_scale: 4.0,
    });
    // Sandstone perimeter curb only on outer edges facing non-Park tiles.
    if !join_w {
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(r.x0, GROUND_Y_M - 0.15, r.z0),
            max: Vec3::new(r.x0 + curb_w, curb_top + 0.02, r.z1),
            uv_scale: 4.0,
        });
    }
    if !join_e {
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(r.x1 - curb_w, GROUND_Y_M - 0.15, r.z0),
            max: Vec3::new(r.x1, curb_top + 0.02, r.z1),
            uv_scale: 4.0,
        });
    }
    if !join_n {
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(r.x0, GROUND_Y_M - 0.15, r.z0),
            max: Vec3::new(r.x1, curb_top + 0.02, r.z0 + curb_w),
            uv_scale: 4.0,
        });
    }
    if !join_s {
        b.courtyard_curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(r.x0, GROUND_Y_M - 0.15, r.z1 - curb_w),
            max: Vec3::new(r.x1, curb_top + 0.02, r.z1),
            uv_scale: 4.0,
        });
    }

    // Gentle organic gravel promenade strip only along waterfront or central spine of multi-tile parks.
    let cx = f32::midpoint(r.x0, r.x1);
    let cz = f32::midpoint(r.z0, r.z1);
    let gy = turf_top + 0.012;
    if is_water_at(ix, iz + 1) {
        b.park_gravel
            .push_top_quad(r.x0, r.x1, r.z1 - 0.92, r.z1 - 0.24, gy, 3.0);
        if tx.is_multiple_of(2) {
            append_park_bench(b, cx, r.z1 - 1.12, turf_top);
        }
    } else if (u16::from(tx) * 3 + u16::from(tz)) % 3 == 0 {
        b.park_gravel
            .push_top_quad(cx - 0.68, cx + 0.68, cz - 0.68, cz + 0.68, gy, 2.5);
        append_park_bench(b, cx - 0.15, cz + 0.42, turf_top);
    }
}

fn append_park_bench(b: &mut TerrainBatches, cx: f32, cz: f32, y: f32) {
    // Tiny timber seat + backrest + dark cast-iron legs.
    b.bench_wood.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.36, y + 0.16, cz - 0.12),
        max: Vec3::new(cx + 0.36, y + 0.22, cz + 0.12),
        uv_scale: 1.0,
    });
    b.bench_wood.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.36, y + 0.26, cz + 0.08),
        max: Vec3::new(cx + 0.36, y + 0.38, cz + 0.14),
        uv_scale: 1.0,
    });
    for lx in [cx - 0.28, cx + 0.24] {
        b.railing.push_box_no_bottom(BoxSpec {
            min: Vec3::new(lx, y, cz - 0.10),
            max: Vec3::new(lx + 0.05, y + 0.26, cz + 0.10),
            uv_scale: 1.0,
        });
    }
}

fn append_embankments_if_waterfront(
    b: &mut TerrainBatches,
    grid: &CityGrid,
    tx: u8,
    tz: u8,
    r: TileRect,
    has_road: bool,
) {
    let x0 = r.x0;
    let z0 = r.z0;
    let x1 = r.x1;
    let z1 = r.z1;
    let ix = i16::from(tx);
    let iz = i16::from(tz);
    let is_east_bridge = tx == 17
        && grid
            .tile(17, spree_north_row(17))
            .is_some_and(|c| c.terrain == TerrainKind::Bridge);
    let is_bridge_col = tx == HERO_BRIDGE_X || tx == TRAM_BRIDGE_X || is_east_bridge;

    let wall_top = GROUND_Y_M + 0.08;
    if is_water_at(ix, iz + 1) {
        b.embankment
            .push_embankment_wall([x0, z1], [x1, z1], [0.0, 0.0, 1.0], wall_top, 1.6, 1.1);
        b.waterline.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x0, -0.90, z1 - 0.01),
            max: Vec3::new(x1, -0.68, z1 + 0.045),
            uv_scale: 2.0,
        });
        if !is_bridge_col {
            b.coping.push_box_no_bottom(BoxSpec {
                min: Vec3::new(x0, GROUND_Y_M, z1 - 0.34),
                max: Vec3::new(x1, COPING_Y_M, z1 + 0.10),
                uv_scale: 2.0,
            });
            if tx.is_multiple_of(2) {
                b.embankment.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(x0 + 0.08, -0.82, z1 - 0.02),
                    max: Vec3::new(x0 + 0.36, GROUND_Y_M + 0.02, z1 + 0.16),
                    uv_scale: 1.4,
                });
            }
            if !has_road {
                append_railing_ew(b, x0, x1, z1 - 0.12);
            }
        }
    }

    if is_water_at(ix, iz - 1) {
        b.embankment
            .push_embankment_wall([x1, z0], [x0, z0], [0.0, 0.0, -1.0], wall_top, 1.6, 1.1);
        b.waterline.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x0, -0.90, z0 - 0.045),
            max: Vec3::new(x1, -0.68, z0 + 0.01),
            uv_scale: 2.0,
        });
        if !is_bridge_col {
            b.coping.push_box_no_bottom(BoxSpec {
                min: Vec3::new(x0, GROUND_Y_M, z0 - 0.10),
                max: Vec3::new(x1, COPING_Y_M, z0 + 0.34),
                uv_scale: 2.0,
            });
            if tx.is_multiple_of(2) {
                b.embankment.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(x0 + 0.08, -0.82, z0 - 0.16),
                    max: Vec3::new(x0 + 0.36, GROUND_Y_M + 0.02, z0 + 0.02),
                    uv_scale: 1.4,
                });
            }
            if !has_road {
                append_railing_ew(b, x0, x1, z0 + 0.12);
            }
        }
    }

    if is_water_at(ix + 1, iz) {
        b.embankment
            .push_embankment_wall([x1, z1], [x1, z0], [1.0, 0.0, 0.0], wall_top, 1.6, 1.1);
        b.waterline.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x1 - 0.01, -0.90, z0),
            max: Vec3::new(x1 + 0.045, -0.68, z1),
            uv_scale: 2.0,
        });
        b.coping.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x1 - 0.34, GROUND_Y_M, z0),
            max: Vec3::new(x1 + 0.10, COPING_Y_M, z1),
            uv_scale: 2.0,
        });
    }

    if is_water_at(ix - 1, iz) {
        b.embankment
            .push_embankment_wall([x0, z0], [x0, z1], [-1.0, 0.0, 0.0], wall_top, 1.6, 1.1);
        b.waterline.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x0 - 0.045, -0.90, z0),
            max: Vec3::new(x0 + 0.01, -0.68, z1),
            uv_scale: 2.0,
        });
        b.coping.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x0 - 0.10, GROUND_Y_M, z0),
            max: Vec3::new(x0 + 0.34, COPING_Y_M, z1),
            uv_scale: 2.0,
        });
    }
}

fn append_railing_ew(b: &mut TerrainBatches, x0: f32, x1: f32, z: f32) {
    let base_y = COPING_Y_M;
    let top_y = base_y + 0.44;
    let mid_y = base_y + 0.24;
    b.railing.push_box_no_bottom(BoxSpec {
        min: Vec3::new(x0, top_y - 0.04, z - 0.03),
        max: Vec3::new(x1, top_y, z + 0.03),
        uv_scale: 1.0,
    });
    b.railing.push_box_no_bottom(BoxSpec {
        min: Vec3::new(x0, mid_y - 0.025, z - 0.02),
        max: Vec3::new(x1, mid_y, z + 0.02),
        uv_scale: 1.0,
    });
    for post in [0.1_f32, 1.1, 2.1, 3.1, 3.9] {
        let px = x0 + post;
        b.railing.push_box_no_bottom(BoxSpec {
            min: Vec3::new(px - 0.035, base_y, z - 0.035),
            max: Vec3::new(px + 0.035, top_y + 0.04, z + 0.035),
            uv_scale: 1.0,
        });
    }
}

fn append_horizon_embankments(b: &mut TerrainBatches) {
    let west_north = f32::from(spree_north_row(0)) * TILE_SIZE_M;
    let west_south = west_north + TILE_SIZE_M * 2.0;
    let east_north = f32::from(spree_north_row(GRID_SIZE_U8 - 1)) * TILE_SIZE_M;
    let east_south = east_north + TILE_SIZE_M * 2.0;
    let spans = [
        [-290.0_f32, 0.0, west_north, west_south],
        [WORLD_SIZE_M, 354.0, east_north, east_south],
    ];
    for s in spans {
        let u_len = (s[1] - s[0]) * 0.25;
        let wall_top = GROUND_Y_M + 0.06;
        b.embankment.push_embankment_wall(
            [s[0], s[2]],
            [s[1], s[2]],
            [0.0, 0.0, 1.0],
            wall_top,
            u_len,
            1.0,
        );
        b.embankment.push_embankment_wall(
            [s[1], s[3]],
            [s[0], s[3]],
            [0.0, 0.0, -1.0],
            wall_top,
            u_len,
            1.0,
        );
        b.coping.push_box_no_bottom(BoxSpec {
            min: Vec3::new(s[0], GROUND_Y_M, s[2] - 0.36),
            max: Vec3::new(s[1], COPING_Y_M, s[2] + 0.10),
            uv_scale: 4.0,
        });
        b.coping.push_box_no_bottom(BoxSpec {
            min: Vec3::new(s[0], GROUND_Y_M, s[3] - 0.10),
            max: Vec3::new(s[1], COPING_Y_M, s[3] + 0.36),
            uv_scale: 4.0,
        });
        // Dark wet waterline moss contact crust along y = -0.90..-0.50 m (damp gradient rises to -0.18 m).
        b.waterline.push_box_no_bottom(BoxSpec {
            min: Vec3::new(s[0], -0.90, s[2] - 0.01),
            max: Vec3::new(s[1], -0.68, s[2] + 0.045),
            uv_scale: 4.0,
        });
        b.waterline.push_box_no_bottom(BoxSpec {
            min: Vec3::new(s[0], -0.90, s[3] - 0.045),
            max: Vec3::new(s[1], -0.68, s[3] + 0.01),
            uv_scale: 4.0,
        });
    }
}

fn append_tram_bridge(b: &mut TerrainBatches) {
    let x0 = f32::from(TRAM_BRIDGE_X) * TILE_SIZE_M;
    let x1 = x0 + TILE_SIZE_M;
    let north = spree_north_row(TRAM_BRIDGE_X);
    let z0 = f32::from(north) * TILE_SIZE_M - 0.25;
    let z1 = z0 + TILE_SIZE_M * 2.0 + 0.50;
    let cx = f32::midpoint(x0, x1);
    let cz = f32::midpoint(z0, z1);

    b.bridge_stone.push_box_no_bottom(BoxSpec {
        min: Vec3::new(x0, GROUND_Y_M - 0.52, z0),
        max: Vec3::new(x1, GROUND_Y_M + 0.04, z1),
        uv_scale: 4.0,
    });
    for pz in [z0 + 0.7, cz, z1 - 0.7] {
        b.bridge_stone.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x0 + 0.20, RIVERBED_Y_M, pz - 0.65),
            max: Vec3::new(x1 - 0.20, GROUND_Y_M - 0.50, pz + 0.65),
            uv_scale: 3.0,
        });
    }
    for px0 in [x0, x1 - 0.42] {
        b.coping.push_box_no_bottom(BoxSpec {
            min: Vec3::new(px0, GROUND_Y_M + 0.04, z0),
            max: Vec3::new(px0 + 0.42, GROUND_Y_M + 0.54, z1),
            uv_scale: 2.0,
        });
    }
    b.asphalt
        .push_top_quad(x0 + 0.46, x1 - 0.46, z0, z1, GROUND_Y_M + 0.055, 4.0);
    for off in [-0.42_f32, 0.42] {
        b.rail.push_top_quad(
            cx + off - 0.04,
            cx + off + 0.04,
            z0,
            z1,
            GROUND_Y_M + 0.076,
            1.0,
        );
    }
    b.marking.push_top_quad(
        cx - 0.04,
        cx + 0.04,
        z0 + 0.8,
        z1 - 0.8,
        GROUND_Y_M + 0.068,
        1.0,
    );
}

fn append_east_bridge(b: &mut TerrainBatches) {
    let x0 = 17.0_f32 * TILE_SIZE_M;
    let x1 = x0 + TILE_SIZE_M;
    let north = spree_north_row(17);
    let z0 = f32::from(north) * TILE_SIZE_M - 0.25;
    let z1 = z0 + TILE_SIZE_M * 2.0 + 0.50;
    let cx = f32::midpoint(x0, x1);
    let cz = f32::midpoint(z0, z1);

    b.bridge_stone.push_box_no_bottom(BoxSpec {
        min: Vec3::new(x0, GROUND_Y_M - 0.52, z0),
        max: Vec3::new(x1, GROUND_Y_M + 0.04, z1),
        uv_scale: 4.0,
    });
    for pz in [z0 + 0.65, cz, z1 - 0.65] {
        b.bridge_stone.push_box_no_bottom(BoxSpec {
            min: Vec3::new(x0 + 0.20, RIVERBED_Y_M, pz - 0.55),
            max: Vec3::new(x1 - 0.20, GROUND_Y_M - 0.50, pz + 0.55),
            uv_scale: 3.0,
        });
    }
    for px0 in [x0, x1 - 0.42] {
        b.coping.push_box_no_bottom(BoxSpec {
            min: Vec3::new(px0, GROUND_Y_M + 0.04, z0),
            max: Vec3::new(px0 + 0.42, GROUND_Y_M + 0.54, z1),
            uv_scale: 2.0,
        });
    }
    b.asphalt
        .push_top_quad(x0 + 0.46, x1 - 0.46, z0, z1, GROUND_Y_M + 0.055, 4.0);
    b.marking.push_top_quad(
        cx - 0.04,
        cx + 0.04,
        z0 + 0.8,
        z1 - 0.8,
        GROUND_Y_M + 0.072,
        1.0,
    );
}

struct GroundBatchJob {
    batch: MeshBatch,
    mat: Handle<crate::shaders::BerlinGroundMaterial>,
}

struct StdBatchJob {
    batch: MeshBatch,
    mat: Handle<StandardMaterial>,
    tangents: bool,
    no_shadow: bool,
}

#[expect(
    clippy::too_many_lines,
    reason = "Flat table enumerating all batched static terrain mesh materials"
)]
fn spawn_terrain_batches(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
    b: TerrainBatches,
) {
    let ground_jobs = [
        GroundBatchJob {
            batch: b.sidewalk,
            mat: palette.ground_sidewalk.clone(),
        },
        GroundBatchJob {
            batch: b.asphalt,
            mat: palette.ground_asphalt.clone(),
        },
        GroundBatchJob {
            batch: b.park,
            mat: palette.ground_park.clone(),
        },
        GroundBatchJob {
            batch: b.courtyard_grass,
            mat: palette.courtyard_grass.clone(),
        },
    ];
    for job in ground_jobs {
        if !job.batch.is_empty() {
            commands.spawn((
                TerrainScopedEntity,
                Mesh3d(meshes.add(job.batch.into_mesh(true))),
                MeshMaterial3d(job.mat),
                Transform::IDENTITY,
                NotShadowCaster,
            ));
        }
    }

    let std_jobs = [
        StdBatchJob {
            batch: b.courtyard_curb,
            mat: palette.courtyard_curb.clone(),
            tangents: false,
            no_shadow: true,
        },
        StdBatchJob {
            batch: b.park_gravel,
            mat: palette.park_gravel.clone(),
            tangents: true,
            no_shadow: true,
        },
        StdBatchJob {
            batch: b.waterline,
            mat: palette.waterline_algae.clone(),
            tangents: false,
            no_shadow: true,
        },
        StdBatchJob {
            batch: b.bench_wood,
            mat: palette.bench_wood.clone(),
            tangents: false,
            no_shadow: true,
        },
        StdBatchJob {
            batch: b.embankment,
            mat: palette.embankment_wall.clone(),
            tangents: true,
            no_shadow: true,
        },
        StdBatchJob {
            batch: b.coping,
            mat: palette.embankment_coping.clone(),
            tangents: false,
            no_shadow: false,
        },
        StdBatchJob {
            batch: b.railing,
            mat: palette.railing_iron.clone(),
            tangents: false,
            no_shadow: true,
        },
        StdBatchJob {
            batch: b.marking,
            mat: palette.road_marking.clone(),
            tangents: false,
            no_shadow: true,
        },
        StdBatchJob {
            batch: b.groove,
            mat: palette.tram_groove.clone(),
            tangents: false,
            no_shadow: true,
        },
        StdBatchJob {
            batch: b.rail,
            mat: palette.tram_rail.clone(),
            tangents: false,
            no_shadow: true,
        },
        StdBatchJob {
            batch: b.bridge_stone,
            mat: palette.bridge_stone.clone(),
            tangents: true,
            no_shadow: false,
        },
    ];
    for job in std_jobs {
        if !job.batch.is_empty() {
            let mut entity = commands.spawn((
                TerrainScopedEntity,
                Mesh3d(meshes.add(job.batch.into_mesh(job.tangents))),
                MeshMaterial3d(job.mat),
                Transform::IDENTITY,
            ));
            if job.no_shadow {
                entity.insert(NotShadowCaster);
            }
        }
    }
}

fn spawn_hero_bridge_and_bridge_deck(
    commands: &mut Commands<'_, '_>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    let Some(bridge_mesh) = catalog.get(AssetMeshId::SpreeBridge) else {
        return;
    };
    let cx = (f32::from(HERO_BRIDGE_X) + 0.5) * TILE_SIZE_M;
    let north = spree_north_row(HERO_BRIDGE_X);
    let cz = (f32::from(north) + 1.0) * TILE_SIZE_M;
    commands
        .spawn((
            TerrainScopedEntity,
            Transform::from_xyz(cx, SPREE_BRIDGE_EMBED_Y_M, cz),
            Visibility::default(),
        ))
        .with_children(|parent| {
            spawn_forge_mesh_children(parent, bridge_mesh, palette, SpawnMeshStyle::default());
        });
}

struct PierSpot {
    x: f32,
    z: f32,
    yaw: f32,
}

fn spawn_plaza_fountain_and_quay_piers(
    commands: &mut Commands<'_, '_>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    if let Some(fountain) = catalog.get(AssetMeshId::ParkFountain) {
        let fx = (f32::from(RATHAUS_ORIGIN_X) + 1.0) * TILE_SIZE_M;
        let fz = (f32::from(RATHAUS_ORIGIN_Z) + 2.5) * TILE_SIZE_M;
        commands
            .spawn((
                TerrainScopedEntity,
                Transform::from_xyz(fx, SIDEWALK_CURB_M * 0.85 + 0.02, fz),
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawn_forge_mesh_children(parent, fountain, palette, SpawnMeshStyle::default());
                spawn_contact_ao_quad(parent, palette, 3.4, 3.4, 0.02);
            });
    }

    // Strictly 2 clean timber QuayPiers seated flush against the straight north stone coping.
    // QuayPier stairs sit on local -X (x = -1.62 m); yaw = -FRAC_PI_2 maps -X -> -Z (north wall).
    if let Some(pier) = catalog.get(AssetMeshId::QuayPier) {
        let spots = [
            // West north bay (col 3, z_north = 44.0): steps tucked flush into embankment coping.
            PierSpot {
                x: 13.5,
                z: 45.56,
                yaw: -core::f32::consts::FRAC_PI_2,
            },
            // Mid-east north bay (col 8, z_north = 40.0): steps tucked flush into embankment coping.
            PierSpot {
                x: 34.0,
                z: 41.56,
                yaw: -core::f32::consts::FRAC_PI_2,
            },
        ];
        for s in spots {
            commands
                .spawn((
                    TerrainScopedEntity,
                    Transform::from_xyz(s.x, QUAY_PIER_EMBED_Y_M, s.z)
                        .with_rotation(Quat::from_rotation_y(s.yaw)),
                    Visibility::default(),
                ))
                .with_children(|parent| {
                    spawn_forge_mesh_children(parent, pier, palette, SpawnMeshStyle::default());
                });
        }
    }
}
