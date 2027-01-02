//! Primary `BetongoldRenderPlugin`, `RenderViewState`, and `SimWorldResource` coordinating
//! shaders, materials, lighting, camera, world, crowds, VFX, picking, and heatmap overlay.

use bevy::{
    camera::CameraUpdateSystems, ecs::system::SystemParam, pbr::MaterialPlugin, prelude::*,
    shader::Shader, transform::TransformSystems, window::PrimaryWindow,
};
use bg_kernel::{
    CameraMode, FloatingPopupSnapshot, GamePhase, HeatmapMode, LightingMood, SimState, TileCoord,
    ToolMode, ViewSnapshotMeta, WorldPinSnapshot,
};

use crate::{
    camera::{
        BloomCapabilityChecked, CameraInputParams, DioramaCamera, DioramaMainCamera,
        handle_camera_input, spawn_diorama_camera_system, sync_bloom_capability_system,
        update_diorama_camera,
    },
    config::BetongoldRenderConfig,
    crowds::{
        BargeWakeQuad, CrowdAgentEntity, CrowdVisualRegistry, animate_barge_wakes,
        clear_crowd_agents, setup_crowds_system, sync_crowd_agents,
    },
    lighting::{
        LightingGlobals, LightingQueries, LightingRuntimeState, setup_lighting_system,
        sync_lighting_for_mood,
    },
    materials::{
        BerlinMaterialPalette, DynamicMaterialStorages, ForgeMeshCatalog,
        init_materials_and_meshes_system, sync_dynamic_materials,
    },
    overlay::{HeatmapOverlayState, setup_heatmap_overlay_system, sync_heatmap_overlay},
    picking::{
        BeaconOverlay, GhostModelFilter, GhostModelRootItem, HoverTagOverlay, MergeHintOverlay,
        OverlayProjectCtx, OwnerBadgeOverlay, PickingOverlayFilter, PickingOverlayItem,
        PickingStepCtx, PickingVisualState, SynergyLinkOverlay, project_overlays,
        setup_picking_visuals_system, step_picking_and_ghosts, sync_ghost_building_model,
    },
    shaders::{
        BerlinFacadeMaterial, BerlinGroundMaterial, BerlinWindowMaterial, ShaderQualityTier,
        SpreeWaterMaterial, register_betongold_shaders,
    },
    vfx::{DioramaVfxPool, setup_vfx_pool_system, step_vfx_pool},
    world::{
        BeaconArrowFilter, BeaconRingFilter, BeaconTransformItem, BuildingHoverFilter,
        BuildingRootEntity, CleanHudMarkerFilter, CraneAnimFilter, PlayerPlinthFilter,
        PlayerPlinthTrim, PlinthHighlightKey, PlinthTrimStyle, PopInAnim, PopInAnimFilter,
        RotatingTowerCrane, SwayingTree, TerrainScopedEntity, TreeAnimFilter, WorldSyncState,
        animate_building_hover_springs, animate_buildings, player_plinth_material,
        reset_world_sync, sync_beacon_visuals, sync_world_scene,
    },
};

/// Authoritative Bevy resource wrapping `bg_kernel::SimState` and fixed-step bookkeeping.
#[derive(Resource, Debug)]
pub struct SimWorldResource {
    /// Authoritative Ring-0 simulation state.
    pub sim: SimState,
    /// Fixed-step frame accumulator (`s`).
    pub accumulator_secs: f32,
    /// Set when the world was replaced (preset load / restart / save import) so renderers reset cleanly.
    pub needs_visual_reset: bool,
}

impl Default for SimWorldResource {
    fn default() -> Self {
        Self::new(SimState::new_title(2027))
    }
}

impl SimWorldResource {
    /// Wraps `sim` into a fresh [`SimWorldResource`].
    #[must_use]
    pub const fn new(sim: SimState) -> Self {
        Self {
            sim,
            accumulator_secs: 0.0,
            needs_visual_reset: true,
        }
    }

    /// Replaces the simulation state, resets the step accumulator, and flags a clean visual rebuild.
    pub fn replace(&mut self, sim: SimState) {
        self.sim = sim;
        self.accumulator_secs = 0.0;
        self.needs_visual_reset = true;
    }
}

/// View, lighting, heatmap, HUD, readiness, and pin-projection resource shared with `bg_app`.
#[derive(Resource, Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent orthogonal view/interactivity flags mirrored into bg_app snapshots"
)]
pub struct RenderViewState {
    /// Active camera framing preset mode.
    pub camera_mode: CameraMode,
    /// Last applied camera mode (detects external changes from `bg_app`).
    applied_camera_mode: CameraMode,
    /// Active Berlin lighting & weather mood.
    pub mood: LightingMood,
    /// Active per-tile tactical heatmap overlay.
    pub heatmap: HeatmapMode,
    /// When `true`, hides all UI/ghost overlays for clean blind-critic captures.
    pub clean_hud: bool,
    /// Set by `bg_app` when the DOM pointer currently rests over a HUD element.
    pub pointer_over_ui: bool,
    /// Optional single-finger canvas tap position in logical pixels queued from touch input.
    pub pending_canvas_tap: Option<Vec2>,
    /// Optional preview-only raycast coordinate (updates `locked_preview_tile` without clicking).
    pub pending_canvas_preview: Option<Vec2>,
    /// Set by `bg_app` when JS requests clearing the locked placement preview tile.
    pub clear_preview_requested: bool,
    /// Currently locked tile for mobile tap-to-preview or build-tray drag-and-drop.
    pub locked_preview_tile: Option<TileCoord>,
    /// Normalized `[0..1, 0..1]` projected screen position of [`Self::locked_preview_tile`].
    pub preview_screen_pos: Option<[f32; 2]>,
    /// `true` once `frame_count >= 2` (signals the web loading curtain to lift).
    pub ready: bool,
    /// Total rendered/updated frames since startup.
    pub frame_count: u64,
    /// Lowercase graphics backend label (`"webgpu"`, `"webgl2"`, `"vulkan"`).
    pub renderer_backend: String,
    /// Currently hovered grid tile coordinate.
    pub hovered_tile: Option<TileCoord>,
    /// Currently hovered non-road building ID (`BuildingId.0`), if any.
    pub hovered_building_id: Option<u32>,
    /// `true` when hovering any non-road building in `Inspect`/`MergeBlock`/`Demolish`, or a valid build tile.
    pub hovering_interactive: bool,
    /// Latest world-to-screen projected alert/status pins (updated every frame from active camera).
    pub world_pins: Vec<WorldPinSnapshot>,
    /// Latest world-to-screen projected floating animated popups (for HUD overlays).
    pub floating_popups: Vec<FloatingPopupSnapshot>,
    /// Latest zero-lag projected onboarding beacon pointer above the active beacon building roof.
    pub beacon_pin: Option<BeaconOverlay>,
    /// Latest zero-lag projected ownership pips/badges for `Player` and `Rival` non-road buildings.
    pub owner_badges: Vec<OwnerBadgeOverlay>,
    /// Latest zero-lag projected contextual hover pill above the hovered interactive building.
    pub hover_tag: Option<HoverTagOverlay>,
    /// Latest zero-lag projected mergeable cluster hints when `ToolMode::MergeBlock` is active.
    pub merge_hints: Vec<MergeHintOverlay>,
    /// Latest zero-lag projected synergy placement arcs from the hovered build tile.
    pub synergy_links: Vec<SynergyLinkOverlay>,
    /// Current smoothed camera distance from target (`m`, for lockstep DOM pin zoom scaling).
    pub camera_distance: f32,
    /// Current smoothed camera azimuth yaw (`rad`, for HUD minimap frustum wedge).
    pub camera_yaw_rad: f32,
    /// Current smoothed camera target world `X` (`m`).
    pub camera_target_x: f32,
    /// Current smoothed camera target world `Z` (`m`).
    pub camera_target_z: f32,
}

impl Default for RenderViewState {
    fn default() -> Self {
        Self::for_backend("vulkan")
    }
}

impl RenderViewState {
    /// Creates a [`RenderViewState`] tagged with `renderer_backend`.
    #[must_use]
    pub fn for_backend(renderer_backend: &str) -> Self {
        Self {
            camera_mode: CameraMode::Tactical,
            applied_camera_mode: CameraMode::Tactical,
            mood: LightingMood::Midday,
            heatmap: HeatmapMode::None,
            clean_hud: false,
            pointer_over_ui: false,
            pending_canvas_tap: None,
            pending_canvas_preview: None,
            clear_preview_requested: false,
            locked_preview_tile: None,
            preview_screen_pos: None,
            ready: false,
            frame_count: 0,
            renderer_backend: renderer_backend.to_owned(),
            hovered_tile: None,
            hovered_building_id: None,
            hovering_interactive: false,
            world_pins: Vec::new(),
            floating_popups: Vec::new(),
            beacon_pin: None,
            owner_badges: Vec::new(),
            hover_tag: None,
            merge_hints: Vec::new(),
            synergy_links: Vec::new(),
            camera_distance: 49.0,
            camera_yaw_rad: 0.695,
            camera_target_x: 32.0,
            camera_target_z: 32.0,
        }
    }

    /// Builds a [`ViewSnapshotMeta`] ready to pass into `SimState::build_hud_snapshot`.
    #[must_use]
    pub fn to_snapshot_meta(&self) -> ViewSnapshotMeta {
        ViewSnapshotMeta {
            camera_mode: self.camera_mode,
            mood: self.mood,
            heatmap: self.heatmap,
            ready: self.ready,
            renderer_backend: self.renderer_backend.clone(),
            frame_count: self.frame_count,
            world_pins: self.world_pins.clone(),
            camera_yaw_rad: self.camera_yaw_rad,
            camera_target_x: self.camera_target_x,
            camera_target_z: self.camera_target_z,
            floating_popups: self.floating_popups.clone(),
        }
    }
}

/// Primary Bevy `0.20.1` plugin rendering the `BETONGOLD` Berlin architectural diorama.
#[derive(Debug, Default, Clone, Copy)]
pub struct BetongoldRenderPlugin {
    /// Renderer backend & quality configuration.
    pub config: BetongoldRenderConfig,
}

impl BetongoldRenderPlugin {
    /// Constructs a [`BetongoldRenderPlugin`] with an explicit [`BetongoldRenderConfig`].
    #[must_use]
    pub const fn new(config: BetongoldRenderConfig) -> Self {
        Self { config }
    }
}

impl Plugin for BetongoldRenderPlugin {
    fn build(&self, app: &mut App) {
        let view_state = RenderViewState::for_backend(self.config.backend.as_str());
        app.insert_resource(self.config)
            .insert_resource(view_state)
            .init_resource::<DioramaCamera>()
            .init_resource::<BloomCapabilityChecked>()
            .init_resource::<LightingRuntimeState>()
            .init_resource::<WorldSyncState>()
            .init_resource::<CrowdVisualRegistry>()
            .init_resource::<DioramaVfxPool>()
            .init_resource::<PickingVisualState>()
            .init_resource::<HeatmapOverlayState>();

        if !app.world().contains_resource::<SimWorldResource>() {
            app.init_resource::<SimWorldResource>();
        }

        if app.world().contains_resource::<Assets<Shader>>() {
            let tier = ShaderQualityTier::for_backend(self.config.backend);
            app.world_mut()
                .resource_scope(|_, mut shaders: Mut<'_, Assets<Shader>>| {
                    register_betongold_shaders(&mut shaders, tier);
                });
            if !app.is_plugin_added::<MaterialPlugin<SpreeWaterMaterial>>() {
                app.add_plugins(MaterialPlugin::<SpreeWaterMaterial>::default());
            }
            if !app.is_plugin_added::<MaterialPlugin<BerlinFacadeMaterial>>() {
                app.add_plugins(MaterialPlugin::<BerlinFacadeMaterial>::default());
            }
            if !app.is_plugin_added::<MaterialPlugin<BerlinGroundMaterial>>() {
                app.add_plugins(MaterialPlugin::<BerlinGroundMaterial>::default());
            }
            if !app.is_plugin_added::<MaterialPlugin<BerlinWindowMaterial>>() {
                app.add_plugins(MaterialPlugin::<BerlinWindowMaterial>::default());
            }
        }

        app.add_systems(
            Startup,
            (
                init_materials_and_meshes_system,
                setup_lighting_system,
                spawn_diorama_camera_system,
                setup_crowds_system,
                setup_vfx_pool_system,
                setup_picking_visuals_system,
                setup_heatmap_overlay_system,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                sync_bloom_capability_system,
                drive_camera_input_system,
                drive_picking_and_ghosts_system,
                drive_lighting_and_materials_system,
                drive_world_sync_system,
                drive_beacon_and_pennants_system,
                drive_crowds_system,
                drive_vfx_system,
                drive_heatmap_and_frame_counter_system,
            )
                .chain(),
        )
        .add_systems(
            PostUpdate,
            drive_camera_transform_system
                .before(TransformSystems::Propagate)
                .before(CameraUpdateSystems),
        )
        .add_systems(
            PostUpdate,
            drive_project_overlays_system
                .after(TransformSystems::Propagate)
                .after(CameraUpdateSystems),
        );
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_camera_input_system(
    time: Res<'_, Time>,
    sim_res: Res<'_, SimWorldResource>,
    mut view: ResMut<'_, RenderViewState>,
    mut rig: ResMut<'_, DioramaCamera>,
    mut input: CameraInputParams<'_, '_>,
    cam_query: Query<'_, '_, (&Camera, &GlobalTransform), With<DioramaMainCamera>>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.1);
    if view.camera_mode != view.applied_camera_mode {
        rig.apply_preset(view.camera_mode);
        view.applied_camera_mode = view.camera_mode;
    }
    let interactive = matches!(sim_res.sim.phase, GamePhase::Playing | GamePhase::Endless);
    if interactive {
        rig.sync_auto_zoom_for_stage(sim_res.sim.unlock_stage);
    }
    let allow_left_drag_pan = !matches!(
        sim_res.sim.active_tool,
        ToolMode::BuildRoad
            | ToolMode::BuildAltbau
            | ToolMode::BuildNeubau
            | ToolMode::BuildPlattenbau
    );
    handle_camera_input(
        dt,
        view.pointer_over_ui,
        allow_left_drag_pan,
        interactive,
        &mut rig,
        &mut input,
        &cam_query,
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_lighting_and_materials_system(
    time: Res<'_, Time>,
    view: Res<'_, RenderViewState>,
    sim_res: Res<'_, SimWorldResource>,
    palette: Res<'_, BerlinMaterialPalette>,
    mut globals: LightingGlobals<'_>,
    mut queries: LightingQueries<'_, '_>,
    mut mats: DynamicMaterialStorages<'_>,
) {
    let time_secs = time.elapsed_secs();
    sync_lighting_for_mood(view.mood, time_secs, &mut globals, &mut queries);
    sync_dynamic_materials(
        &palette,
        &globals.state.preset,
        sim_res.sim.maintenance_pct,
        time_secs,
        &mut mats,
    );
}

#[derive(SystemParam)]
struct WorldSyncResources<'w> {
    config: Res<'w, BetongoldRenderConfig>,
    palette: Res<'w, BerlinMaterialPalette>,
    catalog: Res<'w, ForgeMeshCatalog>,
    meshes: ResMut<'w, Assets<Mesh>>,
    state: ResMut<'w, WorldSyncState>,
    crowd_reg: ResMut<'w, CrowdVisualRegistry>,
    vfx_pool: ResMut<'w, DioramaVfxPool>,
}

#[derive(SystemParam)]
struct WorldSyncQueries<'w, 's> {
    terrain_entities: Query<'w, 's, Entity, With<TerrainScopedEntity>>,
    cranes: Query<'w, 's, (&'static mut Transform, &'static RotatingTowerCrane), CraneAnimFilter>,
    pop_ins:
        Query<'w, 's, (Entity, &'static mut Transform, &'static mut PopInAnim), PopInAnimFilter>,
    trees: Query<'w, 's, (&'static mut Transform, &'static SwayingTree), TreeAnimFilter>,
    building_roots:
        Query<'w, 's, (&'static mut Transform, &'static BuildingRootEntity), BuildingHoverFilter>,
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_world_sync_system(
    mut commands: Commands<'_, '_>,
    time: Res<'_, Time>,
    view: Res<'_, RenderViewState>,
    mut sim_res: ResMut<'_, SimWorldResource>,
    mut res: WorldSyncResources<'_>,
    mut queries: WorldSyncQueries<'_, '_>,
) {
    if sim_res.needs_visual_reset {
        reset_world_sync(&mut commands, &mut res.state);
        clear_crowd_agents(&mut commands, &mut res.crowd_reg);
        res.vfx_pool.pending_clear = true;
        sim_res.needs_visual_reset = false;
    }

    sync_world_scene(
        &mut commands,
        &sim_res.sim,
        view.clean_hud,
        &res.config,
        &res.palette,
        &res.catalog,
        &mut res.meshes,
        &mut res.state,
        &queries.terrain_entities,
    );

    let dt = time.delta_secs().clamp(0.0, 0.1);
    animate_buildings(
        &mut commands,
        dt,
        time.elapsed_secs(),
        &mut queries.cranes,
        &mut queries.pop_ins,
        &mut queries.trees,
    );
    animate_building_hover_springs(
        dt,
        view.hovered_building_id,
        view.clean_hud,
        &mut queries.building_roots,
    );
}

#[derive(SystemParam)]
struct MarkerSyncQueries<'w, 's> {
    arrow: Query<'w, 's, BeaconTransformItem, BeaconArrowFilter>,
    ring: Query<'w, 's, BeaconTransformItem, BeaconRingFilter>,
    clean_hud_markers: Query<'w, 's, &'static mut Visibility, CleanHudMarkerFilter>,
    player_plinths: Query<
        'w,
        's,
        (
            &'static PlayerPlinthTrim,
            &'static mut Visibility,
            &'static mut MeshMaterial3d<StandardMaterial>,
        ),
        PlayerPlinthFilter,
    >,
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_beacon_and_pennants_system(
    time: Res<'_, Time>,
    view: Res<'_, RenderViewState>,
    palette: Res<'_, BerlinMaterialPalette>,
    sim_res: Res<'_, SimWorldResource>,
    mut state: ResMut<'_, WorldSyncState>,
    mut queries: MarkerSyncQueries<'_, '_>,
) {
    let clean_hud_changed = state.last_clean_hud != Some(view.clean_hud);
    if clean_hud_changed {
        state.last_clean_hud = Some(view.clean_hud);
        let vis_target = if view.clean_hud {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
        for mut vis in &mut queries.clean_hud_markers {
            *vis = vis_target;
        }
    }

    let highlight_key = PlinthHighlightKey {
        selected: sim_res.sim.selected_building.map(|id| id.0),
        beacon: sim_res.sim.beacon_building_id,
        hovered: if view.clean_hud {
            None
        } else {
            view.hovered_building_id
        },
    };
    if clean_hud_changed
        || state.plinth_materials_dirty
        || state.last_plinth_highlight != Some(highlight_key)
    {
        state.plinth_materials_dirty = false;
        state.last_plinth_highlight = Some(highlight_key);
        for (trim, mut vis, mut mat) in &mut queries.player_plinths {
            let selected_or_beacon = highlight_key.selected == Some(trim.building_id)
                || highlight_key.beacon == Some(trim.building_id);
            let active = selected_or_beacon || highlight_key.hovered == Some(trim.building_id);
            let visible = !view.clean_hud
                && match trim.style {
                    PlinthTrimStyle::ParkActiveOnly => active,
                    PlinthTrimStyle::Standard | PlinthTrimStyle::TransitSubtle => true,
                };
            *vis = if visible {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            mat.0 = player_plinth_material(&palette, trim.style, active, selected_or_beacon);
        }
    }

    sync_beacon_visuals(
        sim_res.sim.beacon_building_id,
        view.clean_hud,
        time.elapsed_secs(),
        &sim_res.sim.grid,
        &state.beacon,
        &mut queries.arrow,
        &mut queries.ring,
    );
}

#[derive(SystemParam)]
struct CrowdSyncParams<'w, 's> {
    config: Res<'w, BetongoldRenderConfig>,
    palette: Res<'w, BerlinMaterialPalette>,
    catalog: Res<'w, ForgeMeshCatalog>,
    crowd_reg: ResMut<'w, CrowdVisualRegistry>,
    agent_tfs:
        Query<'w, 's, &'static mut Transform, (With<CrowdAgentEntity>, Without<BargeWakeQuad>)>,
    wake_tfs:
        Query<'w, 's, &'static mut Transform, (With<BargeWakeQuad>, Without<CrowdAgentEntity>)>,
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_crowds_system(
    mut commands: Commands<'_, '_>,
    time: Res<'_, Time>,
    sim_res: Res<'_, SimWorldResource>,
    mut params: CrowdSyncParams<'_, '_>,
) {
    let time_secs = time.elapsed_secs();
    sync_crowd_agents(
        &mut commands,
        sim_res.sim.agent_samples(),
        time_secs,
        &params.config,
        &params.palette,
        &params.catalog,
        &mut params.crowd_reg,
        &mut params.agent_tfs,
    );
    animate_barge_wakes(time_secs, &mut params.wake_tfs);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_vfx_system(
    time: Res<'_, Time>,
    lighting: Res<'_, LightingRuntimeState>,
    palette: Res<'_, BerlinMaterialPalette>,
    mut camera: ResMut<'_, DioramaCamera>,
    mut sim_res: ResMut<'_, SimWorldResource>,
    mut vfx_pool: ResMut<'_, DioramaVfxPool>,
    mut vfx_visuals: Query<
        '_,
        '_,
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
    >,
) {
    let dt = time.delta_secs().clamp(0.0, 0.1);
    let shake = step_vfx_pool(
        dt,
        lighting.preset.rain_intensity,
        &mut sim_res.sim,
        &camera,
        &palette,
        &mut vfx_pool,
        &mut vfx_visuals,
    );
    if shake > 0.0 {
        camera.add_shake(shake);
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_heatmap_and_frame_counter_system(
    sim_res: Res<'_, SimWorldResource>,
    mut view: ResMut<'_, RenderViewState>,
    mut overlay: ResMut<'_, HeatmapOverlayState>,
    mut quads: Query<'_, '_, (&mut Visibility, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    sync_heatmap_overlay(
        view.heatmap,
        sim_res.sim.revision,
        &sim_res.sim.grid,
        &mut overlay,
        &mut quads,
    );
    view.frame_count = view.frame_count.saturating_add(1);
    if view.frame_count >= 2 {
        view.ready = true;
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_camera_transform_system(
    time: Res<'_, Time>,
    config: Res<'_, BetongoldRenderConfig>,
    mut rig: ResMut<'_, DioramaCamera>,
    mut cameras: Query<'_, '_, (&mut Transform, &mut Projection, &Camera), With<DioramaMainCamera>>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.1);
    update_diorama_camera(dt, time.elapsed_secs(), &config, &mut rig, &mut cameras);
}

#[derive(SystemParam)]
struct PickingSystemParams<'w, 's> {
    commands: Commands<'w, 's>,
    palette: Res<'w, BerlinMaterialPalette>,
    catalog: Res<'w, ForgeMeshCatalog>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    cameras: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<DioramaMainCamera>>,
    ghost_query: Query<'w, 's, PickingOverlayItem, PickingOverlayFilter>,
    model_query: Query<'w, 's, GhostModelRootItem, GhostModelFilter>,
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_picking_and_ghosts_system(
    time: Res<'_, Time>,
    rig: Res<'_, DioramaCamera>,
    mut view: ResMut<'_, RenderViewState>,
    mut sim_res: ResMut<'_, SimWorldResource>,
    mut pick_state: ResMut<'_, PickingVisualState>,
    mut params: PickingSystemParams<'_, '_>,
) {
    let window_opt = params.windows.single().ok();
    let camera_opt = params.cameras.single().ok();
    if view.clear_preview_requested {
        view.clear_preview_requested = false;
        view.locked_preview_tile = None;
    }
    let tap_pos = view.pending_canvas_tap.take();
    let preview_pos = view.pending_canvas_preview.take();
    let ctx = PickingStepCtx {
        pointer_over_ui: view.pointer_over_ui,
        clean_hud: view.clean_hud,
        time_secs: time.elapsed_secs(),
        tap_pos,
        preview_pos,
        window_opt,
        camera_opt,
        palette: &params.palette,
        catalog: &params.catalog,
    };
    let mut locked = view.locked_preview_tile;
    let outcome = step_picking_and_ghosts(
        &ctx,
        &rig,
        &mut locked,
        &mut sim_res.sim,
        &mut pick_state,
        &mut params.ghost_query,
    );
    sync_ghost_building_model(
        &mut params.commands,
        &ctx,
        &sim_res.sim,
        &mut pick_state,
        &mut params.model_query,
    );
    view.locked_preview_tile = locked;
    view.hovered_tile = outcome.hovered_tile;
    view.hovered_building_id = outcome.hovered_building_id;
    view.hovering_interactive = outcome.hovering_interactive;
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drive_project_overlays_system(
    rig: Res<'_, DioramaCamera>,
    catalog: Res<'_, ForgeMeshCatalog>,
    sim_res: Res<'_, SimWorldResource>,
    mut view: ResMut<'_, RenderViewState>,
    cameras: Query<'_, '_, (&Camera, &GlobalTransform), With<DioramaMainCamera>>,
) {
    let overlays = if let Ok((camera, global_tf)) = cameras.single() {
        project_overlays(
            &sim_res.sim,
            &catalog,
            camera,
            global_tf,
            OverlayProjectCtx {
                viewport_px: rig.viewport_px,
                hovered_building_id: view.hovered_building_id,
                clean_hud: view.clean_hud,
            },
        )
    } else {
        crate::picking::ProjectedOverlays::default()
    };
    view.world_pins = overlays.world_pins;
    view.floating_popups = overlays.floating_popups;
    view.beacon_pin = overlays.beacon_pin;
    view.owner_badges = overlays.owner_badges;
    view.hover_tag = overlays.hover_tag;
    view.merge_hints = overlays.merge_hints;
    view.synergy_links = overlays.synergy_links;
    view.preview_screen_pos = if !view.clean_hud
        && matches!(sim_res.sim.phase, GamePhase::Playing | GamePhase::Endless)
        && sim_res.sim.active_tool != ToolMode::Inspect
        && let Some(tile) = view.locked_preview_tile
        && let Ok((camera, global_tf)) = cameras.single()
    {
        let prev = sim_res.sim.compute_hover_preview(tile);
        let center = bg_kernel::tile_center_world(prev.x, prev.z, prev.w.max(1), prev.h.max(1));
        let vp = camera.logical_viewport_size().unwrap_or(rig.viewport_px);
        if vp.x > 1.0 && vp.y > 1.0 {
            camera
                .world_to_viewport(global_tf, Vec3::new(center.x, 2.2, center.z))
                .ok()
                .map(|pt| [pt.x / vp.x, pt.y / vp.y])
        } else {
            None
        }
    } else {
        None
    };
    if view.clean_hud || !matches!(sim_res.sim.phase, GamePhase::Playing | GamePhase::Endless) {
        view.hovering_interactive = false;
    }
    view.camera_distance = rig.distance;
    view.camera_yaw_rad = rig.yaw;
    view.camera_target_x = rig.target.x;
    view.camera_target_z = rig.target.z;
}
