//! Deterministic autonomous `SoA` diorama agent layer (commuters, protesters, police vans,
//! trams, and Spree barges) using `Xoshiro256PlusPlus` and
//! `FlatSpatialHash2d` for zero-allocation steady-state neighbor separation.

use core::f32::consts::TAU;

use crate::core::{
    ActorId, AvoidancePriority, FlatSpatialHash2d, MAX_SPATIAL_NEIGHBORS, NearestNeighborQuery,
    SpatialAgentInput, SpatialNeighbor, Xoshiro256PlusPlus, derive_sub_seed,
};
use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::{
    grid::{CityGrid, spree_north_row},
    ids::{
        AgentKind, BuildingCondition, BuildingKind, GROUND_Y_M, HERO_BRIDGE_X, SIM_DT, TILE_SIZE_M,
        TRAM_BRIDGE_X, WATER_Y_M, WORLD_SIZE_M, tile_center_world,
    },
    numeric::{sanitize_f32, u32_to_usize_sat, usize_to_u8_sat, usize_to_u32_sat},
};

/// Maximum pre-allocated autonomous agents (strictly zero allocation per tick after init).
pub const MAX_AGENTS: usize = 120;

const SPATIAL_CELL_SIZE_M: f32 = 3.0;
const SEPARATION_RADIUS_M: f32 = 1.15;
const SEPARATION_STRENGTH: f32 = 1.8;

/// Render-ready agent pose sample consumed by `bg_render`.
///
/// Ground agents (`Commuter`, `Protester`, `PoliceVan`, `Tram`) rest at `y = GROUND_Y_M` (`0.0`).
/// River barges (`Barge`) float at `y = WATER_Y_M` (`-0.85`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AgentRenderSample {
    /// Stable monotonic actor ID.
    pub id: u64,
    /// Visual archetype.
    pub kind: AgentKind,
    /// World `X` position in meters.
    pub x: f32,
    /// World `Y` elevation in meters.
    pub y: f32,
    /// World `Z` position in meters.
    pub z: f32,
    /// Heading yaw in radians (`atan2(vx, vz)`).
    pub yaw: f32,
    /// Continuous animation cycle phase in `[0, TAU)`.
    pub phase: f32,
    /// Deterministic palette/clothing variant (`0..6`).
    pub color_variant: u8,
}

/// Desired crowd population counts for synchronizing the agent pool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrowdTarget {
    /// Sidewalk commuters.
    pub commuters: usize,
    /// Marching protesters.
    pub protesters: usize,
    /// Patrol/dispatch police vans.
    pub police_vans: usize,
    /// Yellow trams on the bridge loop.
    pub trams: usize,
    /// Cargo barges drifting on the Spree.
    pub barges: usize,
    /// Moving passenger cars cruising in the right-hand German driving lane.
    pub traffic_cars: usize,
    /// Whether `bvx_strike` is active (halts trams).
    pub strike_active: bool,
}

/// Computes desired autonomous crowd counts from the current district state.
///
/// Adds `+2` sidewalk commuters per `CityPark` or `UbahnStation`, strictly capped so the total
/// target never exceeds [`MAX_AGENTS`] (`120`). Strictly zero allocation.
#[must_use]
pub fn compute_crowd_target(
    grid: &CityGrid,
    active_protest_count: u32,
    strike_active: bool,
) -> CrowdTarget {
    let building_factor = grid.buildings.len() / 3;
    let park_count = u32_to_usize_sat(grid.count_kind(BuildingKind::CityPark));
    let ubahn_count = u32_to_usize_sat(grid.count_kind(BuildingKind::UbahnStation));
    let amenity_commuters = park_count.saturating_add(ubahn_count).saturating_mul(2);
    let squatted = u32_to_usize_sat(grid.count_player_condition(BuildingCondition::Squatted));
    let protests = u32_to_usize_sat(active_protest_count);
    let protesters = (protests.saturating_mul(10) + squatted.saturating_mul(4)).min(26);
    let has_precinct = grid.count_player_kind(BuildingKind::Polizeiwache) > 0;
    let police_vans = usize::from(active_protest_count > 0 || has_precinct);
    let trams = 2_usize;
    let barges = 1_usize;
    let traffic_cars = (grid.buildings.len() / 6).clamp(10, 14);
    let reserved = protesters
        .saturating_add(police_vans)
        .saturating_add(trams)
        .saturating_add(barges)
        .saturating_add(traffic_cars);
    let max_commuters = MAX_AGENTS.saturating_sub(reserved);
    let commuters = building_factor
        .clamp(12, 34)
        .saturating_add(amenity_commuters)
        .min(max_commuters);
    CrowdTarget {
        commuters,
        protesters,
        police_vans,
        trams,
        barges,
        traffic_cars,
        strike_active,
    }
}

/// Sampled point and heading along a closed polyline route.
#[derive(Debug, Clone, Copy)]
struct PolySample {
    pos: Vec2,
    tangent: Vec2,
}

/// Fixed-capacity `SoA` autonomous agent simulation with its own domain-isolated RNG stream.
///
/// Because [`AgentPool`] owns an isolated `Xoshiro256PlusPlus` seeded via `derive_sub_seed`,
/// stepping visual agents never perturbs economic or political determinism.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPool {
    rng: Xoshiro256PlusPlus,
    next_actor_id: u64,
    ids: Vec<ActorId>,
    kinds: Vec<AgentKind>,
    positions: Vec<Vec2>,
    velocities: Vec<Vec2>,
    radii: Vec<f32>,
    priorities: Vec<AvoidancePriority>,
    yaws: Vec<f32>,
    phases: Vec<f32>,
    speeds: Vec<f32>,
    color_variants: Vec<u8>,
    progress: Vec<f32>,
    lane_offsets: Vec<f32>,
    anchor_positions: Vec<Vec2>,
    orbit_radii: Vec<f32>,
    directions: Vec<f32>,
    route_indices: Vec<u8>,
    #[serde(skip, default = "default_spatial_hash")]
    spatial: Option<FlatSpatialHash2d>,
    #[serde(skip)]
    samples: Vec<AgentRenderSample>,
}

fn default_spatial_hash() -> Option<FlatSpatialHash2d> {
    FlatSpatialHash2d::with_capacity(SPATIAL_CELL_SIZE_M, MAX_AGENTS).ok()
}

impl AgentPool {
    /// Allocates an empty `AgentPool` with pre-reserved `MAX_AGENTS` buffers.
    #[must_use]
    pub fn new(base_seed: u64) -> Self {
        Self {
            rng: Xoshiro256PlusPlus::from_seed(derive_sub_seed(base_seed, "bg_agents", 0)),
            next_actor_id: 1,
            ids: Vec::with_capacity(MAX_AGENTS),
            kinds: Vec::with_capacity(MAX_AGENTS),
            positions: Vec::with_capacity(MAX_AGENTS),
            velocities: Vec::with_capacity(MAX_AGENTS),
            radii: Vec::with_capacity(MAX_AGENTS),
            priorities: Vec::with_capacity(MAX_AGENTS),
            yaws: Vec::with_capacity(MAX_AGENTS),
            phases: Vec::with_capacity(MAX_AGENTS),
            speeds: Vec::with_capacity(MAX_AGENTS),
            color_variants: Vec::with_capacity(MAX_AGENTS),
            progress: Vec::with_capacity(MAX_AGENTS),
            lane_offsets: Vec::with_capacity(MAX_AGENTS),
            anchor_positions: Vec::with_capacity(MAX_AGENTS),
            orbit_radii: Vec::with_capacity(MAX_AGENTS),
            directions: Vec::with_capacity(MAX_AGENTS),
            route_indices: Vec::with_capacity(MAX_AGENTS),
            spatial: default_spatial_hash(),
            samples: Vec::with_capacity(MAX_AGENTS),
        }
    }

    /// Returns the number of active agents.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// Returns `true` when zero agents are active.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// Returns the pre-allocated slice of render samples refreshed on each step or rebuild.
    #[inline]
    #[must_use]
    pub fn samples(&self) -> &[AgentRenderSample] {
        &self.samples
    }

    /// Returns the slice of actor IDs (for deterministic tests and hashing).
    #[inline]
    #[must_use]
    pub fn ids(&self) -> &[ActorId] {
        &self.ids
    }

    /// Populates the pool deterministically to match `target` counts for the current `grid`.
    pub fn populate_for_target(&mut self, grid: &CityGrid, target: CrowdTarget) {
        self.clear();
        let rally_anchors = collect_rally_anchors(grid);

        for idx in 0..target.trams {
            let frac = default_tram_start_progress(idx, target.trams);
            self.spawn_tram(frac);
        }
        for idx in 0..target.barges {
            // Place barges smoothly in open water west/east of piers across the horizon corridor.
            let frac = (f32::from(usize_to_u8_sat(idx)) * 0.24 + 0.395).fract();
            self.spawn_barge(frac);
        }
        for idx in 0..target.police_vans {
            let frac = (f32::from(usize_to_u8_sat(idx)) * 0.37 + 0.18).fract();
            self.spawn_police_van(frac, target.protesters > 0);
        }
        for idx in 0..target.traffic_cars {
            let frac = f32::from(usize_to_u8_sat(idx))
                / f32::from(usize_to_u8_sat(target.traffic_cars.max(1)));
            self.spawn_traffic_car(usize_to_u8_sat(idx), frac);
        }
        for _ in 0..target.commuters {
            self.spawn_commuter();
        }
        for idx in 0..target.protesters {
            let anchor = rally_anchors
                .get(idx % rally_anchors.len().max(1))
                .copied()
                .unwrap_or_else(|| Vec2::new(36.0, 26.5));
            self.spawn_protester(anchor);
        }

        self.rebuild_spatial_and_samples();
    }

    /// Adjusts only the dynamic counts (protesters, police vans, commuters) without resetting trams/barges.
    pub fn sync_counts(&mut self, grid: &CityGrid, target: CrowdTarget) {
        let cur_commuters = self.count_kind(AgentKind::Commuter);
        let cur_protesters = self.count_kind(AgentKind::Protester);
        let cur_police = self.count_kind(AgentKind::PoliceVan);
        let cur_trams = self.count_kind(AgentKind::Tram);
        let cur_barges = self.count_kind(AgentKind::Barge);
        let cur_cars = self.count_kind(AgentKind::TrafficCar);

        if cur_commuters == target.commuters
            && cur_protesters == target.protesters
            && cur_police == target.police_vans
            && cur_trams == target.trams
            && cur_barges == target.barges
            && cur_cars == target.traffic_cars
        {
            return;
        }
        self.populate_for_target(grid, target);
    }

    fn count_kind(&self, kind: AgentKind) -> usize {
        let mut count = 0_usize;
        for &k in &self.kinds {
            if k == kind {
                count = count.saturating_add(1);
            }
        }
        count
    }

    fn clear(&mut self) {
        self.ids.clear();
        self.kinds.clear();
        self.positions.clear();
        self.velocities.clear();
        self.radii.clear();
        self.priorities.clear();
        self.yaws.clear();
        self.phases.clear();
        self.speeds.clear();
        self.color_variants.clear();
        self.progress.clear();
        self.lane_offsets.clear();
        self.anchor_positions.clear();
        self.orbit_radii.clear();
        self.directions.clear();
        self.route_indices.clear();
        self.samples.clear();
    }

    fn alloc_id(&mut self) -> ActorId {
        let id = ActorId(self.next_actor_id);
        self.next_actor_id = self.next_actor_id.saturating_add(1);
        id
    }

    fn spawn_tram(&mut self, start_progress: f32) {
        if self.ids.len() >= MAX_AGENTS {
            return;
        }
        let sample = sample_tram_loop(start_progress);
        let yaw = sample.tangent.x.atan2(sample.tangent.y);
        let id = self.alloc_id();
        self.push_raw(
            id,
            AgentKind::Tram,
            sample.pos,
            sample.tangent * 4.2,
            1.4,
            AvoidancePriority::Immovable,
            yaw,
            start_progress * TAU,
            0.038,
            0,
            start_progress,
            0.0,
            Vec2::ZERO,
            0.0,
            1.0,
            0,
        );
    }

    fn spawn_barge(&mut self, start_progress: f32) {
        if self.ids.len() >= MAX_AGENTS {
            return;
        }
        let sample = sample_spree_barge(start_progress);
        let yaw = sample.tangent.x.atan2(sample.tangent.y);
        let id = self.alloc_id();
        self.push_raw(
            id,
            AgentKind::Barge,
            sample.pos,
            sample.tangent * 1.4,
            1.8,
            AvoidancePriority::Immovable,
            yaw,
            start_progress * TAU,
            0.003_18,
            0,
            start_progress,
            0.0,
            Vec2::ZERO,
            0.0,
            1.0,
            0,
        );
    }

    fn spawn_police_van(&mut self, start_progress: f32, protest_active: bool) {
        if self.ids.len() >= MAX_AGENTS {
            return;
        }
        let pos = if protest_active {
            Vec2::new(28.5, 30.2)
        } else {
            sample_avenue(0, start_progress, 0.7).pos
        };
        let yaw = core::f32::consts::FRAC_PI_2;
        let phase = self.rng.next_f32() * TAU;
        let id = self.alloc_id();
        self.push_raw(
            id,
            AgentKind::PoliceVan,
            pos,
            Vec2::ZERO,
            1.2,
            AvoidancePriority::Heavy,
            yaw,
            phase,
            if protest_active { 0.0 } else { 0.055 },
            0,
            start_progress,
            0.7,
            pos,
            0.0,
            1.0,
            0,
        );
    }

    fn spawn_traffic_car(&mut self, slot: u8, start_progress: f32) {
        if self.ids.len() >= MAX_AGENTS {
            return;
        }
        let route_idx = slot % 5;
        let dir = if slot.is_multiple_of(2) { 1.0 } else { -1.0 };
        let lane = right_hand_lane_offset(route_idx, dir);
        let prog = (start_progress + self.rng.next_f32() * 0.12).rem_euclid(1.0);
        let speed = self.rng.range_f32(0.052, 0.088);
        let variant = usize_to_u8_sat(self.rng.range_usize(0, 5));
        let phase = self.rng.next_f32() * TAU;
        let sample = sample_traffic_avenue(route_idx, prog, lane);
        let yaw = (sample.tangent.x * dir).atan2(sample.tangent.y * dir);
        let id = self.alloc_id();
        self.push_raw(
            id,
            AgentKind::TrafficCar,
            sample.pos,
            sample.tangent * dir * 4.5,
            1.05,
            AvoidancePriority::Heavy,
            yaw,
            phase,
            speed,
            variant,
            prog,
            lane,
            Vec2::ZERO,
            0.0,
            dir,
            route_idx,
        );
    }

    fn spawn_commuter(&mut self) {
        if self.ids.len() >= MAX_AGENTS {
            return;
        }
        let route_idx = usize_to_u8_sat(self.rng.range_usize(0, 4));
        let prog = self.rng.next_f32();
        // Strictly centered on the 0.52 m sidewalk curb (1.48..2.00 m), clear of vehicle lanes.
        let lane = if self.rng.chance(0.5) { 1.74 } else { -1.74 };
        let dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let speed = self.rng.range_f32(0.022, 0.042);
        let variant = usize_to_u8_sat(self.rng.range_usize(0, 5));
        let phase = self.rng.next_f32() * TAU;
        let sample = sample_avenue(route_idx, prog, lane);
        let yaw = (sample.tangent.x * dir).atan2(sample.tangent.y * dir);
        let id = self.alloc_id();
        self.push_raw(
            id,
            AgentKind::Commuter,
            sample.pos,
            sample.tangent * dir,
            0.35,
            AvoidancePriority::Standard,
            yaw,
            phase,
            speed,
            variant,
            prog,
            lane,
            Vec2::ZERO,
            0.0,
            dir,
            route_idx,
        );
    }

    fn spawn_protester(&mut self, anchor: Vec2) {
        if self.ids.len() >= MAX_AGENTS {
            return;
        }
        let angle = self.rng.next_f32() * TAU;
        let radius = self.rng.range_f32(1.4, 3.8);
        let pos = Vec2::new(
            radius
                .mul_add(angle.cos(), anchor.x)
                .clamp(2.0, WORLD_SIZE_M - 2.0),
            radius
                .mul_add(angle.sin(), anchor.y)
                .clamp(2.0, WORLD_SIZE_M - 2.0),
        );
        let speed = self.rng.range_f32(0.45, 0.95);
        let dir = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let variant = usize_to_u8_sat(self.rng.range_usize(0, 5));
        let phase = self.rng.next_f32() * TAU;
        let id = self.alloc_id();
        self.push_raw(
            id,
            AgentKind::Protester,
            pos,
            Vec2::ZERO,
            0.38,
            AvoidancePriority::Standard,
            angle,
            phase,
            speed,
            variant,
            angle,
            0.0,
            anchor,
            radius,
            dir,
            0,
        );
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Private flat SoA column append helper keeping spawn methods concise"
    )]
    fn push_raw(
        &mut self,
        id: ActorId,
        kind: AgentKind,
        pos: Vec2,
        vel: Vec2,
        radius: f32,
        priority: AvoidancePriority,
        yaw: f32,
        phase: f32,
        speed: f32,
        color_variant: u8,
        progress: f32,
        lane_offset: f32,
        anchor: Vec2,
        orbit_radius: f32,
        dir: f32,
        route_idx: u8,
    ) {
        self.ids.push(id);
        self.kinds.push(kind);
        self.positions.push(pos);
        self.velocities.push(vel);
        self.radii.push(radius);
        self.priorities.push(priority);
        self.yaws.push(yaw);
        self.phases.push(phase);
        self.speeds.push(speed);
        self.color_variants.push(color_variant);
        self.progress.push(progress);
        self.lane_offsets.push(lane_offset);
        self.anchor_positions.push(anchor);
        self.orbit_radii.push(orbit_radius);
        self.directions.push(dir);
        self.route_indices.push(route_idx);
    }

    /// Advances all agents by one fixed tick (`SIM_DT`) with strictly zero heap allocations.
    pub fn step_tick(&mut self, strike_active: bool) {
        let count = self.ids.len();
        if count == 0 {
            self.samples.clear();
            return;
        }

        for idx in 0..count {
            let Some(&kind) = self.kinds.get(idx) else {
                continue;
            };
            match kind {
                AgentKind::Tram => self.step_tram(idx, strike_active),
                AgentKind::Barge => self.step_barge(idx),
                AgentKind::PoliceVan => self.step_police_van(idx),
                AgentKind::TrafficCar => self.step_traffic_car(idx),
                AgentKind::Commuter => self.step_commuter(idx),
                AgentKind::Protester => self.step_protester(idx),
            }
        }

        self.apply_pedestrian_separation();
        self.refresh_samples();
    }

    fn step_tram(&mut self, idx: usize, strike_active: bool) {
        if strike_active {
            if let Some(v) = self.velocities.get_mut(idx) {
                *v = Vec2::ZERO;
            }
            return;
        }
        let speed = self.speeds.get(idx).copied().unwrap_or(0.03);
        let prog =
            (self.progress.get(idx).copied().unwrap_or(0.0) + speed * SIM_DT).rem_euclid(1.0);
        if let Some(p) = self.progress.get_mut(idx) {
            *p = prog;
        }
        let sample = sample_tram_loop(prog);
        if let Some(pos) = self.positions.get_mut(idx) {
            *pos = sample.pos;
        }
        if let Some(vel) = self.velocities.get_mut(idx) {
            *vel = sample.tangent * 4.2;
        }
        if let Some(yaw) = self.yaws.get_mut(idx) {
            *yaw = sample.tangent.x.atan2(sample.tangent.y);
        }
        if let Some(ph) = self.phases.get_mut(idx) {
            *ph = (*ph + SIM_DT * 3.0).rem_euclid(TAU);
        }
    }

    fn step_barge(&mut self, idx: usize) {
        let speed = self.speeds.get(idx).copied().unwrap_or(0.015);
        let prog =
            (self.progress.get(idx).copied().unwrap_or(0.0) + speed * SIM_DT).rem_euclid(1.0);
        if let Some(p) = self.progress.get_mut(idx) {
            *p = prog;
        }
        let sample = sample_spree_barge(prog);
        if let Some(pos) = self.positions.get_mut(idx) {
            *pos = sample.pos;
        }
        if let Some(vel) = self.velocities.get_mut(idx) {
            *vel = sample.tangent * 1.4;
        }
        if let Some(yaw) = self.yaws.get_mut(idx) {
            *yaw = sample.tangent.x.atan2(sample.tangent.y);
        }
        if let Some(ph) = self.phases.get_mut(idx) {
            *ph = (*ph + SIM_DT * 1.4).rem_euclid(TAU);
        }
    }

    fn step_police_van(&mut self, idx: usize) {
        let speed = self.speeds.get(idx).copied().unwrap_or(0.0);
        if let Some(ph) = self.phases.get_mut(idx) {
            *ph = (*ph + SIM_DT * 8.0).rem_euclid(TAU);
        }
        if speed <= 0.001 {
            return;
        }
        let prog =
            (self.progress.get(idx).copied().unwrap_or(0.0) + speed * SIM_DT).rem_euclid(1.0);
        let lane = self.lane_offsets.get(idx).copied().unwrap_or(0.7);
        if let Some(p) = self.progress.get_mut(idx) {
            *p = prog;
        }
        let sample = sample_avenue(0, prog, lane);
        if let Some(pos) = self.positions.get_mut(idx) {
            *pos = sample.pos;
        }
        if let Some(vel) = self.velocities.get_mut(idx) {
            *vel = sample.tangent * 3.0;
        }
        if let Some(yaw) = self.yaws.get_mut(idx) {
            *yaw = sample.tangent.x.atan2(sample.tangent.y);
        }
    }

    fn step_traffic_car(&mut self, idx: usize) {
        let speed = self.speeds.get(idx).copied().unwrap_or(0.065);
        let dir = self.directions.get(idx).copied().unwrap_or(1.0);
        let prog =
            (self.progress.get(idx).copied().unwrap_or(0.0) + speed * dir * SIM_DT).rem_euclid(1.0);
        let route_idx = self.route_indices.get(idx).copied().unwrap_or(0);
        let lane = self.lane_offsets.get(idx).copied().unwrap_or(0.72);
        let sample = sample_traffic_avenue(route_idx, prog, lane);
        if let Some(p) = self.progress.get_mut(idx) {
            *p = prog;
        }
        if let Some(pos) = self.positions.get_mut(idx) {
            *pos = sample.pos;
        }
        if let Some(vel) = self.velocities.get_mut(idx) {
            *vel = sample.tangent * dir * 4.5;
        }
        if let Some(yaw) = self.yaws.get_mut(idx) {
            *yaw = (sample.tangent.x * dir).atan2(sample.tangent.y * dir);
        }
        if let Some(ph) = self.phases.get_mut(idx) {
            *ph = (*ph + SIM_DT * 5.0).rem_euclid(TAU);
        }
    }

    fn step_commuter(&mut self, idx: usize) {
        let speed = self.speeds.get(idx).copied().unwrap_or(0.03);
        let dir = self.directions.get(idx).copied().unwrap_or(1.0);
        let mut prog = self.progress.get(idx).copied().unwrap_or(0.0) + speed * dir * SIM_DT;
        let mut next_dir = dir;
        if prog > 0.98 {
            prog = 0.98;
            next_dir = -1.0;
        } else if prog < 0.02 {
            prog = 0.02;
            next_dir = 1.0;
        }
        let route_idx = self.route_indices.get(idx).copied().unwrap_or(0);
        let lane = self.lane_offsets.get(idx).copied().unwrap_or(1.74);
        let sample = sample_avenue(route_idx, prog, lane);
        if let Some(p) = self.progress.get_mut(idx) {
            *p = prog;
        }
        if let Some(d) = self.directions.get_mut(idx) {
            *d = next_dir;
        }
        if let Some(pos) = self.positions.get_mut(idx) {
            *pos = pos.lerp(sample.pos, 0.25);
        }
        if let Some(vel) = self.velocities.get_mut(idx) {
            *vel = sample.tangent * next_dir * 1.4;
        }
        if let Some(yaw) = self.yaws.get_mut(idx) {
            *yaw = (sample.tangent.x * next_dir).atan2(sample.tangent.y * next_dir);
        }
        if let Some(ph) = self.phases.get_mut(idx) {
            *ph = (*ph + SIM_DT * 6.5).rem_euclid(TAU);
        }
    }

    fn step_protester(&mut self, idx: usize) {
        let speed = self.speeds.get(idx).copied().unwrap_or(0.6);
        let dir = self.directions.get(idx).copied().unwrap_or(1.0);
        let angle =
            (self.progress.get(idx).copied().unwrap_or(0.0) + speed * dir * SIM_DT).rem_euclid(TAU);
        let anchor = self
            .anchor_positions
            .get(idx)
            .copied()
            .unwrap_or(Vec2::new(36.0, 26.5));
        let radius = self.orbit_radii.get(idx).copied().unwrap_or(2.2);
        let target = Vec2::new(
            radius
                .mul_add(angle.cos(), anchor.x)
                .clamp(2.0, WORLD_SIZE_M - 2.0),
            radius
                .mul_add(angle.sin(), anchor.y)
                .clamp(2.0, WORLD_SIZE_M - 2.0),
        );
        let cur = self.positions.get(idx).copied().unwrap_or(target);
        let delta = target - cur;
        if let Some(p) = self.progress.get_mut(idx) {
            *p = angle;
        }
        if let Some(pos) = self.positions.get_mut(idx) {
            *pos = cur.lerp(target, 0.16);
        }
        if let Some(vel) = self.velocities.get_mut(idx) {
            *vel = delta;
        }
        if delta.length_squared() > 1.0e-5
            && let Some(yaw) = self.yaws.get_mut(idx)
        {
            *yaw = delta.x.atan2(delta.y);
        }
        if let Some(ph) = self.phases.get_mut(idx) {
            *ph = (*ph + SIM_DT * 7.8).rem_euclid(TAU);
        }
    }

    fn apply_pedestrian_separation(&mut self) {
        let Some(spatial) = self.spatial.as_mut() else {
            return;
        };
        let input = SpatialAgentInput {
            positions_xz: &self.positions,
            elevations_y: None,
            velocities_xz: &self.velocities,
            radii: &self.radii,
            priorities: &self.priorities,
        };
        if spatial.rebuild(input).is_err() {
            return;
        }

        let mut neighbors = [SpatialNeighbor::EMPTY; MAX_SPATIAL_NEIGHBORS];
        let count = self.ids.len();
        for idx in 0..count {
            let Some(&kind) = self.kinds.get(idx) else {
                continue;
            };
            if !matches!(kind, AgentKind::Commuter | AgentKind::Protester) {
                continue;
            }
            let pos = self.positions.get(idx).copied().unwrap_or(Vec2::ZERO);
            let query =
                NearestNeighborQuery::planar(usize_to_u32_sat(idx), pos, SEPARATION_RADIUS_M);
            let found = spatial.query_nearest_neighbors(query, &mut neighbors);
            let mut push = Vec2::ZERO;
            for nb in neighbors.iter().take(found) {
                let nb_idx = u32_to_usize_sat(nb.agent_id);
                if nb_idx >= count {
                    continue;
                }
                let diff = pos - nb.pos_xz;
                let dist_sq = diff.length_squared();
                if dist_sq > 1.0e-5 {
                    let dist = dist_sq.sqrt();
                    let strength = (SEPARATION_RADIUS_M - dist) / SEPARATION_RADIUS_M;
                    push += (diff / dist) * strength;
                }
            }
            if push.length_squared() > 1.0e-6
                && let Some(slot) = self.positions.get_mut(idx)
            {
                let next = *slot + push * (SEPARATION_STRENGTH * SIM_DT);
                let clamped = Vec2::new(
                    next.x.clamp(1.5, WORLD_SIZE_M - 1.5),
                    next.y.clamp(1.5, WORLD_SIZE_M - 1.5),
                );
                if !is_world_open_water(clamped.x, clamped.y) {
                    *slot = clamped;
                }
            }
        }
    }

    /// Places the `tram_index`-th tram explicitly along the normalized `[0, 1)` bridge loop.
    pub fn set_tram_progress(&mut self, tram_index: usize, progress: f32) {
        let mut seen = 0_usize;
        for idx in 0..self.kinds.len() {
            if self.kinds[idx] == AgentKind::Tram {
                if seen == tram_index {
                    let p = progress.rem_euclid(1.0);
                    let sample = sample_tram_loop(p);
                    self.progress[idx] = p;
                    self.positions[idx] = sample.pos;
                    self.yaws[idx] = sample.tangent.x.atan2(sample.tangent.y);
                    self.refresh_samples();
                    return;
                }
                seen = seen.saturating_add(1);
            }
        }
    }

    /// Places and parks the `van_index`-th police van at `(x, z)` facing `yaw` radians.
    pub fn set_police_van_pose(&mut self, van_index: usize, x: f32, z: f32, yaw: f32) {
        let mut seen = 0_usize;
        for idx in 0..self.kinds.len() {
            if self.kinds[idx] == AgentKind::PoliceVan {
                if seen == van_index {
                    let pos = Vec2::new(
                        sanitize_f32(x, 28.5).clamp(1.5, WORLD_SIZE_M - 1.5),
                        sanitize_f32(z, 30.2).clamp(1.5, WORLD_SIZE_M - 1.5),
                    );
                    self.positions[idx] = pos;
                    self.anchor_positions[idx] = pos;
                    self.velocities[idx] = Vec2::ZERO;
                    self.speeds[idx] = 0.0;
                    self.yaws[idx] = sanitize_f32(yaw, core::f32::consts::FRAC_PI_2);
                    self.refresh_samples();
                    return;
                }
                seen = seen.saturating_add(1);
            }
        }
    }

    /// Rebuilds the skipped spatial hash and render sample buffer after deserialization.
    pub fn rebuild_spatial_and_samples(&mut self) {
        self.spatial = default_spatial_hash();
        let input = SpatialAgentInput {
            positions_xz: &self.positions,
            elevations_y: None,
            velocities_xz: &self.velocities,
            radii: &self.radii,
            priorities: &self.priorities,
        };
        if let Some(spatial) = self.spatial.as_mut()
            && spatial.rebuild(input).is_err()
        {
            self.clear();
            return;
        }
        self.refresh_samples();
    }

    fn refresh_samples(&mut self) {
        self.samples.clear();
        let count = self.ids.len();
        for idx in 0..count {
            let Some(&id) = self.ids.get(idx) else {
                continue;
            };
            let Some(&kind) = self.kinds.get(idx) else {
                continue;
            };
            let pos = self.positions.get(idx).copied().unwrap_or(Vec2::ZERO);
            let yaw = sanitize_f32(self.yaws.get(idx).copied().unwrap_or(0.0), 0.0);
            let phase = sanitize_f32(self.phases.get(idx).copied().unwrap_or(0.0), 0.0);
            let color_variant = self.color_variants.get(idx).copied().unwrap_or(0);
            let y = if kind == AgentKind::Barge {
                WATER_Y_M
            } else {
                GROUND_Y_M
            };
            self.samples.push(AgentRenderSample {
                id: id.0,
                kind,
                x: sanitize_f32(pos.x, 32.0),
                y,
                z: sanitize_f32(pos.y, 32.0),
                yaw,
                phase,
                color_variant,
            });
        }
    }

    /// Returns `true` when all `SoA` columns are aligned, within capacity, and finite.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let n = self.ids.len();
        if n > MAX_AGENTS
            || self.kinds.len() != n
            || self.positions.len() != n
            || self.velocities.len() != n
            || self.radii.len() != n
            || self.priorities.len() != n
            || self.yaws.len() != n
            || self.phases.len() != n
            || self.speeds.len() != n
            || self.color_variants.len() != n
            || self.progress.len() != n
            || self.lane_offsets.len() != n
            || self.anchor_positions.len() != n
            || self.orbit_radii.len() != n
            || self.directions.len() != n
            || self.route_indices.len() != n
        {
            return false;
        }
        for idx in 0..n {
            if !self.positions[idx].is_finite()
                || !self.velocities[idx].is_finite()
                || !self.yaws[idx].is_finite()
                || !self.phases[idx].is_finite()
                || !self.speeds[idx].is_finite()
                || !self.progress[idx].is_finite()
                || !self.anchor_positions[idx].is_finite()
            {
                return false;
            }
        }
        true
    }
}

fn default_tram_start_progress(idx: usize, total: usize) -> f32 {
    // 0.78 places tram cleanly mid-span on HERO_BRIDGE_X (clear of gatehouse arches);
    // 0.11 places tram along central z=7 boulevard beside Rathaus.
    if idx == 0 {
        0.78
    } else if idx == 1 {
        0.11
    } else {
        (f32::from(usize_to_u8_sat(idx)) / f32::from(usize_to_u8_sat(total.max(1)))).rem_euclid(1.0)
    }
}

fn collect_rally_anchors(grid: &CityGrid) -> Vec<Vec2> {
    let mut anchors = Vec::with_capacity(4);
    let plaza = tile_center_world(8, 6, 2, 1);
    anchors.push(Vec2::new(plaza.x, plaza.z));
    for bldg in &grid.buildings {
        if bldg.condition == BuildingCondition::Squatted {
            let c = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
            anchors.push(Vec2::new(c.x, c.z + 2.4));
        }
    }
    anchors
}

fn sample_tram_loop(t_norm: f32) -> PolySample {
    let x_w = tile_center_world(HERO_BRIDGE_X, 7, 1, 1).x;
    let x_e = tile_center_world(TRAM_BRIDGE_X, 7, 1, 1).x;
    let z_n = tile_center_world(5, 7, 1, 1).z;
    let z_s = tile_center_world(5, 13, 1, 1).z;
    let corners = [
        Vec2::new(x_w, z_n),
        Vec2::new(x_e, z_n),
        Vec2::new(x_e, z_s),
        Vec2::new(x_w, z_s),
    ];
    let seg_f = t_norm.rem_euclid(1.0) * 4.0;
    let seg = if seg_f < 1.0 {
        0_usize
    } else if seg_f < 2.0 {
        1_usize
    } else if seg_f < 3.0 {
        2_usize
    } else {
        3_usize
    };
    let local_t = seg_f.fract();
    let a = corners[seg];
    let b = corners[(seg + 1) % 4];
    let tangent = (b - a).normalize_or_zero();
    PolySample {
        pos: a.lerp(b, local_t),
        tangent,
    }
}

fn is_world_open_water(wx: f32, wz: f32) -> bool {
    let tx =
        crate::numeric::f32_to_u8_clamp((wx / TILE_SIZE_M).floor()).min(crate::GRID_SIZE_U8 - 1);
    let tz =
        crate::numeric::f32_to_u8_clamp((wz / TILE_SIZE_M).floor()).min(crate::GRID_SIZE_U8 - 1);
    if tx == HERO_BRIDGE_X || tx == TRAM_BRIDGE_X {
        return false;
    }
    let north = spree_north_row(tx);
    tz == north || tz == north + 1
}

/// Returns the cubic Hermite smoothstep interpolation (`3t^2 - 2t^3`) clamped to `[0, 1]`.
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * 2.0_f32.mul_add(-t, 3.0)
}

fn sample_spree_barge(t_norm: f32) -> PolySample {
    // Extend well past the [0..64] playable borders into the outer horizon fog so ships never pop out on screen.
    const MIN_X: f32 = -135.0;
    const MAX_X: f32 = WORLD_SIZE_M + 135.0;
    let x = t_norm.rem_euclid(1.0).mul_add(MAX_X - MIN_X, MIN_X);
    let z = spree_center_z(x);
    let x0 = (x - 0.12).max(MIN_X);
    let x1 = (x + 0.12).min(MAX_X);
    let tangent = Vec2::new(x1 - x0, spree_center_z(x1) - spree_center_z(x0)).normalize_or_zero();
    PolySample {
        pos: Vec2::new(x, z),
        tangent: if tangent.length_squared() > 1.0e-6 {
            tangent
        } else {
            Vec2::X
        },
    }
}

/// Smooth, axis-safe Spree navigation centerline keeping the `4.30 × 1.40 m` barge OBB
/// (`>= 1.0 m` from canal walls) centered through outer horizon bridge arches (`x < 0` and
/// `x > 64`), both overlap choke bands (`x = 28 m` at `z = 46.0 m`, `x = 40 m` at `z = 42.0 m`),
/// both playable bridge arches, and both `QuayPier`s.
fn spree_center_z(world_x: f32) -> f32 {
    if world_x <= 2.2 {
        // West horizon corridor: water [44, 52], cleanly centered in outer bridge north arch [45.15, 47.35].
        46.20
    } else if world_x <= 7.5 {
        // Smooth transition southward into the playable west bay clear of west QuayPier (13.5, z <= 46.5).
        let s = smoothstep(2.2, 7.5, world_x);
        (47.95 - 46.20_f32).mul_add(s, 46.20)
    } else if world_x <= 15.2 {
        // West bay: water [44, 52], stays well south of QuayPier & moored skiff (z <= 46.5).
        47.95
    } else if world_x <= 18.2 {
        // Finish flattening right before Hero bridge (x = 20) so barge enters north arch straight.
        let s = smoothstep(15.2, 18.2, world_x);
        (46.05 - 47.95_f32).mul_add(s, 47.95)
    } else if world_x <= 31.5 {
        // Flat through Hero bridge (x in [20, 24]) AND x = 28 choke band [44, 48].
        46.05
    } else if world_x <= 37.9 {
        // Smooth transition across mid-east bay [40, 48], staying well south of QuayPier (34.0, z <= 42.1).
        let s = smoothstep(31.5, 37.9, world_x);
        (42.45 - 46.05_f32).mul_add(s, 46.05)
    } else if world_x <= 43.0 {
        // Flat through x = 40 choke band [40, 44] (center 42.45 -> 1.55 m from south wall, OBB 0.85 m).
        42.45
    } else if world_x <= 45.8 {
        // Gentle alignment into Tram bridge south arch [40.65, 42.90] centered at 41.78.
        let s = smoothstep(43.0, 45.8, world_x);
        (41.78 - 42.45_f32).mul_add(s, 42.45)
    } else {
        // East bay: water [36, 44], flat through Tram bridge (x in [48, 52]) to eastern edge.
        41.78
    }
}

/// Computes the right-hand German driving lane offset (`±0.72 m`) for `route_idx` & `dir`.
const fn right_hand_lane_offset(route_idx: u8, dir: f32) -> f32 {
    const LANE_M: f32 = 0.72;
    let is_ew = (route_idx % 5) < 3;
    if is_ew {
        // +X tangent -> right-hand in +Y-up is +Z.
        if dir >= 0.0 { LANE_M } else { -LANE_M }
    } else {
        // +Z tangent -> right-hand in +Y-up is -X.
        if dir >= 0.0 { -LANE_M } else { LANE_M }
    }
}

fn sample_traffic_avenue(route_idx: u8, t_norm: f32, lane_offset: f32) -> PolySample {
    let t = t_norm.rem_euclid(1.0);
    let ew_span = WORLD_SIZE_M - 1.0;
    let ns_span = 63.0_f32;
    match route_idx % 5 {
        0 => PolySample {
            pos: Vec2::new(
                t.mul_add(ew_span, 0.5),
                tile_center_world(0, 7, 1, 1).z + lane_offset,
            ),
            tangent: Vec2::X,
        },
        1 => PolySample {
            pos: Vec2::new(
                t.mul_add(ew_span, 0.5),
                tile_center_world(0, 3, 1, 1).z + lane_offset,
            ),
            tangent: Vec2::X,
        },
        2 => PolySample {
            pos: Vec2::new(
                t.mul_add(ew_span, 0.5),
                tile_center_world(0, 13, 1, 1).z + lane_offset,
            ),
            tangent: Vec2::X,
        },
        3 => PolySample {
            pos: Vec2::new(
                tile_center_world(HERO_BRIDGE_X, 0, 1, 1).x + lane_offset,
                t.mul_add(ns_span, 0.5),
            ),
            tangent: Vec2::Y,
        },
        _ => PolySample {
            pos: Vec2::new(
                tile_center_world(TRAM_BRIDGE_X, 0, 1, 1).x + lane_offset,
                t.mul_add(ns_span, 0.5),
            ),
            tangent: Vec2::Y,
        },
    }
}

fn sample_avenue(route_idx: u8, t_norm: f32, lane_offset: f32) -> PolySample {
    let t = t_norm.clamp(0.0, 1.0);
    match route_idx % 5 {
        0 => {
            let z = tile_center_world(0, 7, 1, 1).z + lane_offset;
            let x = t.mul_add(56.0, 4.0);
            PolySample {
                pos: Vec2::new(x, z),
                tangent: Vec2::X,
            }
        }
        1 => {
            let z = tile_center_world(0, 3, 1, 1).z + lane_offset;
            let x = t.mul_add(56.0, 4.0);
            PolySample {
                pos: Vec2::new(x, z),
                tangent: Vec2::X,
            }
        }
        2 => {
            let z = tile_center_world(0, 13, 1, 1).z + lane_offset;
            let x = t.mul_add(56.0, 4.0);
            PolySample {
                pos: Vec2::new(x, z),
                tangent: Vec2::X,
            }
        }
        3 => {
            let x = tile_center_world(HERO_BRIDGE_X, 0, 1, 1).x + lane_offset;
            let z = t.mul_add(56.0, 4.0);
            PolySample {
                pos: Vec2::new(x, z),
                tangent: Vec2::Y,
            }
        }
        _ => {
            let x = tile_center_world(TRAM_BRIDGE_X, 0, 1, 1).x + lane_offset;
            let z = t.mul_add(56.0, 4.0);
            PolySample {
                pos: Vec2::new(x, z),
                tangent: Vec2::Y,
            }
        }
    }
}
