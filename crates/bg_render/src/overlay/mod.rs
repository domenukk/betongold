//! Toggleable per-tile tactical heatmap overlay (`Rent`, `Hype`, `Unrest`, `Utility`) rendered as
//! crisp translucent quads at `y = 0.04 m` using a colorblind-friendly sequential palette.

use bevy::{light::NotShadowCaster, material::AlphaMode, prelude::*};
use bg_kernel::{
    BuildingKind, CityGrid, GRID_SIZE, GRID_SIZE_U8, HeatmapMode, TILE_COUNT, TILE_SIZE_M,
    TerrainKind, tile_index,
};

use crate::config::{FNV1A_OFFSET_BASIS, fnv1a_mix_u64, u32_to_f32_clamped};

/// Elevation of heatmap overlay quads (`m`, cleanly above park turf `0.161 m` and plinths `0.173 m`).
pub const HEATMAP_QUAD_Y_M: f32 = 0.178;

/// Discrete quantized color bucket count for pooled heatmap materials (zero per-tile allocations).
const HEATMAP_BUCKET_COUNT: usize = 9;

/// Tracks the 256 persistent heatmap tile quad entities and quantized material handles.
#[derive(Resource, Debug, Default)]
pub struct HeatmapOverlayState {
    /// One quad entity per grid tile (`len == TILE_COUNT` after startup).
    pub tile_entities: Vec<Entity>,
    /// Last rendered heatmap mode.
    pub active_mode: HeatmapMode,
    /// Last rendered grid/mode fingerprint.
    pub last_fingerprint: u64,
    /// Pooled translucent materials per mode family (9-step sequential ramp).
    pub rent_buckets: Vec<Handle<StandardMaterial>>,
    /// Sequential ramp for hype (`cream -> teal -> deep-indigo`).
    pub hype_buckets: Vec<Handle<StandardMaterial>>,
    /// Sequential ramp for unrest (`cream -> warm-amber -> vermilion`).
    pub unrest_buckets: Vec<Handle<StandardMaterial>>,
    /// Binary/coverage ramp for utility (`unpowered slate-amber -> powered sky-teal`).
    pub utility_buckets: Vec<Handle<StandardMaterial>>,
}

fn lerp_srgba(a: [f32; 4], b: [f32; 4], t: f32) -> Color {
    let k = t.clamp(0.0, 1.0);
    Color::srgba(
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
        a[3] + (b[3] - a[3]) * k,
    )
}

fn build_ramp(
    materials: &mut Assets<StandardMaterial>,
    low: [f32; 4],
    mid: [f32; 4],
    high: [f32; 4],
) -> Vec<Handle<StandardMaterial>> {
    let mut out = Vec::with_capacity(HEATMAP_BUCKET_COUNT);
    let max_idx = u32_to_f32_clamped(u32::try_from(HEATMAP_BUCKET_COUNT - 1).unwrap_or(8));
    for i in 0..HEATMAP_BUCKET_COUNT {
        let t = u32_to_f32_clamped(u32::try_from(i).unwrap_or(0)) / max_idx;
        let color = if t < 0.5 {
            lerp_srgba(low, mid, t * 2.0)
        } else {
            lerp_srgba(mid, high, (t - 0.5) * 2.0)
        };
        let lin = color.to_linear();
        out.push(materials.add(StandardMaterial {
            base_color: color,
            emissive: LinearRgba::rgb(lin.red * 0.45, lin.green * 0.45, lin.blue * 0.45),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 1.0,
            ..StandardMaterial::default()
        }));
    }
    out
}

/// Startup system spawning the 256 hidden heatmap tile quads and quantized colorblind-safe ramps.
pub fn setup_heatmap_overlay_system(
    mut commands: Commands<'_, '_>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<StandardMaterial>>,
) {
    // Cividis/Viridis-inspired architectural sequential ramps (zero harsh neon red/green pairs).
    let rent_buckets = build_ramp(
        &mut materials,
        [0.95, 0.91, 0.72, 0.28],
        [0.90, 0.68, 0.20, 0.48],
        [0.48, 0.22, 0.58, 0.64],
    );
    let hype_buckets = build_ramp(
        &mut materials,
        [0.86, 0.90, 0.88, 0.22],
        [0.24, 0.64, 0.68, 0.48],
        [0.14, 0.28, 0.62, 0.66],
    );
    let unrest_buckets = build_ramp(
        &mut materials,
        [0.94, 0.91, 0.82, 0.16],
        [0.92, 0.60, 0.18, 0.50],
        [0.74, 0.18, 0.16, 0.68],
    );
    let utility_buckets = build_ramp(
        &mut materials,
        [0.78, 0.42, 0.18, 0.46],
        [0.48, 0.62, 0.72, 0.40],
        [0.14, 0.58, 0.78, 0.56],
    );

    let quad_mesh = meshes.add(
        Plane3d::default()
            .mesh()
            .size(TILE_SIZE_M - 0.16, TILE_SIZE_M - 0.16)
            .build(),
    );
    let default_mat = rent_buckets
        .first()
        .cloned()
        .unwrap_or_else(|| materials.add(StandardMaterial::default()));

    let mut tile_entities = Vec::with_capacity(TILE_COUNT);
    for tz in 0..GRID_SIZE_U8 {
        for tx in 0..GRID_SIZE_U8 {
            let cx = (f32::from(tx) + 0.5) * TILE_SIZE_M;
            let cz = (f32::from(tz) + 0.5) * TILE_SIZE_M;
            let entity = commands
                .spawn((
                    Mesh3d(quad_mesh.clone()),
                    MeshMaterial3d(default_mat.clone()),
                    Transform::from_xyz(cx, HEATMAP_QUAD_Y_M, cz),
                    Visibility::Hidden,
                    NotShadowCaster,
                ))
                .id();
            tile_entities.push(entity);
        }
    }

    commands.insert_resource(HeatmapOverlayState {
        tile_entities,
        active_mode: HeatmapMode::None,
        last_fingerprint: 0,
        rent_buckets,
        hype_buckets,
        unrest_buckets,
        utility_buckets,
    });
}

fn bucket_index(normalized: f32) -> usize {
    let clamped = normalized.clamp(0.0, 1.0);
    let scaled = (clamped
        * u32_to_f32_clamped(u32::try_from(HEATMAP_BUCKET_COUNT - 1).unwrap_or(8)))
    .round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "scaled is clamped to [0, HEATMAP_BUCKET_COUNT - 1]"
    )]
    {
        (scaled as usize).min(HEATMAP_BUCKET_COUNT - 1)
    }
}

fn tile_metric_bucket(grid: &CityGrid, tx: u8, tz: u8, mode: HeatmapMode) -> Option<usize> {
    let idx = tile_index(tx, tz)?;
    let cell = grid.tiles.get(idx)?;
    if matches!(cell.terrain, TerrainKind::Water | TerrainKind::Bridge) {
        return None;
    }
    match mode {
        HeatmapMode::None => None,
        HeatmapMode::Hype => Some(bucket_index(cell.hype / 100.0)),
        HeatmapMode::Unrest => Some(bucket_index(cell.unrest / 100.0)),
        HeatmapMode::Utility => {
            if cell.powered && cell.connected {
                Some(HEATMAP_BUCKET_COUNT - 1)
            } else if cell.powered {
                Some(HEATMAP_BUCKET_COUNT - 2)
            } else if cell.building_id.is_some() {
                Some(0)
            } else {
                Some(2)
            }
        }
        HeatmapMode::Rent => {
            let bid = cell.building_id?;
            let bldg = grid.buildings.iter().find(|b| b.id == bid)?;
            if !bldg.kind.is_residential() || bldg.kind == BuildingKind::Road {
                return None;
            }
            Some(bucket_index((bldg.effective_rent_eur_sqm - 6.0) / 36.0))
        }
    }
}

/// Synchronizes heatmap quad visibility and colors when `mode` or `revision` changes.
pub fn sync_heatmap_overlay(
    mode: HeatmapMode,
    revision: u64,
    grid: &CityGrid,
    state: &mut HeatmapOverlayState,
    quads: &mut Query<'_, '_, (&mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    let mode_tag = match mode {
        HeatmapMode::None => 0_u64,
        HeatmapMode::Rent => 1_u64,
        HeatmapMode::Hype => 2_u64,
        HeatmapMode::Unrest => 3_u64,
        HeatmapMode::Utility => 4_u64,
    };
    let fp = fnv1a_mix_u64(fnv1a_mix_u64(FNV1A_OFFSET_BASIS, mode_tag), revision);
    if state.active_mode == mode && state.last_fingerprint == fp {
        return;
    }
    state.active_mode = mode;
    state.last_fingerprint = fp;

    if mode == HeatmapMode::None {
        for &entity in &state.tile_entities {
            if let Ok((mut vis, _)) = quads.get_mut(entity) {
                *vis = Visibility::Hidden;
            }
        }
        return;
    }

    let ramp = match mode {
        HeatmapMode::Rent => &state.rent_buckets,
        HeatmapMode::Hype => &state.hype_buckets,
        HeatmapMode::Unrest => &state.unrest_buckets,
        HeatmapMode::Utility => &state.utility_buckets,
        HeatmapMode::None => return,
    };

    for tz in 0..GRID_SIZE_U8 {
        for tx in 0..GRID_SIZE_U8 {
            let idx = usize::from(tz) * GRID_SIZE + usize::from(tx);
            let Some(&entity) = state.tile_entities.get(idx) else {
                continue;
            };
            let Ok((mut vis, mut mat_comp)) = quads.get_mut(entity) else {
                continue;
            };
            if let Some(bucket) = tile_metric_bucket(grid, tx, tz, mode)
                && let Some(handle) = ramp.get(bucket)
            {
                *vis = Visibility::Visible;
                mat_comp.0 = handle.clone();
            } else {
                *vis = Visibility::Hidden;
            }
        }
    }
}
