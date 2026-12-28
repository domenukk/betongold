//! Map-specific 3D protected landmark reserves (`TerrainKind::Reserve`, `x = 3..=16, z = 16..=19`):
//! - `KreuzKiez`: *Tempelhofer Feld* historic concrete airfield runway with piano-key threshold
//!   stripes, perimeter cycle track, picnic benches, and boundary linden trees.
//! - `MitteSpitze`: *Großer Tiergarten-Süd* wooded diplomatic park with cross-axial gravel
//!   promenades, central circular fountain plaza, benches, and cast-iron bollards.
//! - `OstPlatte`: *Altes Gleisdreieck & Spreepark-Brache* overgrown railyard meadow with twin
//!   abandoned steel rail lines, timber sleepers, brick buffer platforms, and tree clusters.

use bevy::{light::NotShadowCaster, prelude::*};
use bg_forge::AssetMeshId;
use bg_kernel::{
    CityGrid, GRID_SIZE_U8, GROUND_Y_M, SIDEWALK_CURB_M, ScenarioId, TILE_SIZE_M, TerrainKind,
    tile_index,
};

use crate::{
    materials::{
        BerlinMaterialPalette, ForgeMeshCatalog, SpawnMeshStyle, spawn_contact_ao_quad,
        spawn_forge_mesh_children,
    },
    world::{
        mesh_util::{BoxSpec, MeshBatch},
        terrain::TerrainScopedEntity,
    },
};

struct ReserveBatches {
    turf: MeshBatch,
    curb: MeshBatch,
    gravel: MeshBatch,
    asphalt: MeshBatch,
    marking: MeshBatch,
    rail: MeshBatch,
    wood: MeshBatch,
    brick: MeshBatch,
}

impl ReserveBatches {
    fn new() -> Self {
        Self {
            turf: MeshBatch::with_capacity(512, 768),
            curb: MeshBatch::with_capacity(512, 768),
            gravel: MeshBatch::with_capacity(256, 384),
            asphalt: MeshBatch::with_capacity(128, 192),
            marking: MeshBatch::with_capacity(256, 384),
            rail: MeshBatch::with_capacity(256, 384),
            wood: MeshBatch::with_capacity(256, 384),
            brick: MeshBatch::with_capacity(128, 192),
        }
    }
}

fn is_reserve_at(grid: &CityGrid, x: i16, z: i16) -> bool {
    let (Ok(ux), Ok(uz)) = (u8::try_from(x), u8::try_from(z)) else {
        return false;
    };
    tile_index(ux, uz)
        .and_then(|idx| grid.tiles.get(idx))
        .is_some_and(|c| c.terrain == TerrainKind::Reserve)
}

/// Spawns the map-specific 3D protected landmark reserve across all remaining `TerrainKind::Reserve` tiles.
pub fn spawn_landmark_reserve(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    scenario: ScenarioId,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    let mut b = ReserveBatches::new();
    let mut any_reserve = false;
    let turf_top = SIDEWALK_CURB_M * 1.05;
    let curb_top = SIDEWALK_CURB_M * 0.85;

    for tz in 0..GRID_SIZE_U8 {
        for tx in 0..GRID_SIZE_U8 {
            if !is_reserve_at(grid, i16::from(tx), i16::from(tz)) {
                continue;
            }
            any_reserve = true;
            let x0 = f32::from(tx) * TILE_SIZE_M;
            let z0 = f32::from(tz) * TILE_SIZE_M;
            let x1 = x0 + TILE_SIZE_M;
            let z1 = z0 + TILE_SIZE_M;
            let ix = i16::from(tx);
            let iz = i16::from(tz);
            let cw = 0.20_f32;
            let gx0 = if is_reserve_at(grid, ix - 1, iz) {
                x0
            } else {
                x0 + cw
            };
            let gx1 = if is_reserve_at(grid, ix + 1, iz) {
                x1
            } else {
                x1 - cw
            };
            let gz0 = if is_reserve_at(grid, ix, iz - 1) {
                z0
            } else {
                z0 + cw
            };
            let gz1 = if is_reserve_at(grid, ix, iz + 1) {
                z1
            } else {
                z1 - cw
            };

            b.turf.push_box_no_bottom(BoxSpec {
                min: Vec3::new(gx0, SIDEWALK_CURB_M * 0.45, gz0),
                max: Vec3::new(gx1, turf_top, gz1),
                uv_scale: 4.0,
            });
            if !is_reserve_at(grid, ix - 1, iz) {
                b.curb.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(x0, GROUND_Y_M - 0.12, z0),
                    max: Vec3::new(x0 + cw, curb_top, z1),
                    uv_scale: 4.0,
                });
            }
            if !is_reserve_at(grid, ix + 1, iz) {
                b.curb.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(x1 - cw, GROUND_Y_M - 0.12, z0),
                    max: Vec3::new(x1, curb_top, z1),
                    uv_scale: 4.0,
                });
            }
            if !is_reserve_at(grid, ix, iz - 1) {
                b.curb.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(x0, GROUND_Y_M - 0.12, z0),
                    max: Vec3::new(x1, curb_top, z0 + cw),
                    uv_scale: 4.0,
                });
            }
            if !is_reserve_at(grid, ix, iz + 1) {
                b.curb.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(x0, GROUND_Y_M - 0.12, z1 - cw),
                    max: Vec3::new(x1, curb_top, z1),
                    uv_scale: 4.0,
                });
            }
        }
    }

    if !any_reserve {
        return;
    }

    match scenario {
        ScenarioId::KreuzKiez => {
            build_tempelhofer_feld(&mut b, commands, palette, catalog, turf_top);
        }
        ScenarioId::MitteSpitze => {
            build_tiergarten_sued(&mut b, commands, palette, catalog, turf_top);
        }
        ScenarioId::OstPlatte => {
            build_gleisdreieck_brache(&mut b, commands, palette, catalog, turf_top);
        }
    }

    flush_reserve_batches(commands, meshes, palette, b);
}

fn build_tempelhofer_feld(
    b: &mut ReserveBatches,
    commands: &mut Commands<'_, '_>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    y: f32,
) {
    // Historic east-west concrete airfield runway across x = 14.5..65.5 m, z = 69.0..75.0 m
    // with connecting taxiway aprons, perimeter cycle loops, historic pavilions, windsock mast,
    // and Allmende-Kontor community raised garden beds (distinct Y strata >= 18 mm -> 0 Z-fighting).
    let rx0 = 14.5_f32;
    let rx1 = 65.5_f32;
    let rz0 = 69.0_f32;
    let rz1 = 75.0_f32;
    let r_mid = f32::midpoint(rz0, rz1);
    let gravel_y = y + 0.020;
    let ry = y + 0.036;
    let mark_y = ry + 0.018;

    // Perimeter cycle track & north-south taxiway aprons connecting runway to the park ring.
    b.gravel
        .push_top_quad(12.6, 67.4, 65.0, 66.2, gravel_y, 3.0);
    b.gravel
        .push_top_quad(12.6, 67.4, 77.8, 79.0, gravel_y, 3.0);
    b.gravel
        .push_top_quad(12.6, 13.8, 66.2, 77.8, gravel_y, 3.0);
    b.gravel
        .push_top_quad(66.2, 67.4, 66.2, 77.8, gravel_y, 3.0);
    // Main runway + two connecting taxiway stubs to the northern terminal pavilions.
    b.asphalt.push_top_quad(rx0, rx1, rz0, rz1, ry, 2.4);
    b.asphalt.push_top_quad(21.2, 24.4, 66.2, rz0, ry, 2.4);
    b.asphalt.push_top_quad(55.6, 58.8, 66.2, rz0, ry, 2.4);

    // Classic aviation runway edge lines, touchdown aiming blocks, and long dashed centerline.
    b.marking
        .push_top_quad(rx0 + 0.4, rx1 - 0.4, rz0 + 0.22, rz0 + 0.36, mark_y, 1.0);
    b.marking
        .push_top_quad(rx0 + 0.4, rx1 - 0.4, rz1 - 0.36, rz1 - 0.22, mark_y, 1.0);
    for aim_x in [rx0 + 3.4, rx1 - 7.6] {
        b.marking
            .push_top_quad(aim_x, aim_x + 4.2, rz0 + 1.05, rz0 + 1.75, mark_y, 1.0);
        b.marking
            .push_top_quad(aim_x, aim_x + 4.2, rz1 - 1.75, rz1 - 1.05, mark_y, 1.0);
    }
    let mut cx = rx0 + 9.2;
    while cx + 2.8 < rx1 - 9.0 {
        b.marking
            .push_top_quad(cx, cx + 2.8, r_mid - 0.11, r_mid + 0.11, mark_y, 1.0);
        cx += 5.4;
    }

    // Two low historic brick airfield pavilions / hangars + wind-mast tower at northern apron edge.
    for px in [16.4_f32, 60.0] {
        b.brick.push_box_no_bottom(BoxSpec {
            min: Vec3::new(px, y, 66.4),
            max: Vec3::new(px + 3.8, y + 1.45, 68.3),
            uv_scale: 2.0,
        });
        b.curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(px - 0.14, y + 1.45, 66.25),
            max: Vec3::new(px + 3.94, y + 1.66, 68.45),
            uv_scale: 2.0,
        });
    }
    // Aviation windsock / weather mast near the east apron.
    b.rail.push_box_no_bottom(BoxSpec {
        min: Vec3::new(53.4, y, 67.2),
        max: Vec3::new(53.54, y + 3.1, 67.34),
        uv_scale: 1.0,
    });
    b.brick.push_box_no_bottom(BoxSpec {
        min: Vec3::new(53.54, y + 2.65, 67.14),
        max: Vec3::new(54.45, y + 3.05, 67.40),
        uv_scale: 1.0,
    });

    // Allmende-Kontor raised timber community garden beds along the south-west meadow.
    for gx in [18.0_f32, 20.6, 23.2, 46.0, 48.6] {
        b.wood.push_box_no_bottom(BoxSpec {
            min: Vec3::new(gx, y, 75.8),
            max: Vec3::new(gx + 1.7, y + 0.34, 77.0),
            uv_scale: 1.0,
        });
    }
    for bx in [28.0_f32, 36.0, 44.0] {
        append_bench(b, bx, 66.8, y);
        append_bench(b, bx + 2.0, 77.1, y);
    }
    spawn_reserve_trees(
        commands,
        palette,
        catalog,
        &[
            (13.8, 65.5, 0.86),
            (29.5, 65.4, 0.92),
            (40.5, 65.5, 0.84),
            (50.5, 65.4, 0.90),
            (65.8, 65.6, 0.88),
            (14.2, 78.4, 0.90),
            (34.0, 78.5, 0.85),
            (58.0, 78.4, 0.92),
        ],
        y,
    );
}

fn build_tiergarten_sued(
    b: &mut ReserveBatches,
    commands: &mut Commands<'_, '_>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    y: f32,
) {
    // Grand non-overlapping cross-axial cream gravel promenades + central fountain circle at (40, 72).
    let gy = y + 0.022;
    b.gravel.push_top_quad(12.6, 36.2, 71.1, 72.9, gy, 3.0);
    b.gravel.push_top_quad(43.8, 67.4, 71.1, 72.9, gy, 3.0);
    b.gravel.push_top_quad(38.4, 41.6, 64.6, 68.8, gy, 3.0);
    b.gravel.push_top_quad(38.4, 41.6, 75.2, 79.4, gy, 3.0);
    b.gravel.push_top_quad(36.2, 43.8, 68.8, 75.2, gy, 3.0);
    if let Some(fountain) = catalog.get(AssetMeshId::ParkFountain) {
        commands
            .spawn((
                TerrainScopedEntity,
                Transform::from_xyz(40.0, gy + 0.01, 72.0),
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawn_forge_mesh_children(parent, fountain, palette, SpawnMeshStyle::default());
                spawn_contact_ao_quad(parent, palette, 3.2, 3.2, 0.02);
            });
    }
    for bx in [20.0_f32, 30.0, 50.0, 60.0] {
        append_bench(b, bx, 70.6, y);
        append_bench(b, bx, 73.4, y);
    }
    let mut trees = Vec::with_capacity(20);
    for gx in [15.5_f32, 21.5, 27.5, 33.5, 46.5, 52.5, 58.5, 64.5] {
        trees.push((gx, 67.2, 0.96));
        trees.push((gx + 1.1, 76.8, 0.92));
    }
    spawn_reserve_trees(commands, palette, catalog, &trees, y);
}

fn build_gleisdreieck_brache(
    b: &mut ReserveBatches,
    commands: &mut Commands<'_, '_>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    y: f32,
) {
    // Twin abandoned railway gravel beds with timber sleepers, steel rails, and brick platforms.
    for track_z in [68.4_f32, 74.6] {
        b.gravel
            .push_top_quad(13.2, 66.8, track_z - 0.95, track_z + 0.95, y + 0.010, 3.5);
        let mut sx = 14.0_f32;
        while sx < 66.0 {
            b.wood.push_box_no_bottom(BoxSpec {
                min: Vec3::new(sx, y + 0.010, track_z - 0.62),
                max: Vec3::new(sx + 0.22, y + 0.036, track_z + 0.62),
                uv_scale: 1.0,
            });
            sx += 0.95;
        }
        for ro in [-0.38_f32, 0.38] {
            b.rail.push_box_no_bottom(BoxSpec {
                min: Vec3::new(13.6, y + 0.036, track_z + ro - 0.035),
                max: Vec3::new(66.4, y + 0.072, track_z + ro + 0.035),
                uv_scale: 1.0,
            });
        }
    }
    for px in [24.0_f32, 50.0] {
        b.brick.push_box_no_bottom(BoxSpec {
            min: Vec3::new(px, y, 70.3),
            max: Vec3::new(px + 6.5, y + 0.32, 72.7),
            uv_scale: 2.0,
        });
    }
    spawn_reserve_trees(
        commands,
        palette,
        catalog,
        &[
            (16.0, 71.5, 0.88),
            (19.5, 77.5, 0.94),
            (34.5, 71.4, 0.92),
            (41.0, 66.2, 0.84),
            (45.0, 77.4, 0.90),
            (61.5, 71.6, 0.95),
        ],
        y,
    );
}

fn append_bench(b: &mut ReserveBatches, cx: f32, cz: f32, y: f32) {
    b.wood.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.38, y + 0.16, cz - 0.12),
        max: Vec3::new(cx + 0.38, y + 0.22, cz + 0.12),
        uv_scale: 1.0,
    });
    for lx in [cx - 0.30, cx + 0.25] {
        b.rail.push_box_no_bottom(BoxSpec {
            min: Vec3::new(lx, y, cz - 0.10),
            max: Vec3::new(lx + 0.05, y + 0.22, cz + 0.10),
            uv_scale: 1.0,
        });
    }
}

fn spawn_reserve_trees(
    commands: &mut Commands<'_, '_>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    spots: &[(f32, f32, f32)],
    y: f32,
) {
    let Some(tree) = catalog.get(AssetMeshId::LindenTree) else {
        return;
    };
    for (idx, &(wx, wz, scale)) in spots.iter().enumerate() {
        let yaw = crate::config::usize_to_f32_clamped(idx) * 1.37;
        commands
            .spawn((
                TerrainScopedEntity,
                Transform::from_xyz(wx, y, wz)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(scale)),
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawn_forge_mesh_children(
                    parent,
                    tree,
                    palette,
                    SpawnMeshStyle {
                        foliage_variant: Some(idx % 4),
                        ..SpawnMeshStyle::default()
                    },
                );
                spawn_contact_ao_quad(parent, palette, 2.5, 2.5, 0.02);
            });
    }
}

fn flush_reserve_batches(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
    b: ReserveBatches,
) {
    if !b.turf.is_empty() {
        commands.spawn((
            TerrainScopedEntity,
            Mesh3d(meshes.add(b.turf.into_mesh(true))),
            MeshMaterial3d(palette.ground_park.clone()),
            Transform::IDENTITY,
            NotShadowCaster,
        ));
    }
    if !b.asphalt.is_empty() {
        commands.spawn((
            TerrainScopedEntity,
            Mesh3d(meshes.add(b.asphalt.into_mesh(true))),
            MeshMaterial3d(palette.ground_asphalt.clone()),
            Transform::IDENTITY,
            NotShadowCaster,
        ));
    }
    for (batch, mat, casts_shadow) in [
        (b.curb, palette.courtyard_curb.clone(), false),
        (b.gravel, palette.park_gravel.clone(), false),
        (b.marking, palette.road_marking.clone(), false),
        (b.rail, palette.railing_iron.clone(), true),
        (b.wood, palette.bench_wood.clone(), true),
        (b.brick, palette.bridge_stone.clone(), true),
    ] {
        if !batch.is_empty() {
            let mut ent = commands.spawn((
                TerrainScopedEntity,
                Mesh3d(meshes.add(batch.into_mesh(false))),
                MeshMaterial3d(mat),
                Transform::IDENTITY,
            ));
            if !casts_shadow {
                ent.insert(NotShadowCaster);
            }
        }
    }
}
