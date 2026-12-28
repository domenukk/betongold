//! Dense, authentic 360° surrounding Berlin horizon cityscape (`[-188, +252] m`):
//! seamless continuous avenues matching `bg_kernel`'s edge-to-edge roads, arched brick/stone
//! multi-arch outer Spree bridges, grid-aligned perimeter-block quarters (`Blockrandbebauung`)
//! with 6 muted plaster tints & 3 roof palettes, courtyard/avenue linden trees, and the iconic
//! `AlexTurm` positioned behind the *Rotes Rathaus*.

use bevy::{light::NotShadowCaster, prelude::*};
use bg_forge::AssetMeshId;
use bg_kernel::{
    GRID_SIZE_U8, GROUND_Y_M, RIVERBED_Y_M, SIDEWALK_CURB_M, TILE_SIZE_M, WORLD_SIZE_M,
    spree_north_row,
};

use crate::{
    config::{FNV1A_OFFSET_BASIS, fnv1a_mix_u64, i32_to_f32_clamped},
    materials::{
        BerlinMaterialPalette, ForgeMeshCatalog, SpawnMeshStyle, spawn_contact_ao_quad,
        spawn_forge_mesh_children,
    },
    world::{
        mesh_util::{
            BoxSpec, MeshBatch, clip_rect_outside_playable, spree_bank_span_at_x,
            subtract_crossings,
        },
        terrain::StaticRiverEntity,
    },
};

const APRON_MIN_M: f32 = -280.0;
const APRON_MAX_M: f32 = 344.0;
const AVE_HALF_W: f32 = 2.0;
const BOULEVARD_MIN_M: f32 = -120.0;
const BOULEVARD_MAX_M: f32 = 184.0;
const BOULEVARD_SPACING_M: f32 = 12.0;
const BOULEVARD_SIDE_OFFSET_M: f32 = AVE_HALF_W + 0.28;
const BOULEVARD_CROSS_CLEAR_M: f32 = AVE_HALF_W + 3.4;
const BOULEVARD_MAX_RADIUS_M: f32 = 178.0;
const ALEX_TURM_CLEAR_RADIUS_M: f32 = 9.2;

/// Iconic northern Berlin skyline `AlexTurm` placement (`m`) directly behind *Rotes Rathaus*
/// so its gleaming sphere & red-and-white spire sit cleanly inside `strategic_spree_overview`
/// without clipping the top frame edge (scaled `0.68` of the `32 m` mesh -> `~21.8 m`).
pub const ALEX_TURM_WORLD_POS: Vec3 = Vec3::new(48.0, 0.0, -14.0);

/// Uniform scale applied to [`AssetMeshId::AlexTurm`].
const ALEX_TURM_SCALE: f32 = 0.68;

/// World-space `X` centerlines of continuous north-south Berlin avenues extended to `[-242, +310] m`
/// so the city dissolves 100% into luminous haze before the outer edge (zero void in reverse shot!).
const NS_AVENUES_X: [f32; 21] = [
    -242.0, -210.0, -178.0, -146.0, -114.0, -82.0, -50.0, -18.0, 10.0, 22.0, 50.0, 58.0, 70.0,
    86.0, 118.0, 150.0, 182.0, 214.0, 246.0, 278.0, 310.0,
];

/// World-space `Z` centerlines of continuous east-west Berlin avenues extended to `[-238, +306] m`.
const EW_AVENUES_Z: [f32; 19] = [
    -238.0, -206.0, -174.0, -142.0, -110.0, -78.0, -46.0, -16.0, 14.0, 30.0, 54.0, 96.0, 128.0,
    160.0, 192.0, 224.0, 256.0, 288.0, 306.0,
];

/// Outer horizon north-south bridges.
const OUTER_BRIDGE_XS: [f32; 10] = [
    -178.0, -146.0, -114.0, -82.0, -50.0, -18.0, 86.0, 118.0, 150.0, 182.0,
];

fn det_hash(ix: i32, iz: i32, salt: u64) -> u64 {
    let mut h = FNV1A_OFFSET_BASIS ^ salt;
    h = fnv1a_mix_u64(h, u64::from(u32::from_ne_bytes(ix.to_ne_bytes())));
    h = fnv1a_mix_u64(h, u64::from(u32::from_ne_bytes(iz.to_ne_bytes())));
    h ^ (h >> 29)
}

fn hash_unit_f32(h: u64) -> f32 {
    let low = u16::try_from(h & 0xffff).unwrap_or(0);
    f32::from(low) / f32::from(u16::MAX)
}

fn is_near_avenue(wx: f32, wz: f32, half_pad: f32) -> bool {
    let limit = AVE_HALF_W + half_pad;
    NS_AVENUES_X.iter().any(|&ax| (wx - ax).abs() < limit)
        || EW_AVENUES_Z.iter().any(|&az| (wz - az).abs() < limit)
}

/// Picks a subtle unified muted olive-sage foliage tint index (`0..3`, zero jarring neon contrast).
fn pick_foliage_variant(h: u64) -> usize {
    usize::try_from(h % 4).unwrap_or(0)
}

/// Spawns the outer terrain apron, seamless continuous Berlin avenues, arched brick viaduct
/// bridges, dense perimeter-block city quarters (~82% packed blocks + ~18% lush pocket parks),
/// linden trees, and the `AlexTurm` landmark.
pub fn spawn_horizon_ring(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    spawn_outer_apron(commands, meshes, palette);
    spawn_district_boundary_trim(commands, meshes, palette);
    spawn_continuous_outer_avenues(commands, meshes, palette);
    spawn_arched_distant_bridges(commands, meshes, palette);
    spawn_horizon_city_quarters(commands, meshes, palette, catalog);
    spawn_alex_turm(commands, palette, catalog);
}

fn spawn_outer_apron(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
) {
    let mut apron = MeshBatch::with_capacity(64, 96);
    // Match playable sidewalk height (SIDEWALK_CURB_M * 0.45 = 0.063) for an invisible join!
    let y = SIDEWALK_CURB_M * 0.45 - 0.004;
    let west_north = f32::from(spree_north_row(0)) * TILE_SIZE_M;
    let west_south = west_north + TILE_SIZE_M * 2.0;
    let east_north = f32::from(spree_north_row(GRID_SIZE_U8 - 1)) * TILE_SIZE_M;
    let east_south = east_north + TILE_SIZE_M * 2.0;

    apron.push_top_quad(APRON_MIN_M, APRON_MAX_M, APRON_MIN_M, 0.0, y, 2.4);
    apron.push_top_quad(APRON_MIN_M, APRON_MAX_M, WORLD_SIZE_M, APRON_MAX_M, y, 2.4);
    apron.push_top_quad(APRON_MIN_M, 0.0, 0.0, west_north, y, 2.4);
    apron.push_top_quad(APRON_MIN_M, 0.0, west_south, WORLD_SIZE_M, y, 2.4);
    apron.push_top_quad(WORLD_SIZE_M, APRON_MAX_M, 0.0, east_north, y, 2.4);
    apron.push_top_quad(WORLD_SIZE_M, APRON_MAX_M, east_south, WORLD_SIZE_M, y, 2.4);

    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(apron.into_mesh(true))),
        MeshMaterial3d(palette.ground_apron.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));

    let mut green = MeshBatch::with_capacity(64, 96);
    let gy = y + 0.014;
    green.push_top_quad(-240.0, -24.0, west_north - 4.8, west_north - 0.6, gy, 2.4);
    green.push_top_quad(
        WORLD_SIZE_M + 4.0,
        280.0,
        east_north - 4.8,
        east_north - 0.6,
        gy,
        2.4,
    );
    green.push_top_quad(-240.0, -24.0, west_south + 0.6, west_south + 4.4, gy, 2.4);
    green.push_top_quad(
        WORLD_SIZE_M + 4.0,
        280.0,
        east_south + 0.6,
        east_south + 4.4,
        gy,
        2.4,
    );
    green.push_top_quad(34.0, 49.0, -13.5, -0.8, gy, 2.4);
    // Lush Unter den Linden green median islands between the twin x = 50 m and x = 58 m avenues.
    for [mz0, mz1] in twin_avenue_median_segments() {
        green.push_top_quad(52.45, 55.55, mz0, mz1, gy, 2.4);
    }
    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(green.into_mesh(true))),
        MeshMaterial3d(palette.courtyard_grass.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
}

/// Spawns a subtle warm charcoal-and-brass thin district boundary trim framing the `0..64 m`
/// playable Kreuz-Kiez (broken cleanly across the west & east Spree river channels).
fn spawn_district_boundary_trim(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
) {
    let mut charcoal = MeshBatch::with_capacity(160, 240);
    let mut brass = MeshBatch::with_capacity(160, 240);
    let base_y = SIDEWALK_CURB_M * 0.45 - 0.01;
    let char_top = SIDEWALK_CURB_M + 0.016;
    let brass_top = char_top + 0.008;
    let outer_w = 0.24_f32;
    let inlay_w = 0.075_f32;

    let push_ew = |c: &mut MeshBatch, b: &mut MeshBatch, z_edge: f32, sign: f32| {
        let z0 = if sign < 0.0 { z_edge - outer_w } else { z_edge };
        let z1 = z0 + outer_w;
        let bz0 = f32::midpoint(z0, z1) - inlay_w * 0.5;
        let bz1 = bz0 + inlay_w;
        c.push_box_no_bottom(BoxSpec {
            min: Vec3::new(-outer_w, base_y, z0),
            max: Vec3::new(WORLD_SIZE_M + outer_w, char_top, z1),
            uv_scale: 4.0,
        });
        b.push_box_no_bottom(BoxSpec {
            min: Vec3::new(-outer_w * 0.5, char_top, bz0),
            max: Vec3::new(WORLD_SIZE_M + outer_w * 0.5, brass_top, bz1),
            uv_scale: 4.0,
        });
    };

    let push_ns =
        |c: &mut MeshBatch, b: &mut MeshBatch, x_edge: f32, sign: f32, z_start: f32, z_end: f32| {
            if z_end <= z_start {
                return;
            }
            let x0 = if sign < 0.0 { x_edge - outer_w } else { x_edge };
            let x1 = x0 + outer_w;
            let bx0 = f32::midpoint(x0, x1) - inlay_w * 0.5;
            let bx1 = bx0 + inlay_w;
            c.push_box_no_bottom(BoxSpec {
                min: Vec3::new(x0, base_y, z_start),
                max: Vec3::new(x1, char_top, z_end),
                uv_scale: 4.0,
            });
            b.push_box_no_bottom(BoxSpec {
                min: Vec3::new(bx0, char_top, z_start),
                max: Vec3::new(bx1, brass_top, z_end),
                uv_scale: 4.0,
            });
        };

    push_ew(&mut charcoal, &mut brass, 0.0, -1.0);
    push_ew(&mut charcoal, &mut brass, WORLD_SIZE_M, 1.0);

    let west_span = spree_bank_span_at_x(0.0);
    push_ns(&mut charcoal, &mut brass, 0.0, -1.0, 0.0, west_span.north_z);
    push_ns(
        &mut charcoal,
        &mut brass,
        0.0,
        -1.0,
        west_span.south_z,
        WORLD_SIZE_M,
    );

    let east_span = spree_bank_span_at_x(WORLD_SIZE_M - 0.1);
    push_ns(
        &mut charcoal,
        &mut brass,
        WORLD_SIZE_M,
        1.0,
        0.0,
        east_span.north_z,
    );
    push_ns(
        &mut charcoal,
        &mut brass,
        WORLD_SIZE_M,
        1.0,
        east_span.south_z,
        WORLD_SIZE_M,
    );

    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(charcoal.into_mesh(false))),
        MeshMaterial3d(palette.district_border_charcoal.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(brass.into_mesh(false))),
        MeshMaterial3d(palette.district_border_brass.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
}

fn spawn_continuous_outer_avenues(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
) {
    let mut asphalt = MeshBatch::with_capacity(1024, 1536);
    let mut curb = MeshBatch::with_capacity(2048, 3072);
    let mut marking = MeshBatch::with_capacity(1024, 1536);
    let road_y_ns = SIDEWALK_CURB_M * 0.45 + 0.012;
    let road_y_ew = road_y_ns + 0.006;
    let curb_top = SIDEWALK_CURB_M;
    let road_hw = 1.48_f32;
    let mark_y_ns = road_y_ns + 0.016;
    let mark_y_ew = road_y_ew + 0.016;

    // North-south avenues split cleanly around playable grid, Spree river, and EW crossings.
    for &ax in &NS_AVENUES_X {
        let inside_x = (0.0..=WORLD_SIZE_M).contains(&ax);
        let span = spree_bank_span_at_x(ax);
        let segments: Vec<[f32; 2]> = if inside_x {
            vec![[APRON_MIN_M, 0.0], [WORLD_SIZE_M, APRON_MAX_M]]
        } else {
            vec![[APRON_MIN_M, span.north_z], [span.south_z, APRON_MAX_M]]
        };
        for seg in segments {
            asphalt.push_top_quad(ax - road_hw, ax + road_hw, seg[0], seg[1], road_y_ns, 2.4);
            for clear in subtract_crossings(seg[0], seg[1], &EW_AVENUES_Z, AVE_HALF_W) {
                for side in [ax - AVE_HALF_W, ax + road_hw] {
                    curb.push_box_no_bottom(BoxSpec {
                        min: Vec3::new(side, road_y_ns - 0.02, clear[0]),
                        max: Vec3::new(side + 0.52, curb_top, clear[1]),
                        uv_scale: 4.0,
                    });
                }
                let mut z = clear[0] + 1.0;
                while z + 1.6 < clear[1] {
                    marking.push_top_quad(ax - 0.036, ax + 0.036, z, z + 1.4, mark_y_ns, 1.0);
                    z += 4.0;
                }
            }
        }
    }

    // East-west avenues split cleanly around playable grid and NS crossings (zero coplanar curbs/crosses).
    for &az in &EW_AVENUES_Z {
        let inside_z = (0.0..=WORLD_SIZE_M).contains(&az);
        let segments: Vec<[f32; 2]> = if inside_z {
            vec![[APRON_MIN_M, 0.0], [WORLD_SIZE_M, APRON_MAX_M]]
        } else {
            vec![[APRON_MIN_M, APRON_MAX_M]]
        };
        for seg in segments {
            asphalt.push_top_quad(seg[0], seg[1], az - road_hw, az + road_hw, road_y_ew, 2.4);
            for clear in subtract_crossings(seg[0], seg[1], &NS_AVENUES_X, AVE_HALF_W) {
                for side in [az - AVE_HALF_W, az + road_hw] {
                    curb.push_box_no_bottom(BoxSpec {
                        min: Vec3::new(clear[0], road_y_ns - 0.02, side),
                        max: Vec3::new(clear[1], curb_top, side + 0.52),
                        uv_scale: 4.0,
                    });
                }
                let mut x = clear[0] + 1.0;
                while x + 1.6 < clear[1] {
                    marking.push_top_quad(x, x + 1.4, az - 0.036, az + 0.036, mark_y_ew, 1.0);
                    x += 4.0;
                }
            }
        }
    }

    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(asphalt.into_mesh(true))),
        MeshMaterial3d(palette.ground_asphalt.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(curb.into_mesh(false))),
        MeshMaterial3d(palette.courtyard_curb.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(marking.into_mesh(false))),
        MeshMaterial3d(palette.road_marking.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
}

fn spawn_arched_distant_bridges(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
) {
    let mut brick = MeshBatch::with_capacity(512, 768);
    let mut coping = MeshBatch::with_capacity(256, 384);
    let mut asphalt = MeshBatch::with_capacity(128, 192);

    for &bx in &OUTER_BRIDGE_XS {
        let span = spree_bank_span_at_x(bx);
        let z0 = span.north_z - 0.5;
        let z1 = span.south_z + 0.5;
        let cz = f32::midpoint(span.north_z, span.south_z);
        let hw = AVE_HALF_W;

        // Upper deck slab & 3 brick cutwater piers.
        brick.push_box_no_bottom(BoxSpec {
            min: Vec3::new(bx - hw, GROUND_Y_M - 0.42, z0),
            max: Vec3::new(bx + hw, GROUND_Y_M + 0.06, z1),
            uv_scale: 4.0,
        });
        for pz in [span.north_z + 0.5, cz, span.south_z - 0.5] {
            brick.push_box_no_bottom(BoxSpec {
                min: Vec3::new(bx - hw + 0.15, RIVERBED_Y_M, pz - 0.65),
                max: Vec3::new(bx + hw - 0.15, GROUND_Y_M - 0.40, pz + 0.65),
                uv_scale: 3.0,
            });
            // Stone pier cap & stepped spandrel haunches evoking arched brick viaducts.
            coping.push_box_no_bottom(BoxSpec {
                min: Vec3::new(bx - hw - 0.18, GROUND_Y_M - 0.62, pz - 0.78),
                max: Vec3::new(bx + hw + 0.18, GROUND_Y_M - 0.38, pz + 0.78),
                uv_scale: 2.0,
            });
        }
        // Stepped brick arch voussoir haunches between piers.
        for arch_c in [
            f32::midpoint(span.north_z + 0.5, cz),
            f32::midpoint(cz, span.south_z - 0.5),
        ] {
            for sign in [-1.0_f32, 1.0] {
                brick.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(
                        bx - hw + 0.08,
                        GROUND_Y_M - 0.92,
                        arch_c + sign * 0.95 - 0.38,
                    ),
                    max: Vec3::new(
                        bx + hw - 0.08,
                        GROUND_Y_M - 0.40,
                        arch_c + sign * 0.95 + 0.38,
                    ),
                    uv_scale: 3.0,
                });
            }
        }
        // Twin parapets + continuous asphalt road surface.
        for side in [bx - hw, bx + hw - 0.38] {
            coping.push_box_no_bottom(BoxSpec {
                min: Vec3::new(side, GROUND_Y_M + 0.06, z0),
                max: Vec3::new(side + 0.38, GROUND_Y_M + 0.62, z1),
                uv_scale: 2.0,
            });
        }
        asphalt.push_top_quad(bx - 1.48, bx + 1.48, z0, z1, GROUND_Y_M + 0.075, 4.0);
    }

    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(brick.into_mesh(false))),
        MeshMaterial3d(palette.bridge_stone.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(coping.into_mesh(false))),
        MeshMaterial3d(palette.embankment_coping.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
    commands.spawn((
        StaticRiverEntity,
        Mesh3d(meshes.add(asphalt.into_mesh(true))),
        MeshMaterial3d(palette.ground_asphalt.clone()),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
}

#[expect(
    clippy::too_many_lines,
    reason = "Dense inter-avenue Berlin city-block generator pairing packed courtyard blocks and pocket parks"
)]
fn spawn_horizon_city_quarters(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    let horizon_block = catalog.get(AssetMeshId::HorizonBlock);
    let altbau_a = catalog.get(AssetMeshId::AltbauA);
    let altbau_b = catalog.get(AssetMeshId::AltbauB);
    let altbau_c = catalog.get(AssetMeshId::AltbauC);
    let plattenbau = catalog.get(AssetMeshId::Plattenbau);
    let tree_mesh = catalog.get(AssetMeshId::LindenTree);
    let center = Vec2::new(WORLD_SIZE_M * 0.5, WORLD_SIZE_M * 0.5);
    let base_y = SIDEWALK_CURB_M * 0.45;
    let margin = AVE_HALF_W + 0.55;

    let mut park_grass = MeshBatch::with_capacity(2048, 3072);
    let mut park_gravel = MeshBatch::with_capacity(1024, 1536);

    // Iterate every exact inter-avenue city block rectangle so ZERO barren beige squares remain!
    for (bz_i, z_win) in EW_AVENUES_Z.windows(2).enumerate() {
        for (bx_i, x_win) in NS_AVENUES_X.windows(2).enumerate() {
            let x0 = x_win[0] + margin;
            let x1 = x_win[1] - margin;
            let z0 = z_win[0] + margin;
            let z1 = z_win[1] - margin;
            if x1 - x0 < 3.0 || z1 - z0 < 3.0 {
                continue;
            }
            let mid_x = f32::midpoint(x0, x1);
            let mid_z = f32::midpoint(z0, z1);
            let block_dist = (Vec2::new(mid_x, mid_z) - center).length();
            if block_dist > 268.0 {
                continue;
            }
            let block_h = det_hash(
                i32::try_from(bx_i).unwrap_or(0),
                i32::try_from(bz_i).unwrap_or(0),
                0x610c_4b32,
            );
            // ~8% of outer blocks are dense Tiergarten-style pocket parks; ~92% are packed Berlin blocks!
            let is_pocket_park = (block_h % 100) < 8 && block_dist < 195.0;

            // Subdivide near/mid blocks into tight ~9.2 m cells; far horizon (>165 m) uses single macro
            // courtyard silhouettes so the skyline extends seamlessly past fog end without blowing draw budget.
            let bw = x1 - x0;
            let bh = z1 - z0;
            let target_cell = if block_dist > 165.0 {
                16.5_f32
            } else {
                9.2_f32
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "bw and bh are verified >= 3.0 before dividing by target_cell"
            )]
            let cols = ((bw / target_cell).round() as usize).max(1);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "bw and bh are verified >= 3.0 before dividing by target_cell"
            )]
            let rows = ((bh / target_cell).round() as usize).max(1);
            let cell_w = bw / crate::config::usize_to_f32_clamped(cols);
            let cell_h = bh / crate::config::usize_to_f32_clamped(rows);

            if is_pocket_park {
                // Only convert sub-regions completely outside playable grid & Spree into park turf.
                let clipped_out =
                    x1 <= 0.0 || x0 >= WORLD_SIZE_M || z1 <= 0.0 || z0 >= WORLD_SIZE_M;
                let span = spree_bank_span_at_x(mid_x);
                let clears_river = z1 <= span.north_z - 1.5 || z0 >= span.south_z + 1.5;
                if clipped_out && clears_river {
                    let gy = base_y + 0.018;
                    park_grass.push_top_quad(x0, x1, z0, z1, gy, 2.4);
                    park_gravel.push_top_quad(
                        x0 + 0.4,
                        x1 - 0.4,
                        mid_z - 0.65,
                        mid_z + 0.65,
                        gy + 0.012,
                        4.0,
                    );
                    park_gravel.push_top_quad(
                        mid_x - 0.65,
                        mid_x + 0.65,
                        z0 + 0.4,
                        z1 - 0.4,
                        gy + 0.012,
                        4.0,
                    );
                    if let Some(tree) = tree_mesh {
                        for t_idx in 0_i32..16 {
                            let th = det_hash(
                                t_idx,
                                i32::try_from(bx_i * 31 + bz_i).unwrap_or(0),
                                0x733a,
                            );
                            let tx = x0 + 1.6 + hash_unit_f32(th) * (bw - 3.2).max(0.5);
                            let tz =
                                z0 + 1.6 + hash_unit_f32(th.rotate_left(19)) * (bh - 3.2).max(0.5);
                            if (tx - mid_x).abs() < 1.1 || (tz - mid_z).abs() < 1.1 {
                                continue;
                            }
                            spawn_horizon_tree(commands, tree, palette, tx, tz, gy, th);
                        }
                    }
                    continue;
                }
            }

            for r in 0..rows {
                for c in 0..cols {
                    let orig_x = x0 + crate::config::usize_to_f32_clamped(c) * cell_w;
                    let orig_z = z0 + crate::config::usize_to_f32_clamped(r) * cell_h;
                    let Some([cx0, cz0, cw, ch]) =
                        clip_rect_outside_playable(orig_x, orig_z, cell_w, cell_h, 0.45, 3.1)
                    else {
                        continue;
                    };
                    let wx = cx0 + cw * 0.5;
                    let wz = cz0 + ch * 0.5;
                    // Keep continuing Spree river channel clear (clip edge tight to bank!).
                    let span = spree_bank_span_at_x(wx);
                    if cz0 + ch > span.north_z - 1.2 && cz0 < span.south_z + 1.2 {
                        continue;
                    }
                    // Keep AlexTurm plaza clear (with lush grass pad).
                    if (wx - ALEX_TURM_WORLD_POS.x).hypot(wz - ALEX_TURM_WORLD_POS.z) < 7.8 {
                        continue;
                    }
                    let dist = (Vec2::new(wx, wz) - center).length();
                    if dist > 266.0 {
                        continue;
                    }
                    let h = det_hash(
                        i32::try_from(bx_i * 7 + c).unwrap_or(0),
                        i32::try_from(bz_i * 7 + r).unwrap_or(0),
                        0x51a7_901d,
                    );
                    // Tiny 5% courtyard pocket-park scatter inside dense blocks so zero bare beige exists!
                    if (h % 100) < 5 {
                        let gy = base_y + 0.016;
                        park_grass.push_top_quad(
                            cx0 + 0.2,
                            cx0 + cw - 0.2,
                            cz0 + 0.2,
                            cz0 + ch - 0.2,
                            gy,
                            6.0,
                        );
                        if let Some(tree) = tree_mesh {
                            spawn_horizon_tree(commands, tree, palette, wx, wz, gy, h);
                        }
                        continue;
                    }

                    // Mix varied archetypes: 45% HorizonBlock, 35% AltbauA/B/C mini-rows, 20% Plattenbau!
                    let arch_roll = (h >> 12) % 100;
                    let is_near_ring = dist < 96.0;
                    let quarter_turns = u8::try_from((h >> 36) & 3).unwrap_or(0);
                    let yaw = f32::from(quarter_turns) * core::f32::consts::FRAC_PI_2;
                    // Stronger roof contrast: 40% charcoal-slate (0), 40% terracotta (1), 20% russet-umber (2).
                    let roof_roll = (h >> 44) % 10;
                    let roof_idx = if roof_roll < 4 {
                        0_usize
                    } else if roof_roll < 8 {
                        1_usize
                    } else {
                        2_usize
                    };
                    let plaster_idx = usize::try_from((h >> 4) % 7).unwrap_or(0);

                    if dist < 160.0 && ((45..80).contains(&arch_roll) || cw < 6.0 || ch < 6.0) {
                        let sub_w = cw * 0.5;
                        let sub_h = ch * 0.5;
                        let altbaus = [altbau_a, altbau_b, altbau_c];
                        for sr in 0_u8..2 {
                            for sc in 0_u8..2 {
                                let sh = det_hash(
                                    i32::from(sc) + i32::try_from(bx_i * 5 + c).unwrap_or(0),
                                    i32::from(sr) + i32::try_from(bz_i * 5 + r).unwrap_or(0),
                                    0xa17b_a012,
                                );
                                let Some(mesh) =
                                    altbaus[usize::try_from(sh % 3).unwrap_or(0)].or(horizon_block)
                                else {
                                    continue;
                                };
                                let ax = cx0 + (f32::from(sc) + 0.5) * sub_w;
                                let az = cz0 + (f32::from(sr) + 0.5) * sub_h;
                                let h_base = if az > WORLD_SIZE_M + 4.0 { 0.72 } else { 0.80 };
                                let sy = hash_unit_f32(sh.rotate_left(17)).mul_add(0.68, h_base);
                                let sx = ((sub_w - 0.1) / 3.75).clamp(0.85, 1.38);
                                let sz = ((sub_h - 0.1) / 3.75).clamp(0.85, 1.38);
                                let sub_rot = f32::from(u8::try_from((sh >> 8) & 3).unwrap_or(0))
                                    * core::f32::consts::FRAC_PI_2;
                                let sub_p = usize::try_from((sh >> 20) % 7).unwrap_or(0);
                                let sub_r = usize::try_from((sh >> 28) % 3).unwrap_or(0);
                                commands
                                    .spawn((
                                        StaticRiverEntity,
                                        Transform::from_xyz(ax, base_y, az)
                                            .with_rotation(Quat::from_rotation_y(sub_rot))
                                            .with_scale(Vec3::new(sx, sy, sz)),
                                        Visibility::default(),
                                    ))
                                    .with_children(|parent| {
                                        spawn_forge_mesh_children(
                                            parent,
                                            mesh,
                                            palette,
                                            SpawnMeshStyle {
                                                horizon_variant: Some(sub_p),
                                                horizon_roof_variant: Some(sub_r),
                                                no_shadows: true,
                                                simple_windows: dist > 110.0,
                                                ..SpawnMeshStyle::default()
                                            },
                                        );
                                    });
                            }
                        }
                        continue;
                    }

                    let use_plattenbau = arch_roll >= 80;
                    let (chosen, base_fp) = if use_plattenbau {
                        (plattenbau.or(horizon_block), 3.75_f32)
                    } else {
                        (horizon_block, 7.7_f32)
                    };
                    let Some(mesh) = chosen else {
                        continue;
                    };
                    let sx = if use_plattenbau {
                        ((cw - 0.9) / base_fp).clamp(1.1, 2.35)
                    } else {
                        ((cw - 0.35) / base_fp).clamp(0.62, 2.45)
                    };
                    let sz = if use_plattenbau {
                        ((ch - 1.4) / base_fp).clamp(0.95, 1.95)
                    } else {
                        ((ch - 0.35) / base_fp).clamp(0.62, 2.45)
                    };
                    let height_base = if wz > WORLD_SIZE_M + 4.0 {
                        0.76
                    } else if use_plattenbau {
                        0.92
                    } else {
                        0.82
                    };
                    let sy = hash_unit_f32(h.rotate_left(23)).mul_add(0.62, height_base);
                    let rot_scale = if quarter_turns.is_multiple_of(2) {
                        Vec3::new(sx, sy, sz)
                    } else {
                        Vec3::new(sz, sy, sx)
                    };
                    // Always apply muted cohesive horizon plaster tint so outer city reads softly behind Kreuz-Kiez.
                    commands
                        .spawn((
                            StaticRiverEntity,
                            Transform::from_xyz(wx, base_y, wz)
                                .with_rotation(Quat::from_rotation_y(yaw))
                                .with_scale(rot_scale),
                            Visibility::default(),
                        ))
                        .with_children(|parent| {
                            spawn_forge_mesh_children(
                                parent,
                                mesh,
                                palette,
                                SpawnMeshStyle {
                                    horizon_variant: Some(plaster_idx),
                                    horizon_roof_variant: Some(roof_idx),
                                    no_shadows: !is_near_ring,
                                    simple_windows: dist > 110.0,
                                    ..SpawnMeshStyle::default()
                                },
                            );
                            if is_near_ring {
                                let ao_dim = if use_plattenbau { 4.4 } else { 8.6 };
                                spawn_contact_ao_quad(parent, palette, ao_dim, ao_dim, 0.02);
                            }
                        });
                }
            }
        }
    }

    if !park_grass.is_empty() {
        commands.spawn((
            StaticRiverEntity,
            Mesh3d(meshes.add(park_grass.into_mesh(true))),
            MeshMaterial3d(palette.ground_park.clone()),
            Transform::IDENTITY,
            NotShadowCaster,
        ));
    }
    if !park_gravel.is_empty() {
        commands.spawn((
            StaticRiverEntity,
            Mesh3d(meshes.add(park_gravel.into_mesh(false))),
            MeshMaterial3d(palette.park_gravel.clone()),
            Transform::IDENTITY,
            NotShadowCaster,
        ));
    }

    if let Some(tree) = tree_mesh {
        spawn_avenue_tree_rows(commands, tree, palette, base_y);
    }
}

fn spawn_horizon_tree(
    commands: &mut Commands<'_, '_>,
    tree: &crate::materials::CachedForgeMesh,
    palette: &BerlinMaterialPalette,
    wx: f32,
    wz: f32,
    base_y: f32,
    h: u64,
) {
    let s = hash_unit_f32(h.rotate_left(49)).mul_add(0.52, 0.80);
    let yaw = hash_unit_f32(h.rotate_left(9)) * core::f32::consts::TAU;
    let foliage_var = Some(pick_foliage_variant(h.rotate_left(13)));
    commands
        .spawn((
            StaticRiverEntity,
            Transform::from_xyz(wx, base_y, wz)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(s)),
            Visibility::default(),
        ))
        .with_children(|parent| {
            spawn_forge_mesh_children(
                parent,
                tree,
                palette,
                SpawnMeshStyle {
                    foliage_variant: foliage_var,
                    no_shadows: true,
                    ..SpawnMeshStyle::default()
                },
            );
            spawn_contact_ao_quad(parent, palette, 2.6, 2.6, 0.02);
        });
}

fn twin_avenue_median_segments() -> Vec<[f32; 2]> {
    let mut out = Vec::new();
    let pad = AVE_HALF_W + 0.45;
    for win in EW_AVENUES_Z.windows(2) {
        let z0 = (win[0] + pad).max(BOULEVARD_MIN_M);
        let z1 = (win[1] - pad).min(BOULEVARD_MAX_M);
        if z1 <= z0 {
            continue;
        }
        let north_end = z1.min(-0.6);
        if north_end - z0 >= 3.0 {
            out.push([z0, north_end]);
        }
        let south_start = z0.max(WORLD_SIZE_M + 0.6);
        if z1 - south_start >= 3.0 {
            out.push([south_start, z1]);
        }
    }
    out
}

fn boulevard_spot_clear(wx: f32, wz: f32, along_ns: bool, is_river_promenade: bool) -> bool {
    if !(BOULEVARD_MIN_M..=BOULEVARD_MAX_M).contains(&wx)
        || !(BOULEVARD_MIN_M..=BOULEVARD_MAX_M).contains(&wz)
    {
        return false;
    }
    let center = WORLD_SIZE_M * 0.5;
    if (wx - center).hypot(wz - center) > BOULEVARD_MAX_RADIUS_M {
        return false;
    }
    if wx > -2.2 && wx < WORLD_SIZE_M + 2.2 && wz > -2.2 && wz < WORLD_SIZE_M + 2.2 {
        return false;
    }
    if (wx - ALEX_TURM_WORLD_POS.x).hypot(wz - ALEX_TURM_WORLD_POS.z) < ALEX_TURM_CLEAR_RADIUS_M {
        return false;
    }
    let span = spree_bank_span_at_x(wx);
    let river_pad = if is_river_promenade { 1.5 } else { 2.4 };
    if wz > span.north_z - river_pad && wz < span.south_z + river_pad {
        return false;
    }
    if is_near_avenue(wx, wz, 0.12) {
        return false;
    }
    if along_ns {
        !EW_AVENUES_Z
            .iter()
            .any(|&az| (wz - az).abs() < BOULEVARD_CROSS_CLEAR_M)
    } else {
        !NS_AVENUES_X
            .iter()
            .any(|&ax| (wx - ax).abs() < BOULEVARD_CROSS_CLEAR_M)
    }
}

#[derive(Debug, Clone, Copy)]
struct BoulevardTreeSpot {
    wx: f32,
    wz: f32,
    on_grass: bool,
    hash: u64,
}

fn append_ns_boulevard_trees(spots: &mut Vec<BoulevardTreeSpot>) {
    // Inner ring + x = 10/22/50/58 get both sides; twin 50/58 share the centered x = 54 m median;
    // far outer ring alternates sides for a lean draw budget.
    for (a_idx, &ax) in NS_AVENUES_X.iter().enumerate() {
        if !(BOULEVARD_MIN_M..=BOULEVARD_MAX_M).contains(&ax) {
            continue;
        }
        let is_inner = (-50.0..=118.0).contains(&ax);
        let a_i32 = i32::try_from(a_idx).unwrap_or(0);
        for step in -10_i32..=15 {
            let wz = i32_to_f32_clamped(step).mul_add(BOULEVARD_SPACING_M, 2.0);
            let sides: &[f32] = if (ax - 50.0).abs() < 0.1 {
                &[-1.0]
            } else if (ax - 58.0).abs() < 0.1 {
                &[1.0]
            } else if is_inner {
                &[-1.0, 1.0]
            } else if (step + a_i32).rem_euclid(2) == 0 {
                &[-1.0]
            } else {
                &[1.0]
            };
            for &side in sides {
                let wx = side.mul_add(BOULEVARD_SIDE_OFFSET_M, ax);
                if boulevard_spot_clear(wx, wz, true, false) {
                    let s_tag = i32::from(side > 0.0);
                    spots.push(BoulevardTreeSpot {
                        wx,
                        wz,
                        on_grass: false,
                        hash: det_hash(step * 3 + s_tag, a_i32, 0x77e1),
                    });
                }
            }
        }
    }
}

fn append_median_boulevard_trees(spots: &mut Vec<BoulevardTreeSpot>) {
    // Centered Unter den Linden promenade row inside each x = 50..58 m green median island.
    for (m_idx, [mz0, mz1]) in twin_avenue_median_segments().into_iter().enumerate() {
        let usable = (mz1 - mz0) - 6.2;
        if usable <= 0.0 {
            continue;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "usable is verified strictly positive before dividing by 7.5"
        )]
        let count = ((usable / 7.5).floor() as usize) + 1;
        let step_z = if count > 1 {
            usable / crate::config::usize_to_f32_clamped(count - 1)
        } else {
            0.0
        };
        let start_z = if count > 1 {
            mz0 + 3.1
        } else {
            f32::midpoint(mz0, mz1)
        };
        let m_i32 = i32::try_from(m_idx).unwrap_or(0);
        for k in 0..count {
            let wz = crate::config::usize_to_f32_clamped(k).mul_add(step_z, start_z);
            if boulevard_spot_clear(54.0, wz, true, false) {
                let k_i32 = i32::try_from(k).unwrap_or(0);
                spots.push(BoulevardTreeSpot {
                    wx: 54.0,
                    wz,
                    on_grass: true,
                    hash: det_hash(k_i32, m_i32, 0x77e2),
                });
            }
        }
    }
}

fn collect_boulevard_tree_spots() -> Vec<BoulevardTreeSpot> {
    let mut spots = Vec::with_capacity(480);
    append_ns_boulevard_trees(&mut spots);
    append_median_boulevard_trees(&mut spots);

    // East-west outer avenues (z = 14/30/54 and outer parallels).
    for (a_idx, &az) in EW_AVENUES_Z.iter().enumerate() {
        if !(BOULEVARD_MIN_M..=BOULEVARD_MAX_M).contains(&az) {
            continue;
        }
        let is_inner = (-46.0..=114.0).contains(&az);
        let a_i32 = i32::try_from(a_idx).unwrap_or(0);
        for step in -10_i32..=15 {
            let wx = i32_to_f32_clamped(step).mul_add(BOULEVARD_SPACING_M, 2.0);
            let sides: &[f32] = if is_inner {
                &[-1.0, 1.0]
            } else if (step + a_i32).rem_euclid(2) == 0 {
                &[-1.0]
            } else {
                &[1.0]
            };
            for &side in sides {
                let wz = side.mul_add(BOULEVARD_SIDE_OFFSET_M, az);
                if boulevard_spot_clear(wx, wz, false, false) {
                    let s_tag = i32::from(side > 0.0);
                    spots.push(BoulevardTreeSpot {
                        wx,
                        wz,
                        on_grass: false,
                        hash: det_hash(a_i32, step * 3 + s_tag, 0x77e3),
                    });
                }
            }
        }
    }

    // Lush linden rows along the outer Spree grass embankment promenades.
    for step in -14_i32..=22 {
        let wx = i32_to_f32_clamped(step) * 8.5;
        if (-1.0..(WORLD_SIZE_M + 1.0)).contains(&wx)
            || OUTER_BRIDGE_XS
                .iter()
                .any(|&bx| (wx - bx).abs() < BOULEVARD_CROSS_CLEAR_M)
        {
            continue;
        }
        let span = spree_bank_span_at_x(wx);
        for (b_idx, wz) in [span.north_z - 2.7, span.south_z + 2.5]
            .into_iter()
            .enumerate()
        {
            if boulevard_spot_clear(wx, wz, false, true) {
                let b_i32 = i32::try_from(b_idx).unwrap_or(0);
                spots.push(BoulevardTreeSpot {
                    wx,
                    wz,
                    on_grass: true,
                    hash: det_hash(step, b_i32, 0x77e4),
                });
            }
        }
    }
    spots
}

fn spawn_avenue_tree_rows(
    commands: &mut Commands<'_, '_>,
    tree: &crate::materials::CachedForgeMesh,
    palette: &BerlinMaterialPalette,
    base_y: f32,
) {
    let center = WORLD_SIZE_M * 0.5;
    for spot in collect_boulevard_tree_spots() {
        let (s_min, s_span, y_off) = if spot.on_grass {
            (0.80_f32, 0.24_f32, 0.010_f32)
        } else {
            (0.66_f32, 0.22_f32, 0.0_f32)
        };
        let s = hash_unit_f32(spot.hash.rotate_left(49)).mul_add(s_span, s_min);
        let yaw = hash_unit_f32(spot.hash.rotate_left(9)) * core::f32::consts::TAU;
        let foliage_var = Some(pick_foliage_variant(spot.hash.rotate_left(13)));
        let dist = (spot.wx - center).hypot(spot.wz - center);
        let ao_local_y = (0.038 - y_off) / s;
        commands
            .spawn((
                StaticRiverEntity,
                Transform::from_xyz(spot.wx, base_y + y_off, spot.wz)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(s)),
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawn_forge_mesh_children(
                    parent,
                    tree,
                    palette,
                    SpawnMeshStyle {
                        foliage_variant: foliage_var,
                        no_shadows: true,
                        ..SpawnMeshStyle::default()
                    },
                );
                if dist < 115.0 {
                    spawn_contact_ao_quad(parent, palette, 1.85, 1.85, ao_local_y);
                }
            });
    }
}

fn spawn_alex_turm(
    commands: &mut Commands<'_, '_>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    // Landscaped green Tiergarten park plaza framing AlexTurm's base pavilion (no bare white pad!).
    let ax = ALEX_TURM_WORLD_POS.x;
    let az = ALEX_TURM_WORLD_POS.z;
    let base_y = SIDEWALK_CURB_M * 0.45;
    commands.spawn((
        StaticRiverEntity,
        Mesh3d(palette.unit_quad.clone()),
        MeshMaterial3d(palette.park_gravel.clone()),
        Transform::from_xyz(ax, base_y + 0.028, az).with_scale(Vec3::new(9.2, 1.0, 9.2)),
        NotShadowCaster,
    ));
    if let Some(tree) = catalog.get(AssetMeshId::LindenTree) {
        for i in 0_i32..10 {
            let angle = i32_to_f32_clamped(i) * (core::f32::consts::TAU / 10.0) + 0.25;
            let rad = if i.rem_euclid(2) == 0 {
                5.8_f32
            } else {
                6.6_f32
            };
            let tx = ax + angle.cos() * rad;
            let tz = az + angle.sin() * rad;
            if tz > -1.0 {
                continue;
            }
            let h = det_hash(i, 42, 0xa1e7_7233);
            spawn_horizon_tree(commands, tree, palette, tx, tz, base_y + 0.02, h);
        }
    }
    if let Some(fountain) = catalog.get(AssetMeshId::ParkFountain) {
        commands
            .spawn((
                StaticRiverEntity,
                Transform::from_xyz(ax - 5.2, base_y + 0.03, az + 2.4)
                    .with_scale(Vec3::splat(0.75)),
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawn_forge_mesh_children(
                    parent,
                    fountain,
                    palette,
                    SpawnMeshStyle {
                        no_shadows: true,
                        ..SpawnMeshStyle::default()
                    },
                );
                spawn_contact_ao_quad(parent, palette, 2.8, 2.8, 0.02);
            });
    }

    let Some(turm) = catalog.get(AssetMeshId::AlexTurm) else {
        return;
    };
    commands
        .spawn((
            StaticRiverEntity,
            Transform::from_translation(ALEX_TURM_WORLD_POS)
                .with_scale(Vec3::splat(ALEX_TURM_SCALE)),
            Visibility::default(),
        ))
        .with_children(|parent| {
            spawn_forge_mesh_children(parent, turm, palette, SpawnMeshStyle::default());
            spawn_contact_ao_quad(parent, palette, 10.5, 10.5, 0.03);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boulevard_trees_cover_outer_avenues_and_clear_restricted_zones() {
        let spots = collect_boulevard_tree_spots();
        assert!(
            (220..=780).contains(&spots.len()),
            "expected lush yet lean boulevard tree count, got {}",
            spots.len()
        );
        let mut median_north = 0_usize;
        let mut median_south = 0_usize;
        for s in &spots {
            assert!((BOULEVARD_MIN_M..=BOULEVARD_MAX_M).contains(&s.wx));
            assert!((BOULEVARD_MIN_M..=BOULEVARD_MAX_M).contains(&s.wz));
            assert!(
                !(s.wx > -2.2
                    && s.wx < WORLD_SIZE_M + 2.2
                    && s.wz > -2.2
                    && s.wz < WORLD_SIZE_M + 2.2),
                "boulevard tree intruded into playable district at ({}, {})",
                s.wx,
                s.wz
            );
            assert!(
                (s.wx - ALEX_TURM_WORLD_POS.x).hypot(s.wz - ALEX_TURM_WORLD_POS.z)
                    >= ALEX_TURM_CLEAR_RADIUS_M,
                "boulevard tree intruded into AlexTurm ring at ({}, {})",
                s.wx,
                s.wz
            );
            let span = spree_bank_span_at_x(s.wx);
            assert!(
                s.wz <= span.north_z - 1.5 || s.wz >= span.south_z + 1.5,
                "boulevard tree intruded into Spree river at ({}, {})",
                s.wx,
                s.wz
            );
            assert!(
                !is_near_avenue(s.wx, s.wz, 0.1),
                "boulevard tree landed on avenue/curb at ({}, {})",
                s.wx,
                s.wz
            );
            let near_ns = NS_AVENUES_X
                .iter()
                .any(|&ax| (s.wx - ax).abs() < BOULEVARD_CROSS_CLEAR_M);
            let near_ew = EW_AVENUES_Z
                .iter()
                .any(|&az| (s.wz - az).abs() < BOULEVARD_CROSS_CLEAR_M);
            assert!(
                !(near_ns && near_ew),
                "boulevard tree landed inside intersection at ({}, {})",
                s.wx,
                s.wz
            );
            if (s.wx - 54.0).abs() < 0.01 && s.on_grass {
                if s.wz < 0.0 {
                    median_north += 1;
                } else {
                    median_south += 1;
                }
            }
        }
        assert!(median_north >= 4 && median_south >= 4);
    }
}
