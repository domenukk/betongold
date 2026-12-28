//! Self-contained deterministic simulation primitives for `bg_kernel`:
//! monotonic identifiers, `Xoshiro256PlusPlus` PRNG, `BLAKE3` lockstep hashing,
//! and a zero-allocation flat 2D uniform-grid spatial hash.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Maximum neighbors returned by a single [`FlatSpatialHash2d::query_nearest_neighbors`] call.
pub const MAX_SPATIAL_NEIGHBORS: usize = 8;

/// Monotonic fixed-step simulation tick counter (`60 Hz`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct SimTick(pub u64);

impl SimTick {
    /// Initial tick zero.
    pub const ZERO: Self = Self(0);

    /// Advances the tick counter by one step.
    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    /// Advances the tick counter by `delta` steps.
    #[must_use]
    pub const fn advance(self, delta: u64) -> Self {
        Self(self.0.saturating_add(delta))
    }
}

/// Stable monotonic identifier for an autonomous diorama agent.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct ActorId(pub u64);

/// Deterministic `xoshiro256++` PRNG (Blackman & Vigna, public domain).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Xoshiro256PlusPlus {
    state: [u64; 4],
}

impl Xoshiro256PlusPlus {
    /// Constructs a generator from a 32-byte seed.
    ///
    /// If all 32 bytes are zero, initializes via `SplitMix64` from a non-zero constant so the
    /// generator never enters the absorbing all-zero state.
    #[must_use]
    pub fn from_seed(seed: [u8; 32]) -> Self {
        let mut s = [
            u64::from_le_bytes([
                seed[0], seed[1], seed[2], seed[3], seed[4], seed[5], seed[6], seed[7],
            ]),
            u64::from_le_bytes([
                seed[8], seed[9], seed[10], seed[11], seed[12], seed[13], seed[14], seed[15],
            ]),
            u64::from_le_bytes([
                seed[16], seed[17], seed[18], seed[19], seed[20], seed[21], seed[22], seed[23],
            ]),
            u64::from_le_bytes([
                seed[24], seed[25], seed[26], seed[27], seed[28], seed[29], seed[30], seed[31],
            ]),
        ];
        if s == [0; 4] {
            let mut z = 0x9E37_79B9_7F4A_7C15_u64;
            for lane in &mut s {
                *lane = splitmix64(&mut z);
            }
        }
        Self { state: s }
    }

    /// Returns the next uniform 64-bit pseudorandom word.
    pub const fn next_u64(&mut self) -> u64 {
        let result = self.state[0]
            .wrapping_add(self.state[3])
            .rotate_left(23)
            .wrapping_add(self.state[0]);
        let t = self.state[1] << 17;
        self.state[2] ^= self.state[0];
        self.state[3] ^= self.state[1];
        self.state[1] ^= self.state[2];
        self.state[0] ^= self.state[3];
        self.state[2] ^= t;
        self.state[3] = self.state[3].rotate_left(45);
        result
    }

    /// Returns the high 32 bits of the next pseudorandom word.
    pub const fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Returns a uniform `f32` in `[0.0, 1.0)`.
    pub fn next_f32(&mut self) -> f32 {
        let bits = u32::try_from(self.next_u64() >> 40).unwrap_or(0);
        crate::numeric::u32_to_f32(bits) * (1.0 / 16_777_216.0)
    }

    /// Returns a uniform `f32` in `[low, high)` (or `low` if `high <= low`).
    pub fn range_f32(&mut self, low: f32, high: f32) -> f32 {
        if high <= low {
            return low;
        }
        self.next_f32().mul_add(high - low, low)
    }

    /// Returns a uniform `usize` in the inclusive range `low..=high`.
    pub fn range_usize(&mut self, low: usize, high: usize) -> usize {
        if high <= low {
            return low;
        }
        let span = u64::try_from(high - low).unwrap_or(u64::MAX);
        if span == u64::MAX {
            return usize::try_from(self.next_u64()).unwrap_or(low);
        }
        let width = span + 1;
        let zone = u64::MAX - (u64::MAX % width);
        loop {
            let v = self.next_u64();
            if v < zone {
                let offset = usize::try_from(v % width).unwrap_or(0);
                return low.saturating_add(offset);
            }
        }
    }

    /// Returns `true` with probability `prob` clamped to `[0.0, 1.0]`.
    pub fn chance(&mut self, prob: f32) -> bool {
        if prob <= 0.0 {
            return false;
        }
        if prob >= 1.0 {
            return true;
        }
        self.next_f32() < prob
    }
}

const fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Derives an isolated 32-byte domain-separated sub-seed using `BLAKE3`.
#[must_use]
pub fn derive_sub_seed(base_seed: u64, domain: &str, stream: u64) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"betongold::sub_seed::v1:");
    hasher.update(domain.as_bytes());
    hasher.update(&[0]);
    hasher.update(&base_seed.to_le_bytes());
    hasher.update(&stream.to_le_bytes());
    *hasher.finalize().as_bytes()
}

/// Canonical `BLAKE3` state hasher for deterministic lockstep digests.
#[derive(Debug, Clone)]
pub struct LockstepHasher {
    inner: blake3::Hasher,
}

impl Default for LockstepHasher {
    fn default() -> Self {
        Self::new()
    }
}

impl LockstepHasher {
    /// Creates an empty canonical state hasher.
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: blake3::Hasher::new(),
        }
    }

    /// Appends raw canonical bytes to the digest stream.
    pub fn update(&mut self, bytes: &[u8]) {
        self.inner.update(bytes);
    }

    /// Finalizes and returns the 32-byte `BLAKE3` digest.
    #[must_use]
    pub fn finalize(&self) -> blake3::Hash {
        self.inner.finalize()
    }
}

/// Steering priority tier for crowd separation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum AvoidancePriority {
    /// Normal pedestrian agent.
    #[default]
    Standard,
    /// Heavy vehicle that yields little to pedestrians.
    Heavy,
    /// Fixed-track or channel agent that never yields.
    Immovable,
}

/// Borrowed `SoA` agent slice view passed to [`FlatSpatialHash2d::rebuild`].
#[derive(Debug, Clone, Copy)]
pub struct SpatialAgentInput<'a> {
    /// Planar `(x, z)` positions in meters.
    pub positions_xz: &'a [Vec2],
    /// Optional elevation array.
    pub elevations_y: Option<&'a [f32]>,
    /// Planar `(vx, vz)` velocities in meters per second.
    pub velocities_xz: &'a [Vec2],
    /// Per-agent bounding radii in meters.
    pub radii: &'a [f32],
    /// Per-agent avoidance priorities.
    pub priorities: &'a [AvoidancePriority],
}

/// Single neighbor result written by [`FlatSpatialHash2d::query_nearest_neighbors`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpatialNeighbor {
    /// Zero-based agent index into the rebuilt `SoA` slices.
    pub agent_id: u32,
    /// Neighbor planar `(x, z)` position in meters.
    pub pos_xz: Vec2,
    /// Squared planar distance from query origin (`m^2`).
    pub dist_sq: f32,
}

impl SpatialNeighbor {
    /// Sentinel empty slot for fixed-size query output buffers.
    pub const EMPTY: Self = Self {
        agent_id: u32::MAX,
        pos_xz: Vec2::ZERO,
        dist_sq: f32::INFINITY,
    };
}

/// Planar nearest-neighbor query parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearestNeighborQuery {
    /// Index of the querying agent (excluded from results).
    pub self_id: u32,
    /// Query origin in planar `(x, z)` coordinates (`m`).
    pub origin_xz: Vec2,
    /// Search radius (`m`).
    pub radius: f32,
}

impl NearestNeighborQuery {
    /// Creates a planar `(x, z)` radius query excluding `self_id`.
    #[must_use]
    pub const fn planar(self_id: u32, origin_xz: Vec2, radius: f32) -> Self {
        Self {
            self_id,
            origin_xz,
            radius,
        }
    }
}

/// Validation error returned by [`FlatSpatialHash2d`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SpatialHashError {
    /// Cell size must be strictly positive and finite.
    #[error("spatial hash cell size must be finite and > 0")]
    InvalidCellSize,
    /// Slice lengths in [`SpatialAgentInput`] did not match or exceeded pre-allocated capacity.
    #[error("spatial hash input length mismatch or capacity overflow")]
    InvalidInputLength,
}

const SENTINEL_NONE: u32 = u32::MAX;

/// Pre-allocated open-chained 2D uniform-grid spatial hash with zero steady-state allocations.
#[derive(Debug, Clone)]
pub struct FlatSpatialHash2d {
    inv_cell_size: f32,
    capacity: usize,
    bucket_mask: usize,
    heads: Vec<u32>,
    next: Vec<u32>,
    cell_x: Vec<i32>,
    cell_z: Vec<i32>,
    positions: Vec<Vec2>,
    count: usize,
}

impl FlatSpatialHash2d {
    /// Pre-allocates a spatial hash supporting up to `capacity` agents at `cell_size` meters.
    ///
    /// # Errors
    /// Returns [`SpatialHashError::InvalidCellSize`] if `cell_size` is non-finite or `<= 0.0`.
    pub fn with_capacity(cell_size: f32, capacity: usize) -> Result<Self, SpatialHashError> {
        if !cell_size.is_finite() || cell_size <= 1.0e-4 {
            return Err(SpatialHashError::InvalidCellSize);
        }
        let buckets = capacity.saturating_mul(4).max(64).next_power_of_two();
        Ok(Self {
            inv_cell_size: 1.0 / cell_size,
            capacity,
            bucket_mask: buckets - 1,
            heads: vec![SENTINEL_NONE; buckets],
            next: vec![SENTINEL_NONE; capacity],
            cell_x: vec![0; capacity],
            cell_z: vec![0; capacity],
            positions: vec![Vec2::ZERO; capacity],
            count: 0,
        })
    }

    /// Rebuilds the spatial grid in place without heap allocations.
    ///
    /// # Errors
    /// Returns [`SpatialHashError::InvalidInputLength`] on mismatched slice lengths or overflow.
    pub fn rebuild(&mut self, input: SpatialAgentInput<'_>) -> Result<(), SpatialHashError> {
        let n = input.positions_xz.len();
        if n > self.capacity
            || input.velocities_xz.len() != n
            || input.radii.len() != n
            || input.priorities.len() != n
            || input.elevations_y.is_some_and(|ys| ys.len() != n)
        {
            return Err(SpatialHashError::InvalidInputLength);
        }
        self.heads.fill(SENTINEL_NONE);
        self.count = n;
        for idx in 0..n {
            let pos = input.positions_xz[idx];
            let (cx, cz) = self.cell_coords(pos);
            let bucket = self.bucket_index(cx, cz);
            self.positions[idx] = pos;
            self.cell_x[idx] = cx;
            self.cell_z[idx] = cz;
            self.next[idx] = self.heads[bucket];
            self.heads[bucket] = u32::try_from(idx).unwrap_or(SENTINEL_NONE);
        }
        Ok(())
    }

    /// Writes up to `out.len()` nearest neighbors within `query.radius` sorted by `dist_sq`.
    #[must_use]
    pub fn query_nearest_neighbors(
        &self,
        query: NearestNeighborQuery,
        out: &mut [SpatialNeighbor],
    ) -> usize {
        if out.is_empty() || !query.radius.is_finite() || query.radius <= 0.0 || self.count == 0 {
            return 0;
        }
        let r_sq = query.radius * query.radius;
        let (x_lo, z_lo) = self.cell_coords(query.origin_xz - Vec2::splat(query.radius));
        let (x_hi, z_hi) = self.cell_coords(query.origin_xz + Vec2::splat(query.radius));
        let mut found = 0_usize;

        for cz in z_lo..=z_hi {
            for cx in x_lo..=x_hi {
                let mut cur = self.heads[self.bucket_index(cx, cz)];
                while cur != SENTINEL_NONE {
                    let idx = usize::try_from(cur).unwrap_or(usize::MAX);
                    if idx >= self.count {
                        break;
                    }
                    if cur != query.self_id && self.cell_x[idx] == cx && self.cell_z[idx] == cz {
                        let pos = self.positions[idx];
                        let dist_sq = (pos - query.origin_xz).length_squared();
                        if dist_sq <= r_sq {
                            insert_sorted_neighbor(
                                out,
                                &mut found,
                                SpatialNeighbor {
                                    agent_id: cur,
                                    pos_xz: pos,
                                    dist_sq,
                                },
                            );
                        }
                    }
                    cur = self.next[idx];
                }
            }
        }
        found
    }

    fn cell_coords(&self, pos: Vec2) -> (i32, i32) {
        let fx = (pos.x * self.inv_cell_size).floor();
        let fz = (pos.y * self.inv_cell_size).floor();
        (clamp_f32_to_i32(fx), clamp_f32_to_i32(fz))
    }

    fn bucket_index(&self, cx: i32, cz: i32) -> usize {
        let hx = u64::from(cx.cast_unsigned()).wrapping_mul(0x9E37_79B1);
        let hz = u64::from(cz.cast_unsigned()).wrapping_mul(0x85EB_CA77);
        let mixed = hx ^ hz.rotate_left(13);
        usize::try_from(mixed & (self.bucket_mask as u64)).unwrap_or(0)
    }
}

fn clamp_f32_to_i32(v: f32) -> i32 {
    if !v.is_finite() {
        return 0;
    }
    crate::numeric::f32_to_i32_round(v.clamp(-1_000_000.0, 1_000_000.0))
}

fn insert_sorted_neighbor(out: &mut [SpatialNeighbor], found: &mut usize, cand: SpatialNeighbor) {
    let cap = out.len();
    if *found == cap && cand.dist_sq >= out[cap - 1].dist_sq {
        return;
    }
    let mut pos = (*found).min(cap - 1);
    if *found < cap {
        *found += 1;
    }
    while pos > 0 && cand.dist_sq < out[pos - 1].dist_sq {
        out[pos] = out[pos - 1];
        pos -= 1;
    }
    out[pos] = cand;
}
