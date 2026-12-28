//! World scene construction and incremental synchronization: `16×16` Berlin terrain,
//! Spree river embankments & bridges, sealed 360° horizon ring with `AlexTurm`, incremental
//! `SimState` buildings, streetlamps, and linden park trees.

pub mod buildings;
pub mod horizon;
pub mod markers;
pub mod mesh_util;
pub mod props;
pub mod reserve;
pub mod terrain;

use bevy::prelude::*;
use bg_kernel::SimState;

pub use buildings::{
    BuildingHoverFilter, BuildingRootEntity, CraneAnimFilter, PopInAnim, PopInAnimFilter,
    RotatingTowerCrane, SpawnedBuildingRecord, SwayingTree, SyncBuildingsParams, TreeAnimFilter,
    WorldSyncState, animate_building_hover_springs, animate_buildings, asset_for_building,
    building_yaw_rad, has_road_at, spawn_street_props_and_lamps, sync_buildings,
};
pub use horizon::{ALEX_TURM_WORLD_POS, spawn_horizon_ring};
pub use markers::{
    BEACON_RING_Y_M, BeaconArrowEntity, BeaconArrowFilter, BeaconRingEntity, BeaconRingFilter,
    BeaconTransformItem, BeaconVisualState, CleanHudMarkerFilter, PLINTH_TRIM_WORLD_Y_M,
    PlayerPlinthFilter, PlayerPlinthTrim, PlayerRoofPennant, PlinthHighlightKey, PlinthTrimStyle,
    RivalPlinthTrim, ensure_beacon_entities, player_plinth_material, roof_y_for_building,
    spawn_courtyard_spec_accents, spawn_ownership_markers, sync_beacon_visuals,
};
pub use mesh_util::{
    BoxSpec, MeshBatch, RiverBankSpan, build_beacon_diamond_mesh, build_spree_water_mesh,
    build_unit_dashed_frame_mesh, build_unit_frame_mesh, build_unit_plinth_frame_mesh,
    is_inside_spree_world, spree_bank_span_at_x,
};
pub use terrain::{
    StaticRiverEntity, TerrainScopedEntity, compute_terrain_fingerprint, rebuild_terrain,
    spawn_static_river,
};

use crate::{
    config::BetongoldRenderConfig,
    materials::{BerlinMaterialPalette, ForgeMeshCatalog},
};

/// Synchronizes the static Spree/horizon ring (once), `16×16` terrain/roads (on layout change),
/// and placed buildings (incrementally keyed by `BuildingId` + visual state hash).
#[expect(
    clippy::too_many_arguments,
    reason = "Internal world sync helper invoked by BetongoldRenderPlugin"
)]
pub fn sync_world_scene(
    commands: &mut Commands<'_, '_>,
    sim: &SimState,
    clean_hud: bool,
    config: &BetongoldRenderConfig,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    meshes: &mut Assets<Mesh>,
    state: &mut WorldSyncState,
    terrain_entities: &Query<'_, '_, Entity, With<TerrainScopedEntity>>,
) {
    if !state.static_env_spawned {
        spawn_static_river(commands, meshes, palette);
        spawn_horizon_ring(commands, meshes, palette, catalog);
        state.static_env_spawned = true;
    }

    let fp =
        compute_terrain_fingerprint(&sim.grid) ^ ((sim.scenario as u64).wrapping_mul(0x9e37_79b9));
    if state.terrain_fingerprint != Some(fp) {
        for entity in terrain_entities {
            commands.entity(entity).despawn();
        }
        rebuild_terrain(commands, &sim.grid, meshes, palette, catalog);
        reserve::spawn_landmark_reserve(
            commands,
            &sim.grid,
            sim.scenario,
            meshes,
            palette,
            catalog,
        );
        spawn_street_props_and_lamps(commands, &sim.grid, config, palette, catalog);
        props::spawn_residential_firewalls(commands, &sim.grid, meshes, palette);
        state.terrain_fingerprint = Some(fp);
    }

    let mut bldg_params = SyncBuildingsParams {
        palette,
        catalog,
        state,
        meshes,
    };
    sync_buildings(
        commands,
        &sim.grid,
        sim.selected_building,
        sim.maintenance_pct,
        clean_hud,
        &mut bldg_params,
    );
}

/// Clears tracked buildings and terrain fingerprint so the next sync rebuilds cleanly
/// without pop-in animation (used when loading a preset or importing a save).
pub fn reset_world_sync(commands: &mut Commands<'_, '_>, state: &mut WorldSyncState) {
    for (_, rec) in state.buildings.drain() {
        commands.entity(rec.entity).despawn();
    }
    state.terrain_fingerprint = None;
    state.suppress_next_pop_in = true;
    state.plinth_materials_dirty = true;
}
