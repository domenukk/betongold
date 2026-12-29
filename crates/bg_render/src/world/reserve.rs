//! Map-specific 3D protected landmark reserves (`TerrainKind::Reserve`, `x = 3..=16, z = 16..=19`):
//! - `KreuzKiez`: *Tempelhofer Feld* historic concrete airfield runway with piano-key threshold
//!   stripes, perimeter cycle track, picnic benches, and boundary linden trees.
//! - `MitteSpitze`: *Großer Tiergarten-Süd* wooded diplomatic park with cross-axial gravel
//!   promenades, central circular fountain plaza, benches, and cast-iron bollards.
//! - `OstPlatte`: *Altes Gleisdreieck & Spreepark-Brache* overgrown railyard meadow with twin
//!   abandoned steel rail lines, timber sleepers, brick buffer platforms, and tree clusters.

use bevy::{light::NotShadowCaster, prelude::*};
use bg_forge::{AssetMeshId, MaterialSlot};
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
    limestone: MeshBatch,
    slate: MeshBatch,
    glass_dark: MeshBatch,
    glass_lit: MeshBatch,
    steel: MeshBatch,
    red: MeshBatch,
    yellow: MeshBatch,
    teal: MeshBatch,
    sage: MeshBatch,
    coral: MeshBatch,
    soil: MeshBatch,
    foliage_hi: MeshBatch,
    foliage_mid: MeshBatch,
}

impl ReserveBatches {
    fn new() -> Self {
        Self {
            turf: MeshBatch::with_capacity(512, 768),
            curb: MeshBatch::with_capacity(512, 768),
            gravel: MeshBatch::with_capacity(256, 384),
            asphalt: MeshBatch::with_capacity(128, 192),
            marking: MeshBatch::with_capacity(512, 768),
            rail: MeshBatch::with_capacity(256, 384),
            wood: MeshBatch::with_capacity(256, 384),
            brick: MeshBatch::with_capacity(128, 192),
            limestone: MeshBatch::with_capacity(256, 384),
            slate: MeshBatch::with_capacity(128, 192),
            glass_dark: MeshBatch::with_capacity(128, 192),
            glass_lit: MeshBatch::with_capacity(64, 96),
            steel: MeshBatch::with_capacity(192, 288),
            red: MeshBatch::with_capacity(128, 192),
            yellow: MeshBatch::with_capacity(128, 192),
            teal: MeshBatch::with_capacity(64, 96),
            sage: MeshBatch::with_capacity(64, 96),
            coral: MeshBatch::with_capacity(64, 96),
            soil: MeshBatch::with_capacity(96, 144),
            foliage_hi: MeshBatch::with_capacity(128, 192),
            foliage_mid: MeshBatch::with_capacity(128, 192),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum BlanketTone {
    Coral,
    Yellow,
    Teal,
    Red,
    Sage,
}

#[derive(Debug, Clone, Copy)]
struct PicnicBlanket {
    cx: f32,
    cz: f32,
    half_w: f32,
    half_d: f32,
    tone: BlanketTone,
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
    // Historic Tempelhofer Feld (09L/27R): decommissioned concrete runway with piano-key
    // threshold stripes & closed-runway X crosses, cantilevered limestone hangar + radar dome,
    // Columbiadamm beer-garden kiosk, striped aviation windsock, lush Allmende-Kontor beds,
    // picnic blankets, hovering kites, and perimeter promenade lamps.
    build_tempelhof_runway(b, y);
    build_tempelhof_hangar(b, y);
    build_tempelhof_east_apron(b, y);
    build_tempelhof_garden(b, y);
    build_tempelhof_meadow_life(b, y);
    spawn_reserve_lamps(
        commands,
        palette,
        catalog,
        &[16.5, 33.0, 47.0, 63.5],
        65.15,
        y,
    );
    spawn_reserve_trees(
        commands,
        palette,
        catalog,
        &[
            (13.6, 65.4, 0.88),
            (33.5, 65.3, 0.94),
            (42.5, 65.4, 0.86),
            (49.5, 65.3, 0.90),
            (65.8, 65.5, 0.88),
            (13.8, 78.4, 0.90),
            (36.0, 78.5, 0.86),
            (46.0, 78.4, 0.92),
            (62.0, 78.4, 0.90),
        ],
        y,
    );
}

fn build_tempelhof_runway(b: &mut ReserveBatches, y: f32) {
    let rx0 = 14.4_f32;
    let rx1 = 65.6_f32;
    let rz0 = 69.4_f32;
    let rz1 = 74.6_f32;
    let r_mid = f32::midpoint(rz0, rz1);
    let gravel_y = y + 0.018;
    let ry = y + 0.036;
    let mark_y = ry + 0.018;

    // Perimeter cream gravel skater/cycle ring.
    b.gravel
        .push_top_quad(12.6, 67.4, 64.9, 66.0, gravel_y, 3.0);
    b.gravel
        .push_top_quad(12.6, 67.4, 78.0, 79.1, gravel_y, 3.0);
    b.gravel
        .push_top_quad(12.6, 13.7, 66.0, 78.0, gravel_y, 3.0);
    b.gravel
        .push_top_quad(66.3, 67.4, 66.0, 78.0, gravel_y, 3.0);

    // Main runway + flush aprons directly serving the Hangar Terminal and East Kiosk.
    b.asphalt.push_top_quad(rx0, rx1, rz0, rz1, ry, 2.4);
    b.asphalt.push_top_quad(17.6, 30.6, 67.5, rz0, ry, 2.4);
    b.asphalt.push_top_quad(56.4, 61.6, 67.5, rz0, ry, 2.4);

    // Runway edge stripes.
    b.marking
        .push_top_quad(rx0 + 0.35, rx1 - 0.35, rz0 + 0.18, rz0 + 0.30, mark_y, 1.0);
    b.marking
        .push_top_quad(rx0 + 0.35, rx1 - 0.35, rz1 - 0.30, rz1 - 0.18, mark_y, 1.0);

    // Iconic aviation piano-key threshold stripes at both ends (6 crisp parallel bars each).
    for bar_idx in 0_u8..6 {
        let bz0 = rz0 + 0.48 + f32::from(bar_idx) * 0.72;
        let bz1 = bz0 + 0.36;
        b.marking
            .push_top_quad(rx0 + 0.65, rx0 + 3.05, bz0, bz1, mark_y, 1.0);
        b.marking
            .push_top_quad(rx1 - 3.05, rx1 - 0.65, bz0, bz1, mark_y, 1.0);
    }

    // Iconic Tempelhof decommissioned closed-runway giant X crosses (zero overlapping tris).
    for x_center in [21.6_f32, 58.4] {
        push_runway_closed_x(&mut b.marking, x_center, r_mid, 1.45, 0.22, mark_y);
    }

    // Touchdown aiming blocks & crisp dashed centerline between the two closed-runway X crosses.
    for aim_x in [27.0_f32, 50.0] {
        b.marking
            .push_top_quad(aim_x, aim_x + 3.0, rz0 + 0.92, rz0 + 1.48, mark_y, 1.0);
        b.marking
            .push_top_quad(aim_x, aim_x + 3.0, rz1 - 1.48, rz1 - 0.92, mark_y, 1.0);
    }
    let mut cx = 25.4_f32;
    while cx + 2.4 <= 54.6 {
        b.marking
            .push_top_quad(cx, cx + 2.4, r_mid - 0.10, r_mid + 0.10, mark_y, 1.0);
        cx += 4.6;
    }

    // Yellow aviation taxiway guidance centerlines onto both aprons.
    b.yellow
        .push_top_quad(24.02, 24.18, 67.8, rz0 + 0.15, mark_y, 1.0);
    b.yellow
        .push_top_quad(58.92, 59.08, 67.8, rz0 + 0.15, mark_y, 1.0);
}

fn push_runway_closed_x(
    batch: &mut MeshBatch,
    cx: f32,
    cz: f32,
    half_len: f32,
    half_thick: f32,
    y: f32,
) {
    let diag = std::f32::consts::FRAC_1_SQRT_2;
    let ox = half_thick * diag;
    let oz = half_thick * diag;
    // Arm 1: NW -> SE continuous strip.
    let a0 = [cx - half_len - ox, y, cz - half_len + oz];
    let a1 = [cx - half_len + ox, y, cz - half_len - oz];
    let a2 = [cx + half_len + ox, y, cz + half_len - oz];
    let a3 = [cx + half_len - ox, y, cz + half_len + oz];
    batch.push_quad(
        [a0, a3, a2, a1],
        [0.0, 1.0, 0.0],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );

    // Arm 2: SW -> NE continuous strip lifted 3 mm above Arm 1 (razor-sharp solid X, zero gap/Z-fight).
    let y2 = y + 0.003;
    let b0 = [cx - half_len - ox, y2, cz + half_len - oz];
    let b1 = [cx - half_len + ox, y2, cz + half_len + oz];
    let b2 = [cx + half_len + ox, y2, cz - half_len + oz];
    let b3 = [cx + half_len - ox, y2, cz - half_len - oz];
    batch.push_quad(
        [b0, b1, b2, b3],
        [0.0, 1.0, 0.0],
        [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );
}

fn build_tempelhof_hangar(b: &mut ReserveBatches, y: f32) {
    // Iconic Flughafen Tempelhof limestone hangar pavilion with cantilevered steel canopy & radome.
    let hx0 = 18.2_f32;
    let hx1 = 30.0_f32;
    let hz0 = 65.85_f32;
    let hz1 = 67.45_f32;

    // Grounded sandstone plinth + limestone hall + parapet cornice.
    b.curb.push_box_no_bottom(BoxSpec {
        min: Vec3::new(hx0 - 0.16, y, hz0 - 0.12),
        max: Vec3::new(hx1 + 0.16, y + 0.20, hz1 + 0.14),
        uv_scale: 2.0,
    });
    b.limestone.push_box_no_bottom(BoxSpec {
        min: Vec3::new(hx0, y + 0.20, hz0),
        max: Vec3::new(hx1, y + 2.48, hz1),
        uv_scale: 2.5,
    });

    // 6 tall recessed glazed hangar bays + warm clerestory ribbon + rhythmic limestone pilasters.
    let bay_count = 6_u8;
    let bay_w = (hx1 - hx0) / f32::from(bay_count);
    for idx in 0..=bay_count {
        let px = hx0 + f32::from(idx) * bay_w;
        b.curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(px - 0.12, y + 0.20, hz1 - 0.04),
            max: Vec3::new(px + 0.12, y + 2.48, hz1 + 0.14),
            uv_scale: 1.5,
        });
        if idx < bay_count {
            let bx0 = px + 0.18;
            let bx1 = px + bay_w - 0.18;
            b.glass_dark.push_box_no_bottom(BoxSpec {
                min: Vec3::new(bx0, y + 0.24, hz1 - 0.02),
                max: Vec3::new(bx1, y + 1.88, hz1 + 0.06),
                uv_scale: 1.2,
            });
            b.glass_lit.push_box_no_bottom(BoxSpec {
                min: Vec3::new(bx0, y + 2.00, hz1 - 0.02),
                max: Vec3::new(bx1, y + 2.34, hz1 + 0.06),
                uv_scale: 1.2,
            });
            // North park-facing terminal windows.
            b.glass_dark.push_box_no_bottom(BoxSpec {
                min: Vec3::new(bx0 + 0.10, y + 0.90, hz0 - 0.05),
                max: Vec3::new(bx1 - 0.10, y + 2.15, hz0 + 0.02),
                uv_scale: 1.2,
            });
        }
    }

    // East & west end-wall recessed windows + cornice trim so side elevations read architectural.
    for ex in [hx0 - 0.04, hx1 - 0.02] {
        b.glass_dark.push_box_no_bottom(BoxSpec {
            min: Vec3::new(ex, y + 0.85, hz0 + 0.32),
            max: Vec3::new(ex + 0.06, y + 2.10, hz1 - 0.32),
            uv_scale: 1.0,
        });
    }

    // Iconic Tempelhof wide cantilevered hangar canopy projecting over the apron + steel ribs.
    b.slate.push_box_no_bottom(BoxSpec {
        min: Vec3::new(hx0 - 0.35, y + 2.48, hz0 - 0.25),
        max: Vec3::new(hx1 + 0.35, y + 2.72, hz1 + 1.55),
        uv_scale: 2.5,
    });
    for idx in 0..=bay_count {
        let rx = hx0 + f32::from(idx) * bay_w;
        b.steel.push_box_no_bottom(BoxSpec {
            min: Vec3::new(rx - 0.07, y + 2.72, hz0 - 0.15),
            max: Vec3::new(rx + 0.07, y + 2.94, hz1 + 1.50),
            uv_scale: 1.0,
        });
    }

    append_tempelhof_radar_tower(b, y);
    // Iconic Berlin Airlift "Rosinenbomber" (DC-3) silver memorial aircraft parked on the apron.
    append_rosinenbomber_plane(b, 26.2, 68.55, y + 0.036);
}

fn append_tempelhof_radar_tower(b: &mut ReserveBatches, y: f32) {
    // West corner historic ATC & golf-ball radar tower (signature Tempelhof silhouette).
    let tx0 = 18.45_f32;
    let tx1 = 20.45_f32;
    let tz0 = 66.00_f32;
    let tz1 = 67.35_f32;
    b.limestone.push_box_no_bottom(BoxSpec {
        min: Vec3::new(tx0, y + 2.72, tz0),
        max: Vec3::new(tx1, y + 3.72, tz1),
        uv_scale: 2.0,
    });
    b.glass_dark.push_box_no_bottom(BoxSpec {
        min: Vec3::new(tx0 + 0.08, y + 3.72, tz0 + 0.08),
        max: Vec3::new(tx1 - 0.08, y + 4.24, tz1 - 0.08),
        uv_scale: 1.0,
    });
    b.glass_lit.push_box_no_bottom(BoxSpec {
        min: Vec3::new(tx0 + 0.28, y + 3.80, tz0 + 0.24),
        max: Vec3::new(tx1 - 0.28, y + 4.16, tz1 - 0.24),
        uv_scale: 1.0,
    });
    b.steel.push_box_no_bottom(BoxSpec {
        min: Vec3::new(tx0 - 0.16, y + 4.24, tz0 - 0.16),
        max: Vec3::new(tx1 + 0.16, y + 4.38, tz1 + 0.16),
        uv_scale: 1.0,
    });
    // Stepped white Tempelhof radar dome atop steel collar.
    let tcx = f32::midpoint(tx0, tx1);
    let tcz = f32::midpoint(tz0, tz1);
    b.steel.push_box_no_bottom(BoxSpec {
        min: Vec3::new(tcx - 0.34, y + 4.38, tcz - 0.34),
        max: Vec3::new(tcx + 0.34, y + 4.58, tcz + 0.34),
        uv_scale: 1.0,
    });
    for (r, dy0, dy1) in [
        (0.56_f32, 4.58_f32, 4.86_f32),
        (0.68, 4.86, 5.26),
        (0.52, 5.26, 5.52),
        (0.28, 5.52, 5.68),
    ] {
        b.curb.push_box_no_bottom(BoxSpec {
            min: Vec3::new(tcx - r, y + dy0, tcz - r),
            max: Vec3::new(tcx + r, y + dy1, tcz + r),
            uv_scale: 1.0,
        });
    }
}

fn append_rosinenbomber_plane(b: &mut ReserveBatches, cx: f32, cz: f32, y: f32) {
    // Landing gear struts + dark tires grounded cleanly on the apron asphalt.
    for lx in [cx - 0.56, cx + 0.56] {
        b.rail.push_box_no_bottom(BoxSpec {
            min: Vec3::new(lx - 0.07, y, cz + 0.14),
            max: Vec3::new(lx + 0.07, y + 0.34, cz + 0.34),
            uv_scale: 1.0,
        });
    }
    b.rail.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.05, y, cz - 1.02),
        max: Vec3::new(cx + 0.05, y + 0.24, cz - 0.88),
        uv_scale: 1.0,
    });
    // Brushed-silver fuselage, nose cone, and cockpit windshield facing south onto the runway.
    b.steel.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.26, y + 0.28, cz - 1.08),
        max: Vec3::new(cx + 0.26, y + 0.78, cz + 0.82),
        uv_scale: 1.2,
    });
    b.steel.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.18, y + 0.34, cz + 0.82),
        max: Vec3::new(cx + 0.18, y + 0.68, cz + 1.12),
        uv_scale: 1.2,
    });
    b.glass_dark.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.22, y + 0.54, cz + 0.66),
        max: Vec3::new(cx + 0.22, y + 0.74, cz + 0.88),
        uv_scale: 1.0,
    });
    // Broad twin-engine wings with iconic Airlift red wingtips + nacelles & prop blades.
    b.steel.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 1.95, y + 0.36, cz - 0.08),
        max: Vec3::new(cx + 1.95, y + 0.46, cz + 0.46),
        uv_scale: 1.5,
    });
    for wx0 in [cx - 2.15, cx + 1.95] {
        b.red.push_box_no_bottom(BoxSpec {
            min: Vec3::new(wx0, y + 0.36, cz - 0.02),
            max: Vec3::new(wx0 + 0.20, y + 0.46, cz + 0.42),
            uv_scale: 1.0,
        });
    }
    for ex in [cx - 0.68, cx + 0.68] {
        b.steel.push_box_no_bottom(BoxSpec {
            min: Vec3::new(ex - 0.13, y + 0.32, cz + 0.18),
            max: Vec3::new(ex + 0.13, y + 0.54, cz + 0.68),
            uv_scale: 1.0,
        });
        b.rail.push_box_no_bottom(BoxSpec {
            min: Vec3::new(ex - 0.24, y + 0.40, cz + 0.68),
            max: Vec3::new(ex + 0.24, y + 0.46, cz + 0.74),
            uv_scale: 1.0,
        });
    }
    // Horizontal stabilizer + vertical tail fin with signature Berlin red rudder stripe.
    b.steel.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.78, y + 0.48, cz - 1.12),
        max: Vec3::new(cx + 0.78, y + 0.56, cz - 0.80),
        uv_scale: 1.0,
    });
    b.steel.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.06, y + 0.56, cz - 1.08),
        max: Vec3::new(cx + 0.06, y + 1.24, cz - 0.66),
        uv_scale: 1.0,
    });
    b.red.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.07, y + 1.04, cz - 1.08),
        max: Vec3::new(cx + 0.07, y + 1.24, cz - 0.72),
        uv_scale: 1.0,
    });
}

fn build_tempelhof_east_apron(b: &mut ReserveBatches, y: f32) {
    // Columbiadamm park kiosk with striped awning + Biergarten tables + striped windsock.
    let kx0 = 56.8_f32;
    let kx1 = 61.2_f32;
    let kz0 = 65.95_f32;
    let kz1 = 67.45_f32;
    b.curb.push_box_no_bottom(BoxSpec {
        min: Vec3::new(kx0 - 0.12, y, kz0 - 0.10),
        max: Vec3::new(kx1 + 0.12, y + 0.16, kz1 + 0.12),
        uv_scale: 2.0,
    });
    b.limestone.push_box_no_bottom(BoxSpec {
        min: Vec3::new(kx0, y + 0.16, kz0),
        max: Vec3::new(kx1, y + 1.72, kz1),
        uv_scale: 2.0,
    });
    b.glass_dark.push_box_no_bottom(BoxSpec {
        min: Vec3::new(kx0 + 0.45, y + 0.62, kz1 - 0.02),
        max: Vec3::new(kx1 - 0.45, y + 1.42, kz1 + 0.06),
        uv_scale: 1.0,
    });
    b.glass_lit.push_box_no_bottom(BoxSpec {
        min: Vec3::new(kx0 + 0.55, y + 0.72, kz1 - 0.06),
        max: Vec3::new(kx1 - 0.55, y + 1.32, kz1 + 0.02),
        uv_scale: 1.0,
    });
    b.slate.push_box_no_bottom(BoxSpec {
        min: Vec3::new(kx0 - 0.22, y + 1.72, kz0 - 0.18),
        max: Vec3::new(kx1 + 0.22, y + 1.94, kz1 + 0.22),
        uv_scale: 2.0,
    });
    // Striped red & cream kiosk sun-awning over the service counter.
    for stripe in 0_u8..8 {
        let sx0 = kx0 + 0.20 + f32::from(stripe) * 0.50;
        let sx1 = sx0 + 0.50;
        let target = if stripe % 2 == 0 {
            &mut b.red
        } else {
            &mut b.marking
        };
        target.push_box_no_bottom(BoxSpec {
            min: Vec3::new(sx0, y + 1.44, kz1 + 0.04),
            max: Vec3::new(sx1, y + 1.58, kz1 + 0.72),
            uv_scale: 1.0,
        });
    }
    // Biergarten picnic tables flanking the kiosk.
    for tx in [54.4_f32, 62.6, 64.2] {
        append_picnic_table(b, tx, 66.85, y);
    }

    // Authentic tapered orange-red & white striped aviation windsock on a steel mast.
    let wx = 51.6_f32;
    let wz = 67.1_f32;
    b.steel.push_box_no_bottom(BoxSpec {
        min: Vec3::new(wx - 0.06, y, wz - 0.06),
        max: Vec3::new(wx + 0.06, y + 3.25, wz + 0.06),
        uv_scale: 1.0,
    });
    b.rail.push_box_no_bottom(BoxSpec {
        min: Vec3::new(wx + 0.06, y + 2.98, wz - 0.04),
        max: Vec3::new(wx + 0.24, y + 3.06, wz + 0.04),
        uv_scale: 1.0,
    });
    for band in 0_u8..5 {
        let t = f32::from(band) / 5.0;
        let bx0 = wx + 0.24 + f32::from(band) * 0.24;
        let bx1 = bx0 + 0.24;
        let half_r = 0.19 - t * 0.085;
        let droop = t * 0.14;
        let cy = y + 3.00 - droop;
        let target = if band % 2 == 0 {
            &mut b.red
        } else {
            &mut b.marking
        };
        target.push_box_no_bottom(BoxSpec {
            min: Vec3::new(bx0, cy - half_r, wz - half_r),
            max: Vec3::new(bx1, cy + half_r, wz + half_r),
            uv_scale: 1.0,
        });
    }
}

fn build_tempelhof_garden(b: &mut ReserveBatches, y: f32) {
    // Allmende-Kontor community garden: hollow timber planter boxes filled with dark soil,
    // leafy vegetables/herbs, and colorful blooms + a shaded sage community pergola.
    let px0 = 15.0_f32;
    let px1 = 16.7_f32;
    let pz0 = 75.7_f32;
    let pz1 = 77.2_f32;
    for &(cx, cz) in &[
        (px0, pz0),
        (px1 - 0.10, pz0),
        (px0, pz1 - 0.10),
        (px1 - 0.10, pz1 - 0.10),
    ] {
        b.wood.push_box_no_bottom(BoxSpec {
            min: Vec3::new(cx, y, cz),
            max: Vec3::new(cx + 0.10, y + 1.55, cz + 0.10),
            uv_scale: 1.0,
        });
    }
    b.sage.push_box_no_bottom(BoxSpec {
        min: Vec3::new(px0 - 0.12, y + 1.55, pz0 - 0.12),
        max: Vec3::new(px1 + 0.12, y + 1.66, pz1 + 0.12),
        uv_scale: 1.5,
    });
    append_bench(b, f32::midpoint(px0, px1), f32::midpoint(pz0, pz1), y);

    for (idx, &gx) in [18.0_f32, 20.4, 22.8, 25.2, 27.6, 30.0].iter().enumerate() {
        let gz0 = if idx % 2 == 0 { 75.55_f32 } else { 76.15_f32 };
        let gz1 = gz0 + 1.15;
        let gx1 = gx + 1.75;
        let wall = 0.11_f32;
        // 4 hollow timber border rails (zero solid Lego-block look).
        b.wood.push_box_no_bottom(BoxSpec {
            min: Vec3::new(gx, y, gz0),
            max: Vec3::new(gx1, y + 0.28, gz0 + wall),
            uv_scale: 1.0,
        });
        b.wood.push_box_no_bottom(BoxSpec {
            min: Vec3::new(gx, y, gz1 - wall),
            max: Vec3::new(gx1, y + 0.28, gz1),
            uv_scale: 1.0,
        });
        b.wood.push_box_no_bottom(BoxSpec {
            min: Vec3::new(gx, y, gz0 + wall),
            max: Vec3::new(gx + wall, y + 0.28, gz1 - wall),
            uv_scale: 1.0,
        });
        b.wood.push_box_no_bottom(BoxSpec {
            min: Vec3::new(gx1 - wall, y, gz0 + wall),
            max: Vec3::new(gx1, y + 0.28, gz1 - wall),
            uv_scale: 1.0,
        });
        // Recessed dark soil + lush leafy rows + tiny flower accents.
        b.soil.push_box_no_bottom(BoxSpec {
            min: Vec3::new(gx + wall, y, gz0 + wall),
            max: Vec3::new(gx1 - wall, y + 0.22, gz1 - wall),
            uv_scale: 1.2,
        });
        b.foliage_mid.push_box_no_bottom(BoxSpec {
            min: Vec3::new(gx + 0.20, y + 0.22, gz0 + 0.22),
            max: Vec3::new(gx + 0.85, y + 0.48, gz1 - 0.22),
            uv_scale: 1.0,
        });
        b.foliage_hi.push_box_no_bottom(BoxSpec {
            min: Vec3::new(gx + 0.92, y + 0.22, gz0 + 0.26),
            max: Vec3::new(gx1 - 0.20, y + 0.44, gz1 - 0.26),
            uv_scale: 1.0,
        });
        let bloom_batch = if idx % 2 == 0 {
            &mut b.yellow
        } else {
            &mut b.coral
        };
        bloom_batch.push_box_no_bottom(BoxSpec {
            min: Vec3::new(gx + 0.36, y + 0.48, f32::midpoint(gz0, gz1) - 0.14),
            max: Vec3::new(gx + 0.64, y + 0.56, f32::midpoint(gz0, gz1) + 0.14),
            uv_scale: 1.0,
        });
    }
}

fn build_tempelhof_meadow_life(b: &mut ReserveBatches, y: f32) {
    let blankets = [
        PicnicBlanket {
            cx: 36.5,
            cz: 76.4,
            half_w: 0.72,
            half_d: 0.52,
            tone: BlanketTone::Coral,
        },
        PicnicBlanket {
            cx: 39.2,
            cz: 76.9,
            half_w: 0.68,
            half_d: 0.48,
            tone: BlanketTone::Yellow,
        },
        PicnicBlanket {
            cx: 43.4,
            cz: 76.1,
            half_w: 0.74,
            half_d: 0.52,
            tone: BlanketTone::Teal,
        },
        PicnicBlanket {
            cx: 51.0,
            cz: 76.6,
            half_w: 0.70,
            half_d: 0.50,
            tone: BlanketTone::Red,
        },
        PicnicBlanket {
            cx: 56.2,
            cz: 76.2,
            half_w: 0.66,
            half_d: 0.48,
            tone: BlanketTone::Yellow,
        },
        PicnicBlanket {
            cx: 38.0,
            cz: 67.2,
            half_w: 0.70,
            half_d: 0.48,
            tone: BlanketTone::Teal,
        },
        PicnicBlanket {
            cx: 45.2,
            cz: 67.4,
            half_w: 0.68,
            half_d: 0.48,
            tone: BlanketTone::Sage,
        },
    ];
    for bl in blankets {
        let batch = match bl.tone {
            BlanketTone::Coral => &mut b.coral,
            BlanketTone::Yellow => &mut b.yellow,
            BlanketTone::Teal => &mut b.teal,
            BlanketTone::Red => &mut b.red,
            BlanketTone::Sage => &mut b.sage,
        };
        batch.push_top_quad(
            bl.cx - bl.half_w,
            bl.cx + bl.half_w,
            bl.cz - bl.half_d,
            bl.cz + bl.half_d,
            y + 0.026,
            1.0,
        );
    }

    build_tempelhof_kites_and_fence(b, y);
}

fn build_tempelhof_kites_and_fence(b: &mut ReserveBatches, y: f32) {
    // Promenade benches + picnic tables in the sunny BBQ meadow + low perimeter fence posts.
    for px in [40.8_f32, 47.4] {
        append_picnic_table(b, px, 76.6, y);
    }
    for bx in [32.5_f32, 41.0, 48.5] {
        append_bench(b, bx, 66.35, y);
        append_bench(b, bx + 1.8, 77.65, y);
    }
    for fz in [64.45_f32, 79.55] {
        let mut fx = 13.0_f32;
        while fx <= 67.0 {
            let at_gate =
                (fx - 24.0).abs() < 1.8 || (fx - 40.0).abs() < 2.0 || (fx - 58.0).abs() < 1.8;
            if !at_gate {
                b.rail.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(fx - 0.04, y, fz - 0.04),
                    max: Vec3::new(fx + 0.04, y + 0.52, fz + 0.04),
                    uv_scale: 1.0,
                });
            }
            fx += 2.6;
        }
    }
}

fn append_picnic_table(b: &mut ReserveBatches, cx: f32, cz: f32, y: f32) {
    b.wood.push_box_no_bottom(BoxSpec {
        min: Vec3::new(cx - 0.44, y + 0.30, cz - 0.22),
        max: Vec3::new(cx + 0.44, y + 0.36, cz + 0.22),
        uv_scale: 1.0,
    });
    for oz in [-0.36_f32, 0.36] {
        b.wood.push_box_no_bottom(BoxSpec {
            min: Vec3::new(cx - 0.42, y + 0.16, cz + oz - 0.08),
            max: Vec3::new(cx + 0.42, y + 0.21, cz + oz + 0.08),
            uv_scale: 1.0,
        });
    }
    for lx in [cx - 0.32, cx + 0.27] {
        b.rail.push_box_no_bottom(BoxSpec {
            min: Vec3::new(lx, y, cz - 0.34),
            max: Vec3::new(lx + 0.05, y + 0.30, cz + 0.34),
            uv_scale: 1.0,
        });
    }
}

fn spawn_reserve_lamps(
    commands: &mut Commands<'_, '_>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    xs: &[f32],
    wz: f32,
    y: f32,
) {
    let Some(lamp) = catalog.get(AssetMeshId::StreetLamp) else {
        return;
    };
    for &wx in xs {
        commands
            .spawn((
                TerrainScopedEntity,
                Transform::from_xyz(wx, y, wz).with_scale(Vec3::splat(0.88)),
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawn_forge_mesh_children(parent, lamp, palette, SpawnMeshStyle::default());
            });
    }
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
    mut b: ReserveBatches,
) {
    let turf = std::mem::take(&mut b.turf);
    if !turf.is_empty() {
        commands.spawn((
            TerrainScopedEntity,
            Mesh3d(meshes.add(turf.into_mesh(true))),
            MeshMaterial3d(palette.ground_park.clone()),
            Transform::IDENTITY,
            NotShadowCaster,
        ));
    }
    let asphalt = std::mem::take(&mut b.asphalt);
    if !asphalt.is_empty() {
        commands.spawn((
            TerrainScopedEntity,
            Mesh3d(meshes.add(asphalt.into_mesh(true))),
            MeshMaterial3d(palette.ground_asphalt.clone()),
            Transform::IDENTITY,
            NotShadowCaster,
        ));
    }
    spawn_standard_batches(commands, meshes, palette, b);
}

fn spawn_standard_batches(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
    b: ReserveBatches,
) {
    let slot = |s: MaterialSlot, fb: &Handle<StandardMaterial>| {
        palette
            .standard_slots
            .get(&s)
            .cloned()
            .unwrap_or_else(|| fb.clone())
    };
    let items: [(MeshBatch, Handle<StandardMaterial>, bool); 19] = [
        (b.curb, palette.courtyard_curb.clone(), false),
        (b.gravel, palette.park_gravel.clone(), false),
        (b.marking, palette.road_marking.clone(), false),
        (b.rail, palette.railing_iron.clone(), true),
        (b.wood, palette.bench_wood.clone(), true),
        (b.brick, palette.bridge_stone.clone(), true),
        (
            b.limestone,
            slot(MaterialSlot::PlasterLimestone, &palette.courtyard_curb),
            true,
        ),
        (
            b.slate,
            slot(MaterialSlot::RoofSlate, &palette.railing_iron),
            true,
        ),
        (
            b.glass_dark,
            slot(MaterialSlot::WindowDark, &palette.railing_iron),
            false,
        ),
        (
            b.glass_lit,
            slot(MaterialSlot::WindowLit, &palette.road_marking),
            false,
        ),
        (
            b.steel,
            slot(MaterialSlot::MetalSteel, &palette.railing_iron),
            true,
        ),
        (
            b.red,
            slot(MaterialSlot::AwningRed, &palette.bridge_stone),
            true,
        ),
        (
            b.yellow,
            slot(MaterialSlot::TramYellow, &palette.road_marking),
            false,
        ),
        (
            b.teal,
            slot(MaterialSlot::BannerTeal, &palette.park_gravel),
            false,
        ),
        (
            b.sage,
            slot(MaterialSlot::AwningSage, &palette.park_gravel),
            true,
        ),
        (
            b.coral,
            slot(MaterialSlot::BannerCoral, &palette.bridge_stone),
            false,
        ),
        (
            b.soil,
            slot(MaterialSlot::WoodBark, &palette.bench_wood),
            false,
        ),
        (
            b.foliage_hi,
            slot(MaterialSlot::FoliageLight, &palette.park_gravel),
            true,
        ),
        (
            b.foliage_mid,
            slot(MaterialSlot::FoliageLeaf, &palette.park_gravel),
            true,
        ),
    ];
    for (batch, mat, casts_shadow) in items {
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
