//! Ring-1/2 Bevy `0.20.1` tactile Berlin architectural diorama renderer for `BETONGOLD`.
//!
//! Targets `WebGPU` primary, `WebGL2` automatic fallback, and native headless Vulkan
//! (`software_lavapipe`) with `#![forbid(unsafe_code)]`, `Msaa::Off`, `Tonemapping::AgX`,
//! three `wgsl-tmpl` custom PBR `MaterialExtension` shaders (`spree_water`, `berlin_facade`,
//! `berlin_ground`) validated via `naga`, a sealed 360° Berlin horizon ring with `AlexTurm`,
//! four lookdev-calibrated lighting moods, smooth critically-damped diorama camera controls,
//! incremental building sync, autonomous crowds, pooled VFX, exact picking & pin projection,
//! and a colorblind-friendly per-tile heatmap overlay.

#![forbid(unsafe_code)]

pub mod camera;
pub mod config;
pub mod crowds;
pub mod lighting;
pub mod materials;
pub mod overlay;
pub mod picking;
pub mod plugin;
pub mod shaders;
pub mod vfx;
pub mod world;

pub use camera::{
    CameraModePreset, CameraPose, DioramaCamera, DioramaMainCamera, DragButton, DragTracker,
    EDGE_SCROLL_MARGIN_PX, ExactCameraPose, preset_for_camera_mode,
};
pub use config::{
    BetongoldRenderConfig, DEFAULT_RENDER_HEIGHT_PX, DEFAULT_RENDER_WIDTH_PX, DeviceTier,
    OffscreenRenderTarget, RenderBackend, RenderError,
};
pub use crowds::{CrowdAgentEntity, CrowdVisualRegistry};
pub use lighting::{
    BerlinIblLibrary, BerlinIblPair, BerlinSkyDome, LightingRuntimeState, LocalMoodLight,
    MoodLightingPreset, SkyFillLight, SunKeyLight, WarmBounceLight, build_sky_dome_mesh,
    preset_for_mood,
};
pub use materials::{
    AURA_RING_PEAK_UV_RADIUS, BerlinMaterialPalette, CachedForgeMesh, CachedSubmesh, FacadeVariant,
    ForgeMeshCatalog, HybridPbrBank, MipFilterKind, ProceduralDecalTextures, ProceduralTextureBank,
    SpawnMeshStyle, UploadedTextureTriad, is_facade_slot, is_window_slot,
};
pub use overlay::{HEATMAP_QUAD_Y_M, HeatmapOverlayState};
pub use picking::{
    BeaconOverlay, HoverTagOverlay, MAX_MERGE_HINTS, MAX_PICK_DISTANCE_M, MergeHintOverlay,
    OverlayProjectCtx, OwnerBadgeOverlay, PICK_HORIZONTAL_PAD_M, PickHit, PickingOverlayEntity,
    PickingStepOutcome, PickingVisualState, ProjectedOverlays, SynergyLinkOverlay, WorldAabb,
    building_roof_top_y, building_world_aabb, collect_merge_plans, effect_radius_tiles,
    merge_discount_bps, overlay_scale_for_distance, project_floating_popups, project_world_pins,
    ray_intersect_aabb, ray_pick_building_or_tile, world_xz_to_tile,
};
pub use plugin::{BetongoldRenderPlugin, RenderViewState, SimWorldResource};
pub use shaders::{
    BERLIN_FACADE_SHADER_HANDLE, BERLIN_FACADE_TEMPLATE_SRC, BERLIN_GROUND_SHADER_HANDLE,
    BERLIN_GROUND_TEMPLATE_SRC, BERLIN_WINDOW_SHADER_HANDLE, BERLIN_WINDOW_TEMPLATE_SRC,
    BerlinFacadeExtension, BerlinFacadeMaterial, BerlinFacadeUniforms, BerlinGroundExtension,
    BerlinGroundMaterial, BerlinGroundUniforms, BerlinWindowExtension, BerlinWindowMaterial,
    BerlinWindowUniforms, GroundSurfaceKind, SPREE_WATER_SHADER_HANDLE, SPREE_WATER_TEMPLATE_SRC,
    ShaderQualityTier, SpreeWaterExtension, SpreeWaterMaterial, SpreeWaterUniforms,
    expand_shader_template, register_betongold_shaders,
};
pub use vfx::DioramaVfxPool;
pub use world::{
    ALEX_TURM_WORLD_POS, BEACON_RING_Y_M, BeaconArrowEntity, BeaconRingEntity, BuildingRootEntity,
    PLINTH_TRIM_WORLD_Y_M, PlayerPlinthTrim, PlayerRoofPennant, PlinthTrimStyle, PopInAnim,
    RivalPlinthTrim, RotatingTowerCrane, StaticRiverEntity, SwayingTree, TerrainScopedEntity,
    WorldSyncState, asset_for_building, building_yaw_rad, compute_terrain_fingerprint,
};
