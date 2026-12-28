//! Zero-lag world-to-screen projection of alert pins, floating popups, onboarding beacon pin,
//! ownership badges, contextual hover tags, mergeable cluster hints, and synergy placement arcs
//! (`docs/CONTRACTS_V4.md`, `docs/CONTRACTS_V5.md`).

use bevy::{camera::Camera, prelude::*};
use bg_kernel::{
    Building, BuildingCondition, BuildingKind, BuildingOwner, FloatingPopupSnapshot, GamePhase,
    MAX_SYNERGY_LINKS, MergePlan, RentTier, SimState, TILE_COUNT, ToolMode, UPGRADE_DURATION_TICKS,
    WorldPinSnapshot, compute_synergy_links, rival_buyout_cost_eur, tile_center_world, tile_index,
};
use serde::{Deserialize, Serialize};

use crate::{materials::ForgeMeshCatalog, picking::raycast::building_roof_top_y};

/// World-space anchor height (`m`) at the hovered build tile for projected synergy arcs.
const SYNERGY_FROM_Y_M: f32 = 2.0;

/// World-space anchor height (`m`) near the target building roof for projected synergy arcs.
const SYNERGY_TO_Y_M: f32 = 5.4;

/// Maximum number of distinct non-overlapping mergeable cluster hints emitted simultaneously.
pub const MAX_MERGE_HINTS: usize = 6;

const fn default_occupancy_pct() -> u8 {
    100
}

/// Zero-lag projected onboarding beacon pointer floating above the active beacon building roof.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BeaconOverlay {
    /// Normalized viewport `X` in `[0.0, 1.0]` when `visible` (clamped `[-0.2, 1.2]` when offscreen).
    pub sx: f32,
    /// Normalized viewport `Y` in `[0.0, 1.0]` when `visible` (clamped `[-0.2, 1.2]` when offscreen).
    pub sy: f32,
    /// `true` when the projected anchor lies in front of the camera and inside `[0.0, 1.0]`.
    pub visible: bool,
    /// Authoritative target building ID (`BuildingId.0`).
    pub building_id: u32,
    /// Beacon kind: `"your_house"` (Stage 1), `"buy_neighbor"` (Stage 2), or `"merge_target"` (Stage 3+).
    pub kind: String,
}

/// Zero-lag projected ownership pip/badge above a `Player` or `Rival` non-road building roof.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnerBadgeOverlay {
    /// Authoritative building ID (`BuildingId.0`).
    pub id: u32,
    /// Normalized viewport `X` in `[0.0, 1.0]`.
    pub sx: f32,
    /// Normalized viewport `Y` in `[0.0, 1.0]`.
    pub sy: f32,
    /// Owner tag: `"player"` or `"rival"`.
    pub owner: String,
    /// Rent tier tag: `"fair"`, `"greedy"`, `"shark"`, or `"ultra"`.
    pub rent_tier: String,
    /// Effective rent rounded to the nearest integer `€/m²`.
    pub rent_eur_sqm: u16,
    /// `true` when this building is currently selected.
    pub selected: bool,
    /// `true` when this building is currently hovered.
    pub hovered: bool,
    /// `true` when `condition == BuildingCondition::Upgrading`.
    pub upgrading: bool,
    /// Upgrade completion percentage (`0..=100`).
    pub upgrade_pct: u8,
    /// Current occupancy percentage (`10..=100`; defaults to `100` for legacy payloads).
    #[serde(default = "default_occupancy_pct")]
    pub occupancy_pct: u8,
}

/// Zero-lag projected synergy arc link from a hovered build tile to an affected player building.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SynergyLinkOverlay {
    /// Normalized viewport `X` of the hovered build tile center (`y = 2.0 m`).
    pub from_sx: f32,
    /// Normalized viewport `Y` of the hovered build tile center (`y = 2.0 m`).
    pub from_sy: f32,
    /// Normalized viewport `X` of the affected target building center (`y = 5.4 m`).
    pub to_sx: f32,
    /// Normalized viewport `Y` of the affected target building center (`y = 5.4 m`).
    pub to_sy: f32,
    /// Signed percentage impact delta (e.g. `+18`, `+28`, `-15`).
    pub delta_pct: i16,
    /// Semantic link kind: `"hype"`, `"value"`, `"power"`, `"smog"`, `"noise"`, or `"calm"`.
    pub kind: String,
}

/// Zero-lag projected contextual hover pill above the currently hovered interactive building.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HoverTagOverlay {
    /// Normalized viewport `X` in `[0.0, 1.0]`.
    pub sx: f32,
    /// Normalized viewport `Y` in `[0.0, 1.0]`.
    pub sy: f32,
    /// `true` when the projected anchor lies inside the viewport.
    pub visible: bool,
    /// Tag kind: `"buy"`, `"buy_locked"`, `"player"`, `"rival"`, `"merge"`, or `"demolish"`.
    pub kind: String,
    /// Contextual EUR amount (buy price, monthly rent, buyout cost, merge cost, or `0`).
    pub amount_eur: i64,
    /// Authoritative hovered building ID (`BuildingId.0`).
    pub building_id: u32,
}

/// Zero-lag projected mergeable cluster hint when `ToolMode::MergeBlock` is active.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeHintOverlay {
    /// Cluster north-west origin column (`0..16`).
    pub x: u8,
    /// Cluster north-west origin row (`0..16`).
    pub z: u8,
    /// Cluster footprint width in tiles (`2`).
    pub w: u8,
    /// Cluster footprint depth in tiles (`1` or `2`).
    pub h: u8,
    /// Normalized viewport `X` of the cluster center projected at `y = 6.5 m`.
    pub sx: f32,
    /// Normalized viewport `Y` of the cluster center projected at `y = 6.5 m`.
    pub sy: f32,
    /// Net merge cost in EUR.
    pub cost_eur: i64,
    /// Estimated monthly gross rent delta in EUR.
    pub rent_delta_eur: i64,
}

/// Named projection results returned from [`project_overlays`].
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ProjectedOverlays {
    /// Projected alert/status pins.
    pub world_pins: Vec<WorldPinSnapshot>,
    /// Projected animated floating income/event popups.
    pub floating_popups: Vec<FloatingPopupSnapshot>,
    /// Projected onboarding beacon pointer (or `None` when hidden/clean HUD/title).
    pub beacon_pin: Option<BeaconOverlay>,
    /// Projected ownership pips/badges for `Player` and `Rival` non-road buildings.
    pub owner_badges: Vec<OwnerBadgeOverlay>,
    /// Projected contextual hover pill above the hovered interactive building.
    pub hover_tag: Option<HoverTagOverlay>,
    /// Projected mergeable cluster hints when `ToolMode::MergeBlock` is active.
    pub merge_hints: Vec<MergeHintOverlay>,
    /// Projected synergy arcs from the hovered build tile to affected nearby player buildings.
    pub synergy_links: Vec<SynergyLinkOverlay>,
}

/// Input parameters bundled for [`project_overlays`].
#[derive(Debug, Clone, Copy)]
pub struct OverlayProjectCtx {
    /// Fallback viewport dimensions (`px`) when `camera.logical_viewport_size()` is unavailable.
    pub viewport_px: Vec2,
    /// Currently hovered non-road building ID, if any.
    pub hovered_building_id: Option<u32>,
    /// When `true`, suppresses gameplay overlay projections (`beacon_pin`, `owner_badges`, `hover_tag`, `merge_hints`).
    pub clean_hud: bool,
}

#[derive(Debug, Clone, Copy)]
struct ViewportDims {
    width: f32,
    height: f32,
}

#[derive(Debug, Clone, Copy)]
struct ProjectedPoint {
    sx: f32,
    sy: f32,
    visible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MergeCandidateKey {
    x: u8,
    z: u8,
    w: u8,
    h: u8,
}

struct HoverTagSpec {
    kind: &'static str,
    amount_eur: i64,
}

/// Computes a smooth perceptual DOM pin/popup scale factor from active `camera_distance` (`m`).
#[must_use]
pub fn overlay_scale_for_distance(camera_distance: f32) -> f32 {
    if !camera_distance.is_finite() {
        return 1.0;
    }
    (28.0 / camera_distance.max(1.0)).clamp(0.72, 1.15)
}

/// Computes the active decree merge-cost discount in basis points (matching `bg_kernel`).
#[must_use]
pub fn merge_discount_bps(sim: &SimState) -> i64 {
    let flags = sim.politics.decree_flags();
    let turbo = if flags.buerokratie_turbo { 1_500 } else { 0 };
    let denkmal = if flags.denkmalschutz_ex { 2_000 } else { 0 };
    turbo + denkmal
}

/// Collects up to [`MAX_MERGE_HINTS`] distinct, non-overlapping valid merge plans across `Player`
/// residential `1×1` buildings, preferring larger `2×2` clusters first in deterministic grid order.
#[must_use]
pub fn collect_merge_plans(sim: &SimState) -> Vec<MergePlan> {
    if sim.active_tool != ToolMode::MergeBlock || sim.unlock_stage < 3 {
        return Vec::new();
    }
    let discount_bps = merge_discount_bps(sim);
    let mut keys: Vec<MergeCandidateKey> = Vec::new();
    let mut candidates: Vec<MergePlan> = Vec::new();

    for bldg in &sim.grid.buildings {
        if bldg.owner != BuildingOwner::Player
            || !bldg.kind.is_residential()
            || bldg.w != 1
            || bldg.h != 1
        {
            continue;
        }
        let Some(plan) = sim.grid.find_best_merge_plan(bldg.origin(), discount_bps) else {
            continue;
        };
        let key = MergeCandidateKey {
            x: plan.origin.x,
            z: plan.origin.z,
            w: plan.w,
            h: plan.h,
        };
        if !keys.contains(&key) {
            keys.push(key);
            candidates.push(plan);
        }
    }

    candidates.sort_by(|a, b| {
        let area_a = u16::from(a.w) * u16::from(a.h);
        let area_b = u16::from(b.w) * u16::from(b.h);
        area_b
            .cmp(&area_a)
            .then_with(|| a.origin.z.cmp(&b.origin.z))
            .then_with(|| a.origin.x.cmp(&b.origin.x))
    });

    let mut used = [false; TILE_COUNT];
    let mut out = Vec::with_capacity(MAX_MERGE_HINTS);
    for plan in candidates {
        if out.len() >= MAX_MERGE_HINTS {
            break;
        }
        let mut overlaps = false;
        for dz in 0..plan.h {
            for dx in 0..plan.w {
                let Some(idx) = tile_index(plan.origin.x + dx, plan.origin.z + dz) else {
                    overlaps = true;
                    break;
                };
                if used.get(idx).copied().unwrap_or(true) {
                    overlaps = true;
                    break;
                }
            }
            if overlaps {
                break;
            }
        }
        if overlaps {
            continue;
        }
        for dz in 0..plan.h {
            for dx in 0..plan.w {
                if let Some(idx) = tile_index(plan.origin.x + dx, plan.origin.z + dz)
                    && let Some(slot) = used.get_mut(idx)
                {
                    *slot = true;
                }
            }
        }
        out.push(plan);
    }
    out
}

fn resolve_viewport_dims(camera: &Camera, fallback_px: Vec2) -> ViewportDims {
    let vp_size = camera.logical_viewport_size().unwrap_or(fallback_px);
    let width = if vp_size.x.is_finite() && vp_size.x > 1.0 {
        vp_size.x
    } else {
        1.0
    };
    let height = if vp_size.y.is_finite() && vp_size.y > 1.0 {
        vp_size.y
    } else {
        1.0
    };
    ViewportDims { width, height }
}

fn project_world_point(
    camera: &Camera,
    global_tf: &GlobalTransform,
    dims: ViewportDims,
    world_pos: Vec3,
) -> ProjectedPoint {
    if !world_pos.is_finite() {
        return ProjectedPoint {
            sx: -1.0,
            sy: -1.0,
            visible: false,
        };
    }
    match camera.world_to_viewport(global_tf, world_pos) {
        Ok(screen_pt) if screen_pt.is_finite() => {
            let nx = screen_pt.x / dims.width;
            let ny = screen_pt.y / dims.height;
            if nx.is_finite() && ny.is_finite() {
                let in_view = (0.0..=1.0).contains(&nx) && (0.0..=1.0).contains(&ny);
                ProjectedPoint {
                    sx: nx.clamp(-0.2, 1.2),
                    sy: ny.clamp(-0.2, 1.2),
                    visible: in_view,
                }
            } else {
                ProjectedPoint {
                    sx: -1.0,
                    sy: -1.0,
                    visible: false,
                }
            }
        }
        _ => ProjectedPoint {
            sx: -1.0,
            sy: -1.0,
            visible: false,
        },
    }
}

/// Projects all active alert/status pin anchors from `sim` into normalized screen coordinates
/// `(sx, sy)` in `0.0..=1.0` using the exact active `camera` and `global_tf`.
#[must_use]
pub fn project_world_pins(
    sim: &SimState,
    camera: &Camera,
    global_tf: &GlobalTransform,
    viewport_px: Vec2,
) -> Vec<WorldPinSnapshot> {
    let anchors = sim.world_pin_anchors();
    let dims = resolve_viewport_dims(camera, viewport_px);
    let mut out = Vec::with_capacity(anchors.len());

    for anchor in anchors {
        let world_pos = Vec3::new(anchor.world_x, anchor.world_y, anchor.world_z);
        if !world_pos.is_finite() {
            continue;
        }
        let pt = project_world_point(camera, global_tf, dims, world_pos);
        out.push(WorldPinSnapshot {
            sx: pt.sx,
            sy: pt.sy,
            visible: pt.visible,
            kind: anchor.kind,
            building_id: anchor.building_id,
            label: anchor.label,
            world_x: anchor.world_x,
            world_z: anchor.world_z,
        });
    }
    out
}

/// Projects active floating world-space popup anchors into normalized screen coordinates `(sx, sy)`.
#[must_use]
pub fn project_floating_popups(
    sim: &SimState,
    camera: &Camera,
    global_tf: &GlobalTransform,
    viewport_px: Vec2,
) -> Vec<FloatingPopupSnapshot> {
    let anchors = sim.floating_popup_anchors();
    let dims = resolve_viewport_dims(camera, viewport_px);
    let mut out = Vec::with_capacity(anchors.len());
    for anchor in anchors {
        let world_pos = Vec3::new(anchor.world_x, anchor.world_y, anchor.world_z);
        if !world_pos.is_finite() {
            continue;
        }
        if let Ok(screen_pt) = camera.world_to_viewport(global_tf, world_pos)
            && screen_pt.is_finite()
        {
            let sx = screen_pt.x / dims.width;
            let sy = screen_pt.y / dims.height;
            if sx.is_finite()
                && sy.is_finite()
                && (-0.05..=1.05).contains(&sx)
                && (-0.05..=1.05).contains(&sy)
            {
                out.push(FloatingPopupSnapshot {
                    id: anchor.id,
                    sx,
                    sy,
                    age_frac: anchor.age_frac,
                    text: anchor.text,
                    kind: anchor.kind,
                });
            }
        }
    }
    out
}

fn round_rent_u16(value: f32) -> u16 {
    if !value.is_finite() {
        return 0;
    }
    let clamped = value.clamp(0.0, f32::from(u16::MAX)).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped is strictly finite and within [0.0, u16::MAX]"
    )]
    {
        clamped as u16
    }
}

const fn rent_tier_label(tier: RentTier) -> &'static str {
    match tier {
        RentTier::Fair => "fair",
        RentTier::Greedy => "greedy",
        RentTier::Shark => "shark",
        RentTier::Ultra => "ultra",
    }
}

fn compute_upgrade_pct(bldg: &Building) -> u8 {
    if bldg.condition != BuildingCondition::Upgrading {
        return 0;
    }
    let total = UPGRADE_DURATION_TICKS.max(1);
    let done = total.saturating_sub(bldg.upgrade_ticks_left.min(total));
    let pct = done.saturating_mul(100) / total;
    u8::try_from(pct.min(100)).unwrap_or(100)
}

fn hover_tag_spec_for_building(sim: &SimState, bldg: &Building) -> Option<HoverTagSpec> {
    match bldg.owner {
        BuildingOwner::Neutral => {
            if sim.unlock_stage >= 2 {
                Some(HoverTagSpec {
                    kind: "buy",
                    amount_eur: sim.neutral_buy_price(bldg.kind, bldg.luxury),
                })
            } else {
                Some(HoverTagSpec {
                    kind: "buy_locked",
                    amount_eur: 0,
                })
            }
        }
        BuildingOwner::Player => match sim.active_tool {
            ToolMode::MergeBlock if sim.unlock_stage >= 3 => sim
                .grid
                .find_best_merge_plan(bldg.origin(), merge_discount_bps(sim))
                .map(|plan| HoverTagSpec {
                    kind: "merge",
                    amount_eur: plan.cost_eur,
                }),
            ToolMode::Demolish => Some(HoverTagSpec {
                kind: "demolish",
                amount_eur: 0,
            }),
            ToolMode::Inspect => Some(HoverTagSpec {
                kind: "player",
                amount_eur: bldg.monthly_rent_eur,
            }),
            _ => None,
        },
        BuildingOwner::Rival => Some(HoverTagSpec {
            kind: "rival",
            amount_eur: rival_buyout_cost_eur(bldg, sim.politics.decree_flags().buerokratie_turbo),
        }),
        BuildingOwner::Civic => None,
    }
}

fn project_beacon_pin(
    sim: &SimState,
    catalog: &ForgeMeshCatalog,
    camera: &Camera,
    global_tf: &GlobalTransform,
    dims: ViewportDims,
) -> Option<BeaconOverlay> {
    let bid = sim.beacon_building_id?;
    let bldg = sim.grid.buildings.iter().find(|b| b.id.0 == bid)?;
    let center = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
    let roof_y = building_roof_top_y(bldg, catalog);
    let pt = project_world_point(
        camera,
        global_tf,
        dims,
        Vec3::new(center.x, roof_y + 0.65, center.z),
    );
    let kind = match sim.unlock_stage {
        0 | 1 => "your_house",
        2 => "buy_neighbor",
        _ => "merge_target",
    };
    Some(BeaconOverlay {
        sx: pt.sx,
        sy: pt.sy,
        visible: pt.visible,
        building_id: bid,
        kind: String::from(kind),
    })
}

fn project_owner_badges(
    sim: &SimState,
    catalog: &ForgeMeshCatalog,
    camera: &Camera,
    global_tf: &GlobalTransform,
    dims: ViewportDims,
    hovered_building_id: Option<u32>,
) -> Vec<OwnerBadgeOverlay> {
    let mut owner_badges = Vec::new();
    for bldg in &sim.grid.buildings {
        if matches!(
            bldg.kind,
            BuildingKind::Road | BuildingKind::CityPark | BuildingKind::UbahnStation
        ) {
            continue;
        }
        let owner_label = match bldg.owner {
            BuildingOwner::Player => "player",
            BuildingOwner::Rival => "rival",
            BuildingOwner::Neutral | BuildingOwner::Civic => continue,
        };
        let center = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
        let roof_y = building_roof_top_y(bldg, catalog);
        let pt = project_world_point(
            camera,
            global_tf,
            dims,
            Vec3::new(center.x, roof_y + 0.45, center.z),
        );
        if !pt.visible {
            continue;
        }
        owner_badges.push(OwnerBadgeOverlay {
            id: bldg.id.0,
            sx: pt.sx,
            sy: pt.sy,
            owner: String::from(owner_label),
            rent_tier: String::from(rent_tier_label(bldg.rent_tier)),
            rent_eur_sqm: round_rent_u16(bldg.effective_rent_eur_sqm),
            selected: sim.selected_building == Some(bldg.id),
            hovered: hovered_building_id == Some(bldg.id.0),
            upgrading: bldg.condition == BuildingCondition::Upgrading,
            upgrade_pct: compute_upgrade_pct(bldg),
            occupancy_pct: bldg.occupancy_pct,
        });
    }
    owner_badges
}

fn project_hover_tag(
    sim: &SimState,
    catalog: &ForgeMeshCatalog,
    camera: &Camera,
    global_tf: &GlobalTransform,
    dims: ViewportDims,
    hovered_building_id: Option<u32>,
) -> Option<HoverTagOverlay> {
    let bid = hovered_building_id?;
    let bldg = sim
        .grid
        .buildings
        .iter()
        .find(|b| b.id.0 == bid && b.kind != BuildingKind::Road)?;
    let spec = hover_tag_spec_for_building(sim, bldg)?;
    let center = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
    let roof_y = building_roof_top_y(bldg, catalog);
    let pt = project_world_point(
        camera,
        global_tf,
        dims,
        Vec3::new(center.x, roof_y + 1.05, center.z),
    );
    if !pt.visible {
        return None;
    }
    Some(HoverTagOverlay {
        sx: pt.sx,
        sy: pt.sy,
        visible: true,
        kind: String::from(spec.kind),
        amount_eur: spec.amount_eur,
        building_id: bid,
    })
}

fn project_merge_hints(
    sim: &SimState,
    camera: &Camera,
    global_tf: &GlobalTransform,
    dims: ViewportDims,
) -> Vec<MergeHintOverlay> {
    let plans = collect_merge_plans(sim);
    let mut merge_hints = Vec::with_capacity(plans.len());
    for plan in plans {
        let center = tile_center_world(plan.origin.x, plan.origin.z, plan.w, plan.h);
        let pt = project_world_point(camera, global_tf, dims, Vec3::new(center.x, 6.5, center.z));
        if !pt.visible {
            continue;
        }
        merge_hints.push(MergeHintOverlay {
            x: plan.origin.x,
            z: plan.origin.z,
            w: plan.w,
            h: plan.h,
            sx: pt.sx,
            sy: pt.sy,
            cost_eur: plan.cost_eur,
            rent_delta_eur: plan.rent_delta_eur,
        });
    }
    merge_hints
}

const fn is_synergy_tool(tool: ToolMode) -> bool {
    matches!(
        tool,
        ToolMode::BuildSpaeti
            | ToolMode::BuildMatchaBistro
            | ToolMode::BuildKlangwerkClub
            | ToolMode::BuildCityPark
            | ToolMode::BuildUbahn
            | ToolMode::BuildHeizwerk
    )
}

fn project_arc_endpoint(
    camera: &Camera,
    global_tf: &GlobalTransform,
    dims: ViewportDims,
    world_pos: Vec3,
) -> Option<Vec2> {
    if !world_pos.is_finite() {
        return None;
    }
    let screen_pt = camera.world_to_viewport(global_tf, world_pos).ok()?;
    if !screen_pt.is_finite() {
        return None;
    }
    let nx = screen_pt.x / dims.width;
    let ny = screen_pt.y / dims.height;
    if nx.is_finite() && ny.is_finite() && (-0.2..=1.2).contains(&nx) && (-0.2..=1.2).contains(&ny)
    {
        Some(Vec2::new(nx, ny))
    } else {
        None
    }
}

fn project_synergy_links(
    sim: &SimState,
    camera: &Camera,
    global_tf: &GlobalTransform,
    dims: ViewportDims,
) -> Vec<SynergyLinkOverlay> {
    if !is_synergy_tool(sim.active_tool) {
        return Vec::new();
    }
    let Some(tile) = sim.hover_tile else {
        return Vec::new();
    };
    if !sim.compute_hover_preview(tile).valid {
        return Vec::new();
    }
    let from_center = tile_center_world(tile.x, tile.z, 1, 1);
    let Some(from_pt) = project_arc_endpoint(
        camera,
        global_tf,
        dims,
        Vec3::new(from_center.x, SYNERGY_FROM_Y_M, from_center.z),
    ) else {
        return Vec::new();
    };
    let items = compute_synergy_links(sim, sim.active_tool, tile.x, tile.z);
    let mut out = Vec::with_capacity(items.len().min(MAX_SYNERGY_LINKS));
    for item in items.into_iter().take(MAX_SYNERGY_LINKS) {
        let to_center =
            tile_center_world(item.target_x, item.target_z, item.target_w, item.target_h);
        let Some(to_pt) = project_arc_endpoint(
            camera,
            global_tf,
            dims,
            Vec3::new(to_center.x, SYNERGY_TO_Y_M, to_center.z),
        ) else {
            continue;
        };
        out.push(SynergyLinkOverlay {
            from_sx: from_pt.x,
            from_sy: from_pt.y,
            to_sx: to_pt.x,
            to_sy: to_pt.y,
            delta_pct: item.delta_pct,
            kind: String::from(item.kind),
        });
    }
    out
}

/// Projects all world-space overlays in lockstep from the exact rendered camera frame.
///
/// Emits empty/absent gameplay overlay fields (`beacon_pin`, `owner_badges`, `hover_tag`,
/// `merge_hints`, `synergy_links`) whenever `ctx.clean_hud == true` or `sim.phase` is not
/// `Playing | Endless`.
#[must_use]
pub fn project_overlays(
    sim: &SimState,
    catalog: &ForgeMeshCatalog,
    camera: &Camera,
    global_tf: &GlobalTransform,
    ctx: OverlayProjectCtx,
) -> ProjectedOverlays {
    let world_pins = project_world_pins(sim, camera, global_tf, ctx.viewport_px);
    let floating_popups = project_floating_popups(sim, camera, global_tf, ctx.viewport_px);
    if ctx.clean_hud || !matches!(sim.phase, GamePhase::Playing | GamePhase::Endless) {
        return ProjectedOverlays {
            world_pins,
            floating_popups,
            beacon_pin: None,
            owner_badges: Vec::new(),
            hover_tag: None,
            merge_hints: Vec::new(),
            synergy_links: Vec::new(),
        };
    }

    let dims = resolve_viewport_dims(camera, ctx.viewport_px);
    ProjectedOverlays {
        world_pins,
        floating_popups,
        beacon_pin: project_beacon_pin(sim, catalog, camera, global_tf, dims),
        owner_badges: project_owner_badges(
            sim,
            catalog,
            camera,
            global_tf,
            dims,
            ctx.hovered_building_id,
        ),
        hover_tag: project_hover_tag(
            sim,
            catalog,
            camera,
            global_tf,
            dims,
            ctx.hovered_building_id,
        ),
        merge_hints: project_merge_hints(sim, camera, global_tf, dims),
        synergy_links: project_synergy_links(sim, camera, global_tf, dims),
    }
}

#[cfg(test)]
mod tests {
    use bevy::camera::{CameraProjection, PerspectiveProjection, RenderTargetInfo};
    use bg_kernel::{Archetype, TileCoord};

    use super::*;

    #[test]
    fn overlay_scale_clamps_smoothly_and_handles_non_finite() {
        assert!((overlay_scale_for_distance(28.0) - 1.0).abs() < 1.0e-5);
        assert!((overlay_scale_for_distance(10.0) - 1.15).abs() < 1.0e-5);
        assert!((overlay_scale_for_distance(120.0) - 0.72).abs() < 1.0e-5);
        assert!((overlay_scale_for_distance(f32::NAN) - 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn hover_tag_matches_stage_and_tool_contract() {
        let mut sim = SimState::new_game(Archetype::RentShark, 2027);
        sim.unlock_stage = 1;
        let neutral = sim
            .grid
            .buildings
            .iter()
            .find(|b| b.owner == BuildingOwner::Neutral && b.kind == BuildingKind::Altbau)
            .cloned()
            .expect("neutral altbau");
        let spec_s1 = hover_tag_spec_for_building(&sim, &neutral).expect("stage 1 tag");
        assert_eq!(spec_s1.kind, "buy_locked");
        assert_eq!(spec_s1.amount_eur, 0);

        sim.unlock_stage = 2;
        let spec_s2 = hover_tag_spec_for_building(&sim, &neutral).expect("stage 2 tag");
        assert_eq!(spec_s2.kind, "buy");
        assert_eq!(
            spec_s2.amount_eur,
            sim.neutral_buy_price(neutral.kind, neutral.luxury)
        );

        let starter = sim
            .grid
            .building_at(6, 6)
            .cloned()
            .expect("starter player altbau");
        let spec_p = hover_tag_spec_for_building(&sim, &starter).expect("player inspect tag");
        assert_eq!(spec_p.kind, "player");
        assert_eq!(spec_p.amount_eur, starter.monthly_rent_eur);

        sim.active_tool = ToolMode::Demolish;
        let spec_d = hover_tag_spec_for_building(&sim, &starter).expect("demolish tag");
        assert_eq!(spec_d.kind, "demolish");
        assert_eq!(spec_d.amount_eur, 0);
    }

    #[test]
    fn collect_merge_plans_caps_and_avoids_overlap() {
        let mut sim = SimState::new_game(Archetype::RentShark, 2027);
        sim.unlock_stage = 2;
        sim.active_tool = ToolMode::MergeBlock;
        let empty_plans: Vec<MergePlan> = Vec::new();
        assert_eq!(collect_merge_plans(&sim), empty_plans);

        sim.unlock_stage = 3;
        for b in &mut sim.grid.buildings {
            if b.owner == BuildingOwner::Neutral && b.kind.is_residential() {
                b.owner = BuildingOwner::Player;
            }
        }
        let plans = collect_merge_plans(&sim);
        assert!(plans.len() <= MAX_MERGE_HINTS);
        let mut seen = [false; TILE_COUNT];
        for plan in &plans {
            for dz in 0..plan.h {
                for dx in 0..plan.w {
                    let idx = tile_index(plan.origin.x + dx, plan.origin.z + dz).expect("in range");
                    assert!(!seen[idx], "merge hints must not overlap");
                    seen[idx] = true;
                }
            }
        }
        sim.active_tool = ToolMode::Inspect;
        assert_eq!(collect_merge_plans(&sim), empty_plans);
    }

    #[test]
    fn synergy_tool_filter_matches_contract_and_default_occupancy_is_full() {
        for tool in [
            ToolMode::BuildSpaeti,
            ToolMode::BuildMatchaBistro,
            ToolMode::BuildKlangwerkClub,
            ToolMode::BuildCityPark,
            ToolMode::BuildUbahn,
            ToolMode::BuildHeizwerk,
        ] {
            assert!(is_synergy_tool(tool), "{tool:?} must emit synergy links");
        }
        assert!(!is_synergy_tool(ToolMode::BuildNeubau));
        assert!(!is_synergy_tool(ToolMode::Inspect));
        assert_eq!(default_occupancy_pct(), 100);
        assert!((SYNERGY_FROM_Y_M - 2.0).abs() < 1.0e-5);
        assert!((SYNERGY_TO_Y_M - 5.4).abs() < 1.0e-5);
    }

    struct TestCameraRig {
        camera: Camera,
        global_tf: GlobalTransform,
        dims: ViewportDims,
    }

    fn test_diorama_camera(width: u16, height: u16) -> TestCameraRig {
        let width_f = f32::from(width);
        let height_f = f32::from(height);
        let mut projection = PerspectiveProjection::default();
        projection.update(width_f, height_f);
        let mut camera = Camera::default();
        camera.computed.clip_from_view = projection.get_clip_from_view();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(u32::from(width), u32::from(height)),
            scale_factor: 1.0,
        });
        let global_tf = GlobalTransform::from(
            Transform::from_xyz(26.0, 28.0, 48.0).looking_at(Vec3::new(26.0, 0.0, 26.0), Vec3::Y),
        );
        let dims = ViewportDims {
            width: width_f,
            height: height_f,
        };
        TestCameraRig {
            camera,
            global_tf,
            dims,
        }
    }

    #[test]
    fn synergy_links_suppressed_on_invalid_or_occupied_tile() {
        let mut sim = SimState::new_game(Archetype::RentShark, 2027);
        sim.unlock_stage = 6;
        sim.cash_eur = 100_000;
        sim.active_tool = ToolMode::BuildCityPark;

        // Ensure another nearby player residential building exists so raw compute_synergy_links
        // from occupied starter tile (6, 6) would otherwise emit a link if ungated.
        for bldg in &mut sim.grid.buildings {
            if bldg.owner == BuildingOwner::Neutral
                && bldg.kind.is_residential()
                && bldg.x.abs_diff(6) <= 2
                && bldg.z.abs_diff(6) <= 2
            {
                bldg.owner = BuildingOwner::Player;
            }
        }

        let rig = test_diorama_camera(1280, 720);

        let occupied_tile = TileCoord::new(6, 6);
        assert!(
            !sim.compute_hover_preview(occupied_tile).valid,
            "occupied starter tile (6, 6) must be invalid for BuildCityPark"
        );
        assert!(
            !compute_synergy_links(&sim, ToolMode::BuildCityPark, 6, 6).is_empty(),
            "raw synergy query from (6, 6) has nearby player targets, proving the gate matters"
        );
        sim.hover_tile = Some(occupied_tile);
        assert!(
            project_synergy_links(&sim, &rig.camera, &rig.global_tf, rig.dims).is_empty(),
            "project_synergy_links must suppress synergy arcs on occupied tile"
        );

        let empty_tile = TileCoord::new(6, 5);
        assert!(
            sim.compute_hover_preview(empty_tile).valid,
            "adjacent empty grass tile (6, 5) must be valid for BuildCityPark"
        );
        sim.hover_tile = Some(empty_tile);
        let valid_links = project_synergy_links(&sim, &rig.camera, &rig.global_tf, rig.dims);
        assert!(
            !valid_links.is_empty(),
            "valid empty adjacent grass tile (6, 5) must emit >= 1 projected synergy link"
        );

        // Invalid due to insufficient funds must also suppress arcs on an otherwise empty tile.
        sim.cash_eur = 0;
        assert!(!sim.compute_hover_preview(empty_tile).valid);
        assert!(
            project_synergy_links(&sim, &rig.camera, &rig.global_tf, rig.dims).is_empty(),
            "project_synergy_links must suppress synergy arcs when hover preview is unaffordable"
        );
    }
}
