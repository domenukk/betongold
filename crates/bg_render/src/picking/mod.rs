//! Exact 3D ray-AABB cursor picking (with `y = GROUND_Y_M` fallback), floating translucent
//! build/merge ghost footprints, exact effect-radius aura rings on hover, owner-colored hover
//! plinth outlines (`y = 0.21 m`), pulsing golden 3D merge-cluster frames, gentle Stage-2 empty
//! lot dashed emerald hint frame around `(6, 5)`, short left-click tile action / building
//! selection dispatch (never firing after a `> 6 px` pan drag), short right-click modal-tool
//! cancel, and zero-lag world-to-screen overlay projection locked to the exact rendered camera.

pub mod overlays;
pub mod raycast;

use bevy::{camera::Camera, light::NotShadowCaster, prelude::*};
use bg_forge::AssetMeshId;
use bg_kernel::{
    Building, BuildingOwner, GROUND_Y_M, GamePhase, HEIZWERK_RADIUS, HoverPreviewSnapshot,
    MergePlan, SIDEWALK_CURB_M, SimCommand, SimState, TILE_SIZE_M, TerrainKind, TileCoord,
    ToolMode, building_facing_yaw, tile_center_world, tile_index,
};

pub use overlays::{
    BeaconOverlay, HoverTagOverlay, MAX_MERGE_HINTS, MergeHintOverlay, OverlayProjectCtx,
    OwnerBadgeOverlay, ProjectedOverlays, SynergyLinkOverlay, collect_merge_plans,
    merge_discount_bps, overlay_scale_for_distance, project_floating_popups, project_overlays,
    project_world_pins,
};
pub use raycast::{
    MAX_PICK_DISTANCE_M, PICK_HORIZONTAL_PAD_M, PickHit, WorldAabb, building_roof_top_y,
    building_world_aabb, ray_intersect_aabb, ray_pick_building_or_tile, world_xz_to_tile,
};

use crate::{
    camera::{DioramaCamera, DioramaMainCamera},
    materials::{AURA_RING_PEAK_UV_RADIUS, BerlinMaterialPalette, ForgeMeshCatalog},
    world::mesh_util::{build_unit_dashed_frame_mesh, build_unit_frame_mesh},
};

/// World elevation (`m`) for the gentle Stage-2 empty-lot dashed emerald hint at `(6, 5)`.
const STAGE2_LOT_HINT_Y_M: f32 = GROUND_Y_M + 0.205;
/// World elevation (`m`) for owner-colored hover plinth outlines (`emerald` / `gold` / `crimson`).
const HOVER_OUTLINE_Y_M: f32 = GROUND_Y_M + 0.210;
/// World elevation (`m`) for pulsing golden 3D frames around valid mergeable clusters.
const MERGE_HINT_Y_M: f32 = GROUND_Y_M + 0.228;
/// World elevation (`m`) for glowing translucent effect-radius aura rings.
const AURA_RING_Y_M: f32 = GROUND_Y_M + 0.258;
/// World elevation (`m`) for translucent build/merge ghost fill quads.
const GHOST_FILL_Y_M: f32 = GROUND_Y_M + 0.278;
/// World elevation (`m`) for crisp build/merge ghost outline frames.
const GHOST_FRAME_Y_M: f32 = GROUND_Y_M + 0.298;

/// Stage-2 empty-lot hint column (`(6, 5)` immediately north of the starter house).
const STAGE2_HINT_TILE_X: u8 = 6;
/// Stage-2 empty-lot hint row (`(6, 5)` immediately north of the starter house).
const STAGE2_HINT_TILE_Z: u8 = 5;

/// Marker component tagging persistent 3D picking/ghost/aura overlay entities.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct PickingOverlayEntity;

/// Marker component tagging the translucent 3D building ghost preview root entity.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct GhostModelRootEntity;

/// Disjoint ECS query filter for 3D picking/ghost/aura overlay entities.
pub type PickingOverlayFilter = (
    With<PickingOverlayEntity>,
    Without<GhostModelRootEntity>,
    Without<DioramaMainCamera>,
);

/// Disjoint ECS query filter for the translucent 3D building ghost preview root.
pub type GhostModelFilter = (
    With<GhostModelRootEntity>,
    Without<PickingOverlayEntity>,
    Without<DioramaMainCamera>,
);

/// Mutable visual components of a persistent 3D picking/ghost/aura overlay entity.
pub type PickingOverlayItem = (
    &'static mut Transform,
    &'static mut Visibility,
    &'static mut MeshMaterial3d<StandardMaterial>,
);

/// Mutable visual components of the 3D building ghost root entity.
pub type GhostModelRootItem = (&'static mut Transform, &'static mut Visibility);

/// Floating ghost footprint, effect-radius aura ring, hover outline, merge hints, and Stage-2 hint.
#[derive(Resource, Debug, Default)]
pub struct PickingVisualState {
    /// Translucent inner fill quad entity.
    pub fill_entity: Option<Entity>,
    /// Crisp outer pulsing frame entity.
    pub frame_entity: Option<Entity>,
    /// Soft glowing translucent circular effect-radius aura ring entity.
    pub aura_entity: Option<Entity>,
    /// Translucent 3D preview building root entity (rebuilt only when mesh or validity changes).
    pub ghost_model_root: Option<Entity>,
    /// Cached `(AssetMeshId, valid)` signature for [`Self::ghost_model_root`].
    pub ghost_model_key: Option<(AssetMeshId, bool)>,
    /// Flat emerald/gold/crimson plinth outline shown when hovering buildings in `Inspect` mode.
    pub hover_outline_entity: Option<Entity>,
    /// Gentle pulsing emerald dashed frame around `(6, 5)` when Stage 2 and still empty `Land`.
    pub stage2_lot_hint_entity: Option<Entity>,
    /// Pool of up to [`MAX_MERGE_HINTS`] pulsing golden 3D frame rings in `MergeBlock` mode.
    pub merge_hint_entities: Vec<Entity>,
    /// Most recently computed hover preview snapshot.
    pub last_preview: Option<HoverPreviewSnapshot>,
}

/// Named hover/interactivity summary returned from [`step_picking_and_ghosts`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PickingStepOutcome {
    /// Currently hovered grid tile coordinate, if any.
    pub hovered_tile: Option<TileCoord>,
    /// Currently hovered non-road building ID, if any.
    pub hovered_building_id: Option<u32>,
    /// `true` when hovering any non-road building in `Inspect`/`MergeBlock`/`Demolish`, or a valid build tile.
    pub hovering_interactive: bool,
}

/// Returns the adjacency/coverage aura radius in grid tiles for `tool`, if any.
#[must_use]
pub const fn effect_radius_tiles(tool: ToolMode) -> Option<u8> {
    match tool {
        ToolMode::BuildSpaeti | ToolMode::BuildCityPark => Some(3),
        ToolMode::BuildMatchaBistro => Some(4),
        ToolMode::BuildKlangwerkClub | ToolMode::BuildUbahn => Some(5),
        ToolMode::BuildHeizwerk => Some(HEIZWERK_RADIUS),
        _ => None,
    }
}

/// Returns the procedural `bg_forge` 3D mesh used for the translucent placement ghost of `tool`.
#[must_use]
pub const fn ghost_mesh_for_tool(tool: ToolMode) -> Option<AssetMeshId> {
    match tool {
        ToolMode::BuildNeubau => Some(AssetMeshId::PlattenbauLux),
        ToolMode::BuildPlattenbau => Some(AssetMeshId::Plattenbau),
        ToolMode::BuildSpaeti => Some(AssetMeshId::Spaeti),
        ToolMode::BuildMatchaBistro => Some(AssetMeshId::MatchaBistro),
        ToolMode::BuildKlangwerkClub => Some(AssetMeshId::KlangwerkClub),
        ToolMode::BuildHeizwerk => Some(AssetMeshId::Heizwerk),
        ToolMode::BuildPolizeiwache => Some(AssetMeshId::Polizeiwache),
        ToolMode::BuildMegaTower => Some(AssetMeshId::MegaTower),
        ToolMode::BuildCityPark => Some(AssetMeshId::CityPark),
        ToolMode::BuildUbahn => Some(AssetMeshId::UbahnStation),
        _ => None,
    }
}

/// Startup system spawning persistent hidden 3D build/merge ghost, aura ring, hover outline,
/// merge-hint cluster frames, and the Stage-2 empty-lot dashed frame.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
pub fn setup_picking_visuals_system(
    mut commands: Commands<'_, '_>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    palette: Res<'_, BerlinMaterialPalette>,
    mut state: ResMut<'_, PickingVisualState>,
) {
    let fill_mesh = meshes.add(Plane3d::default().mesh().size(1.0, 1.0).build());
    let frame_mesh = meshes.add(build_unit_frame_mesh(0.08));
    let hover_mesh = meshes.add(build_unit_frame_mesh(0.055));
    let merge_hint_mesh = meshes.add(build_unit_frame_mesh(0.065));
    let dashed_mesh = meshes.add(build_unit_dashed_frame_mesh(0.055));

    state.fill_entity = Some(
        commands
            .spawn((
                PickingOverlayEntity,
                Mesh3d(fill_mesh),
                MeshMaterial3d(palette.ghost_valid.clone()),
                Transform::from_xyz(0.0, GHOST_FILL_Y_M, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id(),
    );
    state.frame_entity = Some(
        commands
            .spawn((
                PickingOverlayEntity,
                Mesh3d(frame_mesh),
                MeshMaterial3d(palette.ghost_merge.clone()),
                Transform::from_xyz(0.0, GHOST_FRAME_Y_M, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id(),
    );
    state.aura_entity = Some(
        commands
            .spawn((
                PickingOverlayEntity,
                Mesh3d(palette.unit_quad.clone()),
                MeshMaterial3d(palette.aura_ring_valid.clone()),
                Transform::from_xyz(0.0, AURA_RING_Y_M, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id(),
    );
    state.hover_outline_entity = Some(
        commands
            .spawn((
                PickingOverlayEntity,
                Mesh3d(hover_mesh),
                MeshMaterial3d(palette.neutral_hover_plinth.clone()),
                Transform::from_xyz(0.0, HOVER_OUTLINE_Y_M, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id(),
    );
    state.stage2_lot_hint_entity = Some(
        commands
            .spawn((
                PickingOverlayEntity,
                Mesh3d(dashed_mesh),
                MeshMaterial3d(palette.neutral_hover_plinth.clone()),
                Transform::from_xyz(0.0, STAGE2_LOT_HINT_Y_M, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id(),
    );

    state.merge_hint_entities.clear();
    state.merge_hint_entities.reserve(MAX_MERGE_HINTS);
    for _ in 0..MAX_MERGE_HINTS {
        let entity = commands
            .spawn((
                PickingOverlayEntity,
                Mesh3d(merge_hint_mesh.clone()),
                MeshMaterial3d(palette.ghost_merge.clone()),
                Transform::from_xyz(0.0, MERGE_HINT_Y_M, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id();
        state.merge_hint_entities.push(entity);
    }
}

/// Inputs bundled for updating cursor picking, ghosts, aura ring, hover outlines, and click dispatch.
#[derive(Debug)]
pub struct PickingStepCtx<'a> {
    /// Whether the pointer currently rests over a DOM HUD element.
    pub pointer_over_ui: bool,
    /// When `true`, suppresses ghost/aura/hover overlay rendering (e.g. `clean_hud` capture mode).
    pub clean_hud: bool,
    /// Elapsed runtime seconds for pulsing animations.
    pub time_secs: f32,
    /// Optional single-finger canvas tap position in normalized `[0.0, 1.0]` viewport fractions.
    pub tap_pos: Option<Vec2>,
    /// Optional preview-only raycast in normalized `[0.0, 1.0]` viewport fractions.
    pub preview_pos: Option<Vec2>,
    /// Primary window handle (for desktop cursor logical coordinates).
    pub window_opt: Option<&'a Window>,
    /// Active 3D camera + global transform for viewport-to-world raycasts.
    pub camera_opt: Option<(&'a Camera, &'a GlobalTransform)>,
    /// Material palette.
    pub palette: &'a BerlinMaterialPalette,
    /// Uploaded `bg_forge` mesh catalog (for exact 3D building AABBs & translucent 3D ghosts).
    pub catalog: &'a ForgeMeshCatalog,
}

/// Raycasts the cursor (using logical pixels from `window.cursor_position()` matching Bevy `0.20`'s
/// `camera.viewport_to_world` DPI space) against 3D building AABBs first (then `y = GROUND_Y_M`),
/// updates 3D ghosts, hover outline, merge-cluster rings, and the Stage-2 empty-lot hint, and
/// dispatches short left-click / short right-click actions to `sim`.
pub fn step_picking_and_ghosts(
    ctx: &PickingStepCtx<'_>,
    rig: &DioramaCamera,
    locked_preview_tile: &mut Option<TileCoord>,
    sim: &mut SimState,
    state: &mut PickingVisualState,
    ghost_query: &mut Query<'_, '_, PickingOverlayItem, PickingOverlayFilter>,
) -> PickingStepOutcome {
    let cursor_opt = ctx.window_opt.and_then(Window::cursor_position);
    let interactive = matches!(sim.phase, GamePhase::Playing | GamePhase::Endless);

    // 1. Short right-click (<= 6 px) exits any active modal tool back to Inspect.
    if interactive
        && rig.drag.short_right_click
        && sim.active_tool != ToolMode::Inspect
        && let Err(err) = sim.apply_command(SimCommand::SetTool {
            tool: ToolMode::Inspect,
        })
    {
        tracing::trace!(error = %err, "right-click tool cancel ignored");
    }

    if !interactive || sim.active_tool == ToolMode::Inspect {
        *locked_preview_tile = None;
    }

    // 2. Exact 3D ray-AABB pick against non-road buildings first, then y = GROUND_Y_M fallback.
    // Normalized `[0..1]` touch tap/preview inputs scale against `camera.logical_viewport_size()`
    // so picking stays invariant across any backing-store DPR or canvas scale factor.
    let raycast_logical = |pointer_px: Vec2| -> Option<PickHit> {
        let (camera, global_tf) = ctx.camera_opt?;
        let ray = camera.viewport_to_world(global_tf, pointer_px).ok()?;
        ray_pick_building_or_tile(ray, sim, ctx.catalog)
    };
    let raycast_norm = |norm: Vec2| -> Option<PickHit> {
        let (camera, _) = ctx.camera_opt?;
        let vp = camera.logical_viewport_size().unwrap_or(rig.viewport_px);
        if vp.x <= 1.0 || vp.y <= 1.0 {
            return None;
        }
        raycast_logical(Vec2::new(norm.x * vp.x, norm.y * vp.y))
    };

    if interactive
        && !ctx.clean_hud
        && let Some(preview_norm) = ctx.preview_pos
    {
        *locked_preview_tile = raycast_norm(preview_norm).map(|h| h.tile);
    }

    let (pick_hit, hovered_tile, hovered_building_id) = if !interactive || ctx.clean_hud {
        (None, None, None)
    } else if let Some(tap_norm) = ctx.tap_pos {
        let hit = raycast_norm(tap_norm);
        (
            hit,
            hit.map(|h| h.tile),
            hit.and_then(|h| h.building_id.map(|id| id.0)),
        )
    } else if let Some(locked) = *locked_preview_tile
        && sim.active_tool != ToolMode::Inspect
    {
        let bid = sim.grid.building_at(locked.x, locked.z).map(|b| b.id.0);
        (None, Some(locked), bid)
    } else if !ctx.pointer_over_ui
        && let Some(cursor_px) = cursor_opt
    {
        let hit = raycast_logical(cursor_px);
        (
            hit,
            hit.map(|h| h.tile),
            hit.and_then(|h| h.building_id.map(|id| id.0)),
        )
    } else {
        (None, None, None)
    };

    if sim.hover_tile != hovered_tile {
        sim.set_hover_tile(hovered_tile);
    }

    // 3. Update floating 3D build/merge ghost, aura ring, hover outline, merge hints, and Stage-2 hint.
    let preview = hovered_tile.map(|tile| sim.compute_hover_preview(tile));
    let hovered_bldg = hovered_building_id
        .and_then(|bid| sim.grid.buildings.iter().find(|b| b.id.0 == bid))
        .cloned();
    let merge_plans = if interactive && !ctx.clean_hud && sim.active_tool == ToolMode::MergeBlock {
        collect_merge_plans(sim)
    } else {
        Vec::new()
    };

    update_hover_outline(ctx, sim, hovered_bldg.as_ref(), state, ghost_query);
    update_merge_hint_rings(ctx, &merge_plans, state, ghost_query);
    update_stage2_lot_hint(ctx, interactive, sim, state, ghost_query);
    update_ghost_and_aura_visuals(ctx, sim, preview.as_ref(), state, ghost_query);

    let hovering_interactive = if !interactive || ctx.clean_hud || ctx.pointer_over_ui {
        false
    } else {
        match sim.active_tool {
            ToolMode::Inspect | ToolMode::MergeBlock | ToolMode::Demolish => {
                hovered_building_id.is_some()
            }
            _ => preview.as_ref().is_some_and(|p| p.valid),
        }
    };
    state.last_preview = preview;

    // 4. Short left-click (<= 6 px, set by DioramaCamera on release) OR single-finger touch tap
    // dispatches select/build/merge/demolish cleanly.
    let should_dispatch =
        ctx.tap_pos.is_some() || (rig.drag.short_left_click && !ctx.pointer_over_ui);
    if interactive
        && should_dispatch
        && let Some(hit) = pick_hit
    {
        dispatch_pick_click(sim, hit);
    }

    PickingStepOutcome {
        hovered_tile,
        hovered_building_id,
        hovering_interactive,
    }
}

/// Synchronizes the translucent 3D building ghost silhouette above the hovered or locked lot.
pub fn sync_ghost_building_model(
    commands: &mut Commands<'_, '_>,
    ctx: &PickingStepCtx<'_>,
    sim: &SimState,
    state: &mut PickingVisualState,
    model_query: &mut Query<'_, '_, GhostModelRootItem, GhostModelFilter>,
) {
    let preview = state.last_preview.as_ref();
    let mesh_id_opt = if ctx.clean_hud {
        None
    } else {
        ghost_mesh_for_tool(sim.active_tool)
    };
    let (Some(mesh_id), Some(prev)) = (mesh_id_opt, preview) else {
        if let Some(root) = state.ghost_model_root
            && let Ok((_, mut vis)) = model_query.get_mut(root)
        {
            *vis = Visibility::Hidden;
        }
        return;
    };

    let w = prev.w.max(1);
    let h = prev.h.max(1);
    let center = tile_center_world(prev.x, prev.z, w, h);
    let yaw = building_facing_yaw(&sim.grid, prev.x, prev.z, w, h);
    let bob = (ctx.time_secs * 3.2).sin().mul_add(0.06, 0.08);
    let tf = Transform::from_xyz(center.x, SIDEWALK_CURB_M * 0.45 + bob, center.z)
        .with_rotation(Quat::from_rotation_y(yaw));
    let key = (mesh_id, prev.valid);

    if state.ghost_model_key == Some(key)
        && let Some(root) = state.ghost_model_root
        && let Ok((mut cur_tf, mut vis)) = model_query.get_mut(root)
    {
        *cur_tf = tf;
        *vis = Visibility::Visible;
        return;
    }

    if let Some(old_root) = state.ghost_model_root.take() {
        commands.entity(old_root).despawn();
    }
    state.ghost_model_key = None;

    let Some(cached) = ctx.catalog.get(mesh_id) else {
        return;
    };
    let mat = if prev.valid {
        ctx.palette.ghost_model_valid.clone()
    } else {
        ctx.palette.ghost_model_invalid.clone()
    };
    let mut root = commands.spawn((GhostModelRootEntity, tf, Visibility::Visible));
    root.with_children(|parent| {
        for sub in &cached.submeshes {
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(mat.clone()),
                NotShadowCaster,
            ));
        }
    });
    state.ghost_model_root = Some(root.id());
    state.ghost_model_key = Some(key);
}

fn dispatch_pick_click(sim: &mut SimState, hit: PickHit) {
    if sim.active_tool == ToolMode::Inspect {
        let cmd = match hit.building_id {
            Some(bid) => SimCommand::SelectBuilding { id: bid.0 },
            None => SimCommand::ClearSelection,
        };
        if let Err(err) = sim.apply_command(cmd) {
            tracing::trace!(error = %err, "inspect click ignored");
        }
    } else if let Err(err) = sim.apply_command(SimCommand::TileAction {
        x: hit.tile.x,
        z: hit.tile.z,
    }) {
        tracing::trace!(error = %err, "tile action rejected");
    }
}

fn hide_entity(
    entity_opt: Option<Entity>,
    ghost_query: &mut Query<'_, '_, PickingOverlayItem, PickingOverlayFilter>,
) {
    if let Some(entity) = entity_opt
        && let Ok((_, mut vis, _)) = ghost_query.get_mut(entity)
    {
        *vis = Visibility::Hidden;
    }
}

fn update_hover_outline(
    ctx: &PickingStepCtx<'_>,
    sim: &SimState,
    hovered_bldg: Option<&Building>,
    state: &PickingVisualState,
    ghost_query: &mut Query<'_, '_, PickingOverlayItem, PickingOverlayFilter>,
) {
    let outline_mat = if ctx.clean_hud || sim.active_tool != ToolMode::Inspect {
        None
    } else {
        hovered_bldg.and_then(|bldg| match bldg.owner {
            BuildingOwner::Neutral if sim.unlock_stage >= 2 => {
                Some(ctx.palette.neutral_hover_plinth.clone())
            }
            BuildingOwner::Player | BuildingOwner::Civic => {
                Some(ctx.palette.player_hover_plinth.clone())
            }
            BuildingOwner::Rival => Some(ctx.palette.rival_hover_plinth.clone()),
            BuildingOwner::Neutral => None,
        })
    };

    if let (Some(bldg), Some(mat_handle), Some(entity)) =
        (hovered_bldg, outline_mat, state.hover_outline_entity)
        && let Ok((mut tf, mut vis, mut mat)) = ghost_query.get_mut(entity)
    {
        let center = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
        let pulse = (ctx.time_secs * 4.2).sin().mul_add(0.014, 1.0);
        tf.translation = Vec3::new(center.x, HOVER_OUTLINE_Y_M, center.z);
        tf.scale = Vec3::new(
            (f32::from(bldg.w) * TILE_SIZE_M + 0.24) * pulse,
            1.0,
            (f32::from(bldg.h) * TILE_SIZE_M + 0.24) * pulse,
        );
        *vis = Visibility::Visible;
        mat.0 = mat_handle;
    } else {
        hide_entity(state.hover_outline_entity, ghost_query);
    }
}

fn update_merge_hint_rings(
    ctx: &PickingStepCtx<'_>,
    plans: &[MergePlan],
    state: &PickingVisualState,
    ghost_query: &mut Query<'_, '_, PickingOverlayItem, PickingOverlayFilter>,
) {
    for (idx, &entity) in state.merge_hint_entities.iter().enumerate() {
        let Some(plan) = plans.get(idx) else {
            hide_entity(Some(entity), ghost_query);
            continue;
        };
        if let Ok((mut tf, mut vis, mut mat)) = ghost_query.get_mut(entity) {
            let center = tile_center_world(plan.origin.x, plan.origin.z, plan.w, plan.h);
            let phase = f32::from(u8::try_from(idx).unwrap_or(0)) * 0.55;
            let pulse = (ctx.time_secs * 4.0 + phase).sin().mul_add(0.025, 1.02);
            tf.translation = Vec3::new(center.x, MERGE_HINT_Y_M, center.z);
            tf.scale = Vec3::new(
                (f32::from(plan.w) * TILE_SIZE_M + 0.16) * pulse,
                1.0,
                (f32::from(plan.h) * TILE_SIZE_M + 0.16) * pulse,
            );
            *vis = Visibility::Visible;
            mat.0 = ctx.palette.ghost_merge.clone();
        }
    }
}

fn update_stage2_lot_hint(
    ctx: &PickingStepCtx<'_>,
    interactive: bool,
    sim: &SimState,
    state: &PickingVisualState,
    ghost_query: &mut Query<'_, '_, PickingOverlayItem, PickingOverlayFilter>,
) {
    let show_lot = interactive
        && !ctx.clean_hud
        && sim.unlock_stage == 2
        && tile_index(STAGE2_HINT_TILE_X, STAGE2_HINT_TILE_Z)
            .and_then(|idx| sim.grid.tiles.get(idx))
            .is_some_and(|cell| cell.terrain == TerrainKind::Land && cell.building_id.is_none());

    if show_lot
        && let Some(entity) = state.stage2_lot_hint_entity
        && let Ok((mut tf, mut vis, mut mat)) = ghost_query.get_mut(entity)
    {
        let center = tile_center_world(STAGE2_HINT_TILE_X, STAGE2_HINT_TILE_Z, 1, 1);
        let pulse = (ctx.time_secs * 2.8).sin().mul_add(0.02, 0.96);
        tf.translation = Vec3::new(center.x, STAGE2_LOT_HINT_Y_M, center.z);
        tf.scale = Vec3::new(TILE_SIZE_M * pulse, 1.0, TILE_SIZE_M * pulse);
        *vis = Visibility::Visible;
        mat.0 = ctx.palette.neutral_hover_plinth.clone();
    } else {
        hide_entity(state.stage2_lot_hint_entity, ghost_query);
    }
}

fn update_ghost_and_aura_visuals(
    ctx: &PickingStepCtx<'_>,
    sim: &SimState,
    preview: Option<&HoverPreviewSnapshot>,
    state: &PickingVisualState,
    ghost_query: &mut Query<'_, '_, PickingOverlayItem, PickingOverlayFilter>,
) {
    let tool = sim.active_tool;
    let show_ghost = !ctx.clean_hud && tool != ToolMode::Inspect && preview.is_some();
    if !show_ghost {
        hide_entity(state.fill_entity, ghost_query);
        hide_entity(state.frame_entity, ghost_query);
        hide_entity(state.aura_entity, ghost_query);
        return;
    }

    let Some(prev) = preview else {
        return;
    };
    let center = tile_center_world(prev.x, prev.z, prev.w.max(1), prev.h.max(1));
    let width = f32::from(prev.w.max(1)) * TILE_SIZE_M;
    let depth = f32::from(prev.h.max(1)) * TILE_SIZE_M;
    let is_merge = tool == ToolMode::MergeBlock;
    let pulse = if is_merge {
        (ctx.time_secs * 5.2).sin().mul_add(0.04, 1.02)
    } else {
        1.0
    };

    let fill_mat = if !prev.valid {
        ctx.palette.ghost_invalid.clone()
    } else if is_merge {
        ctx.palette.ghost_merge.clone()
    } else {
        ctx.palette.ghost_valid.clone()
    };

    if let Some(fill) = state.fill_entity
        && let Ok((mut tf, mut vis, mut mat)) = ghost_query.get_mut(fill)
    {
        tf.translation = Vec3::new(center.x, GHOST_FILL_Y_M, center.z);
        tf.scale = Vec3::new(width * 0.96, 1.0, depth * 0.96);
        *vis = Visibility::Visible;
        mat.0 = fill_mat.clone();
    }

    if let Some(frame) = state.frame_entity
        && let Ok((mut tf, mut vis, mut mat)) = ghost_query.get_mut(frame)
    {
        tf.translation = Vec3::new(center.x, GHOST_FRAME_Y_M, center.z);
        tf.scale = Vec3::new(width * pulse, 1.0, depth * pulse);
        *vis = if is_merge || prev.valid {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        mat.0 = if is_merge && prev.valid {
            ctx.palette.ghost_merge.clone()
        } else {
            fill_mat
        };
    }

    if let Some(radius_tiles) = effect_radius_tiles(tool)
        && let Some(aura) = state.aura_entity
        && let Ok((mut tf, mut vis, mut mat)) = ghost_query.get_mut(aura)
    {
        let radius_m = f32::from(radius_tiles) * TILE_SIZE_M;
        let diameter = (radius_m * 2.0) / AURA_RING_PEAK_UV_RADIUS;
        let breathe = (ctx.time_secs * 2.8).sin().mul_add(0.012, 1.0);
        tf.translation = Vec3::new(center.x, AURA_RING_Y_M, center.z);
        tf.scale = Vec3::new(diameter * breathe, 1.0, diameter * breathe);
        *vis = Visibility::Visible;
        mat.0 = if !prev.valid {
            ctx.palette.aura_ring_invalid.clone()
        } else if tool == ToolMode::BuildHeizwerk {
            ctx.palette.aura_ring_utility.clone()
        } else {
            ctx.palette.aura_ring_valid.clone()
        };
    } else {
        hide_entity(state.aura_entity, ghost_query);
    }
}

#[cfg(test)]
mod tests {
    use bevy::camera::{CameraProjection, PerspectiveProjection, RenderTargetInfo};
    use bg_kernel::{Archetype, BuildingKind};

    use super::*;

    #[test]
    fn effect_radius_tiles_matches_contract() {
        assert_eq!(effect_radius_tiles(ToolMode::BuildSpaeti), Some(3));
        assert_eq!(effect_radius_tiles(ToolMode::BuildCityPark), Some(3));
        assert_eq!(effect_radius_tiles(ToolMode::BuildMatchaBistro), Some(4));
        assert_eq!(effect_radius_tiles(ToolMode::BuildKlangwerkClub), Some(5));
        assert_eq!(effect_radius_tiles(ToolMode::BuildUbahn), Some(5));
        assert_eq!(effect_radius_tiles(ToolMode::BuildHeizwerk), Some(8));
        assert_eq!(effect_radius_tiles(ToolMode::BuildNeubau), None);
        assert_eq!(effect_radius_tiles(ToolMode::BuildAltbau), None);
        assert_eq!(effect_radius_tiles(ToolMode::Inspect), None);
    }

    #[test]
    fn ghost_mesh_for_tool_maps_all_buildable_buildings() {
        assert_eq!(
            ghost_mesh_for_tool(ToolMode::BuildNeubau),
            Some(AssetMeshId::PlattenbauLux)
        );
        assert_eq!(
            ghost_mesh_for_tool(ToolMode::BuildSpaeti),
            Some(AssetMeshId::Spaeti)
        );
        assert_eq!(
            ghost_mesh_for_tool(ToolMode::BuildMatchaBistro),
            Some(AssetMeshId::MatchaBistro)
        );
        assert_eq!(
            ghost_mesh_for_tool(ToolMode::BuildCityPark),
            Some(AssetMeshId::CityPark)
        );
        assert_eq!(ghost_mesh_for_tool(ToolMode::BuildRoad), None);
        assert_eq!(ghost_mesh_for_tool(ToolMode::Inspect), None);
        assert_eq!(ghost_mesh_for_tool(ToolMode::Demolish), None);
    }

    #[test]
    fn touch_tap_pick_selects_neutral_building_and_builds_on_empty_tile() {
        let mut projection = PerspectiveProjection::default();
        projection.update(390.0, 844.0);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(390, 844),
            scale_factor: 1.0,
        });
        let global_tf = GlobalTransform::from(
            Transform::from_xyz(42.0, 34.0, 44.0).looking_at(Vec3::new(26.0, 0.0, 26.0), Vec3::Y),
        );

        let mut sim = SimState::new_game(Archetype::RentShark, 2027);
        sim.unlock_stage = 6;
        sim.cash_eur = 100_000;
        let mut meshes = Assets::<Mesh>::default();
        let catalog = ForgeMeshCatalog::build_all(&mut meshes);

        // 1. Tap a neutral non-starter building in Inspect mode -> selects it.
        let neutral = sim
            .grid
            .buildings
            .iter()
            .find(|b| b.owner == BuildingOwner::Neutral && b.kind.is_residential())
            .cloned()
            .expect("neutral residential building exists");
        let n_world = tile_center_world(neutral.x, neutral.z, 1, 1);
        let n_screen = camera
            .world_to_viewport(&global_tf, Vec3::new(n_world.x, 1.5, n_world.z))
            .expect("neutral projects to viewport");
        let n_ray = camera
            .viewport_to_world(&global_tf, n_screen)
            .expect("valid viewport ray");
        let n_hit = ray_pick_building_or_tile(n_ray, &sim, &catalog).expect("tap hits neutral");
        assert_eq!(n_hit.building_id, Some(neutral.id));
        dispatch_pick_click(&mut sim, n_hit);
        assert_eq!(sim.selected_building, Some(neutral.id));

        // 2. Tap empty land tile (6, 5) with BuildCityPark active -> builds CityPark.
        sim.active_tool = ToolMode::BuildCityPark;
        let prev_parks = sim.grid.count_kind(BuildingKind::CityPark);
        let e_world = tile_center_world(6, 5, 1, 1);
        let e_screen = camera
            .world_to_viewport(&global_tf, Vec3::new(e_world.x, GROUND_Y_M, e_world.z))
            .expect("empty lot projects to viewport");
        let e_ray = camera
            .viewport_to_world(&global_tf, e_screen)
            .expect("valid empty-lot ray");
        let e_hit = ray_pick_building_or_tile(e_ray, &sim, &catalog).expect("tap hits empty tile");
        assert_eq!(e_hit.tile, TileCoord::new(6, 5));
        dispatch_pick_click(&mut sim, e_hit);
        assert_eq!(sim.grid.count_kind(BuildingKind::CityPark), prev_parks + 1);
    }

    #[test]
    fn normalized_picking_is_invariant_across_dpr_scale_factors() {
        let global_tf = GlobalTransform::from(
            Transform::from_xyz(42.0, 34.0, 44.0).looking_at(Vec3::new(26.0, 0.0, 26.0), Vec3::Y),
        );
        let sim = SimState::new_game(Archetype::RentShark, 2027);
        let mut meshes = Assets::<Mesh>::default();
        let catalog = ForgeMeshCatalog::build_all(&mut meshes);

        let pick_norm = |phys_w: u32, phys_h: u32, scale: f32, norm: Vec2| -> Option<TileCoord> {
            let log_w = crate::config::u32_to_f32_clamped(phys_w) / scale;
            let log_h = crate::config::u32_to_f32_clamped(phys_h) / scale;
            let mut projection = PerspectiveProjection::default();
            projection.update(log_w, log_h);
            let mut camera = Camera::default();
            camera.computed.clip_from_view = projection.get_clip_from_view();
            camera.computed.target_info = Some(RenderTargetInfo {
                physical_size: UVec2::new(phys_w, phys_h),
                scale_factor: scale,
            });
            let vp = camera.logical_viewport_size().expect("logical viewport");
            let ray = camera
                .viewport_to_world(&global_tf, Vec2::new(norm.x * vp.x, norm.y * vp.y))
                .expect("valid ray");
            ray_pick_building_or_tile(ray, &sim, &catalog).map(|h| h.tile)
        };

        for norm in [Vec2::new(0.5, 0.5), Vec2::new(0.75, 0.72), Vec2::new(0.22, 0.80)] {
            let dpr1 = pick_norm(390, 844, 1.0, norm);
            let dpr3_capped = pick_norm(585, 1266, 3.0, norm);
            let dpr3_full = pick_norm(1170, 2532, 3.0, norm);
            assert!(dpr1.is_some(), "expected tile hit for norm {norm:?}");
            assert_eq!(dpr1, dpr3_capped, "dpr3 capped mismatch for {norm:?}");
            assert_eq!(dpr1, dpr3_full, "dpr3 full mismatch for {norm:?}");
        }
    }
}
