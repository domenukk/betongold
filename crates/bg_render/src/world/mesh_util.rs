//! Low-level deterministic procedural geometry helpers for terrain, embankments, curbs,
//! road markings, selection halos, and the Spree river surface ribbon.

use bevy::{
    asset::RenderAssetUsages,
    math::Vec3,
    mesh::{Indices, Mesh, PrimitiveTopology},
};
use bg_kernel::{
    GRID_SIZE_U8, HERO_BRIDGE_X, RIVERBED_Y_M, TILE_SIZE_M, TRAM_BRIDGE_X, WATER_Y_M, WORLD_SIZE_M,
    spree_north_row,
};

use crate::config::usize_to_f32_clamped;

/// Accumulator for building batched static terrain/detail triangle meshes in a single draw call.
#[derive(Debug, Default)]
pub struct MeshBatch {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// Axis-aligned box definition in world meters.
#[derive(Debug, Clone, Copy)]
pub struct BoxSpec {
    /// Minimum corner `(min_x, min_y, min_z)`.
    pub min: Vec3,
    /// Maximum corner `(max_x, max_y, max_z)`.
    pub max: Vec3,
    /// World-space UV meters-per-tile divisor (`> 0`).
    pub uv_scale: f32,
}

impl MeshBatch {
    /// Creates an empty [`MeshBatch`] with estimated vertex/index capacity.
    #[must_use]
    pub fn with_capacity(vertices: usize, indices: usize) -> Self {
        Self {
            positions: Vec::with_capacity(vertices),
            normals: Vec::with_capacity(vertices),
            uvs: Vec::with_capacity(vertices),
            colors: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(indices),
        }
    }

    /// Returns `true` when no geometry has been appended.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Appends a single upward-facing (`+Y`) horizontal rectangle.
    pub fn push_top_quad(
        &mut self,
        min_x: f32,
        max_x: f32,
        min_z: f32,
        max_z: f32,
        y: f32,
        uv_scale: f32,
    ) {
        let base = u32::try_from(self.positions.len()).unwrap_or(u32::MAX);
        if base > u32::MAX - 4 {
            return;
        }
        let inv_uv = uv_scale.max(0.1).recip();
        self.positions.extend_from_slice(&[
            [min_x, y, min_z],
            [min_x, y, max_z],
            [max_x, y, max_z],
            [max_x, y, min_z],
        ]);
        self.normals.extend_from_slice(&[[0.0, 1.0, 0.0]; 4]);
        self.uvs.extend_from_slice(&[
            [min_x * inv_uv, min_z * inv_uv],
            [min_x * inv_uv, max_z * inv_uv],
            [max_x * inv_uv, max_z * inv_uv],
            [max_x * inv_uv, min_z * inv_uv],
        ]);
        self.colors.extend_from_slice(&[[1.0, 1.0, 1.0, 1.0]; 4]);
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Appends a single oriented quad with explicit CCW vertices `p0, p1, p2, p3` and outward normal.
    pub fn push_quad(&mut self, corners: [[f32; 3]; 4], normal: [f32; 3], uvs: [[f32; 2]; 4]) {
        let base = u32::try_from(self.positions.len()).unwrap_or(u32::MAX);
        if base > u32::MAX - 4 {
            return;
        }
        self.positions.extend_from_slice(&corners);
        self.normals.extend_from_slice(&[normal; 4]);
        self.uvs.extend_from_slice(&uvs);
        self.colors.extend_from_slice(&[[1.0, 1.0, 1.0, 1.0]; 4]);
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    /// Appends a closed axis-aligned box with clean planar world-space UVs (omits bottom face).
    pub fn push_box_no_bottom(&mut self, spec: BoxSpec) {
        let x0 = spec.min.x;
        let y0 = spec.min.y;
        let z0 = spec.min.z;
        let x1 = spec.max.x;
        let y1 = spec.max.y;
        let z1 = spec.max.z;
        if x1 <= x0 || y1 <= y0 || z1 <= z0 {
            return;
        }
        let s = spec.uv_scale.max(0.1).recip();
        // Top (+Y)
        self.push_top_quad(x0, x1, z0, z1, y1, spec.uv_scale);
        // South (+Z)
        self.push_quad(
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            [0.0, 0.0, 1.0],
            [
                [x0 * s, y0 * s],
                [x1 * s, y0 * s],
                [x1 * s, y1 * s],
                [x0 * s, y1 * s],
            ],
        );
        // North (-Z)
        self.push_quad(
            [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
            [0.0, 0.0, -1.0],
            [
                [x1 * s, y0 * s],
                [x0 * s, y0 * s],
                [x0 * s, y1 * s],
                [x1 * s, y1 * s],
            ],
        );
        // East (+X)
        self.push_quad(
            [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
            [1.0, 0.0, 0.0],
            [
                [z1 * s, y0 * s],
                [z0 * s, y0 * s],
                [z0 * s, y1 * s],
                [z1 * s, y1 * s],
            ],
        );
        // West (-X)
        self.push_quad(
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
            [-1.0, 0.0, 0.0],
            [
                [z0 * s, y0 * s],
                [z1 * s, y0 * s],
                [z1 * s, y1 * s],
                [z0 * s, y1 * s],
            ],
        );
    }

    /// Appends a vertically graded 4-band Spree embankment retaining wall from [`RIVERBED_Y_M`]
    /// to `top_y`, baking a deep damp moss/AO gradient across `y = -0.90..-0.32 m` and a crisp
    /// overhang shadow directly beneath the granite coping ledge.
    pub fn push_embankment_wall(
        &mut self,
        start_xz: [f32; 2],
        end_xz: [f32; 2],
        normal: [f32; 3],
        top_y: f32,
        u_len: f32,
        v_len: f32,
    ) {
        let stops: [(f32, [f32; 3]); 5] = [
            (RIVERBED_Y_M, [0.18, 0.22, 0.18]),
            (-0.78, [0.36, 0.38, 0.32]),
            (-0.50, [0.80, 0.74, 0.68]),
            (-0.14, [1.00, 0.97, 0.94]),
            (top_y, [0.78, 0.74, 0.70]),
        ];
        let inv_h = (top_y - RIVERBED_Y_M).max(0.05).recip();
        for pair in stops.windows(2) {
            let (y0, c0) = pair[0];
            let (y1, c1) = pair[1];
            if y1 <= y0 {
                continue;
            }
            let base = u32::try_from(self.positions.len()).unwrap_or(u32::MAX);
            if base > u32::MAX - 4 {
                return;
            }
            let v0 = (y0 - RIVERBED_Y_M) * inv_h * v_len;
            let v1 = (y1 - RIVERBED_Y_M) * inv_h * v_len;
            self.positions.extend_from_slice(&[
                [start_xz[0], y0, start_xz[1]],
                [end_xz[0], y0, end_xz[1]],
                [end_xz[0], y1, end_xz[1]],
                [start_xz[0], y1, start_xz[1]],
            ]);
            self.normals.extend_from_slice(&[normal; 4]);
            self.uvs
                .extend_from_slice(&[[0.0, v0], [u_len, v0], [u_len, v1], [0.0, v1]]);
            self.colors.extend_from_slice(&[
                [c0[0], c0[1], c0[2], 1.0],
                [c0[0], c0[1], c0[2], 1.0],
                [c1[0], c1[1], c1[2], 1.0],
                [c1[0], c1[1], c1[2], 1.0],
            ]);
            self.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    /// Converts this batch into a Bevy [`Mesh`].
    #[must_use]
    pub fn into_mesh(self, with_tangents: bool) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        mesh.insert_indices(Indices::U32(self.indices));
        if with_tangents && let Err(err) = mesh.generate_tangents() {
            tracing::trace!(error = %err, "using fallback tangents for batched terrain mesh");
            let count = mesh.count_vertices();
            mesh.insert_attribute(
                Mesh::ATTRIBUTE_TANGENT,
                vec![[1.0_f32, 0.0, 0.0, 1.0]; count],
            );
        }
        mesh
    }
}

/// Clips an axis-aligned horizon cell against the playable `[0..WORLD_SIZE_M]` square.
/// Returns `Some([x0, z0, w, h])` when a usable exterior strip (`>= min_dim`) remains.
#[must_use]
pub fn clip_rect_outside_playable(
    x0: f32,
    z0: f32,
    w: f32,
    h: f32,
    pad: f32,
    min_dim: f32,
) -> Option<[f32; 4]> {
    let x1 = x0 + w;
    let z1 = z0 + h;
    let lo = -pad;
    let hi = WORLD_SIZE_M + pad;
    if x1 <= lo || x0 >= hi || z1 <= lo || z0 >= hi {
        return Some([x0, z0, w, h]);
    }
    if x0 >= lo && x1 <= hi && z0 >= lo && z1 <= hi {
        return None;
    }
    let left = (lo - x0).max(0.0);
    let right = (x1 - hi).max(0.0);
    let top = (lo - z0).max(0.0);
    let bot = (z1 - hi).max(0.0);
    let best = left.max(right).max(top).max(bot);
    if best < min_dim {
        return None;
    }
    if left >= right && left >= top && left >= bot {
        Some([x0, z0, left, h])
    } else if right >= top && right >= bot {
        Some([hi, z0, right, h])
    } else if top >= bot {
        Some([x0, z0, w, top])
    } else {
        Some([x0, hi, w, bot])
    }
}

/// Returns the Spree river north/south edge `Z` bounds (in meters) at any world `X` coordinate,
/// including the continuing west (`x < 0`) and east (`x >= 64`) horizon river corridors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RiverBankSpan {
    /// Northern embankment `Z` (`m`).
    pub north_z: f32,
    /// Southern embankment `Z` (`m`).
    pub south_z: f32,
}

/// Resolves the exact Spree river channel north/south `Z` span at world `x_m`.
#[must_use]
pub fn spree_bank_span_at_x(x_m: f32) -> RiverBankSpan {
    let col = if x_m < 0.0 {
        0_u8
    } else if x_m >= WORLD_SIZE_M {
        GRID_SIZE_U8 - 1
    } else {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "x_m is strictly within [0.0, 64.0) before dividing by TILE_SIZE_M = 4.0"
        )]
        {
            (x_m / TILE_SIZE_M).floor() as u8
        }
    };
    let north = spree_north_row(col);
    let north_z = f32::from(north) * TILE_SIZE_M;
    RiverBankSpan {
        north_z,
        south_z: north_z + TILE_SIZE_M * 2.0,
    }
}

/// Returns `true` when world coordinate `(x_m, z_m)` lies inside the continuing Spree channel.
#[must_use]
pub fn is_inside_spree_world(x_m: f32, z_m: f32) -> bool {
    let span = spree_bank_span_at_x(x_m);
    z_m >= span.north_z && z_m <= span.south_z
}

/// Computes normalized distance-to-shore `[0, 1]` at `(x_m, z_m)` inside the Spree river,
/// dipping cleanly to `0.0` at both embankments, jog steps, and bridge piers so `spree_water`
/// renders crisp shoreline foam around every edge and pier!
fn eval_spree_shore_depth(x_m: f32, z_m: f32) -> f32 {
    let span = spree_bank_span_at_x(x_m);
    let mut min_dist = (z_m - span.north_z).min(span.south_z - z_m).max(0.0);

    // Check distance to the two discrete north-south bank step jogs at x = 28 m (col 7) and x = 40 m (col 10).
    let jog_xs = [7.0 * TILE_SIZE_M, 10.0 * TILE_SIZE_M];
    for jog_x in jog_xs {
        let dx = (x_m - jog_x).abs();
        if dx < 2.2 {
            let left = spree_bank_span_at_x(jog_x - 0.1);
            let right = spree_bank_span_at_x(jog_x + 0.1);
            let in_north_step = z_m >= right.north_z && z_m <= left.north_z;
            let in_south_step = z_m >= right.south_z && z_m <= left.south_z;
            if in_north_step || in_south_step {
                min_dist = min_dist.min(dx);
            }
        }
    }

    // Bridge pier foam rings at x = HERO_BRIDGE_X (5) and TRAM_BRIDGE_X (12).
    let hero_cx = (f32::from(HERO_BRIDGE_X) + 0.5) * TILE_SIZE_M;
    let tram_cx = (f32::from(TRAM_BRIDGE_X) + 0.5) * TILE_SIZE_M;
    let hero_span = spree_bank_span_at_x(hero_cx);
    let tram_span = spree_bank_span_at_x(tram_cx);
    let pier_centers = [
        [hero_cx, hero_span.north_z + 2.6],
        [hero_cx, hero_span.south_z - 2.6],
        [tram_cx, tram_span.north_z + 4.0],
    ];
    for pier in pier_centers {
        let d = (x_m - pier[0]).hypot(z_m - pier[1]) - 0.95;
        min_dist = min_dist.min(d.max(0.0));
    }

    (min_dist / (TILE_SIZE_M * 0.95)).clamp(0.0, 1.0)
}

/// Builds a subdivided Spree river surface mesh spanning `[-190, +254] m` along `X` with exact
/// per-vertex shore/pier distance encoded in `uv.y` (`0.0` = bank/pier, `1.0` = deep center).
#[must_use]
pub fn build_spree_water_mesh() -> Mesh {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();

    // High-resolution playable section (0..WORLD_SIZE_M) + wide west/east horizon extensions.
    let mut x_stops = vec![-296.0_f32, -230.0, -170.0, -120.0, -76.0, -38.0, -14.0];
    let playable_cols = usize::from(GRID_SIZE_U8) * 4;
    for i in 0..=playable_cols {
        x_stops.push(usize_to_f32_clamped(i));
    }
    x_stops.extend_from_slice(&[98.0, 134.0, 180.0, 236.0, 298.0, 360.0]);

    let z_slices: usize = 8;
    let z_slices_f = usize_to_f32_clamped(z_slices);

    for window in x_stops.windows(2) {
        let x0 = window[0];
        let x1 = window[1];
        let mid_x = f32::midpoint(x0, x1);
        let span = spree_bank_span_at_x(mid_x);
        // Slightly expand under embankment walls (-0.25/+0.25) so zero seam gap is ever visible.
        let z_min = span.north_z - 0.25;
        let z_max = span.south_z + 0.25;
        for iz in 0..z_slices {
            let t0 = usize_to_f32_clamped(iz) / z_slices_f;
            let t1 = usize_to_f32_clamped(iz + 1) / z_slices_f;
            let z0 = z_min + (z_max - z_min) * t0;
            let z1 = z_min + (z_max - z_min) * t1;
            let base = u32::try_from(positions.len()).unwrap_or(u32::MAX);
            if base > u32::MAX - 4 {
                break;
            }
            let pts = [[x0, z0], [x0, z1], [x1, z1], [x1, z0]];
            for pt in pts {
                let depth = eval_spree_shore_depth(pt[0].clamp(x0, x1), pt[1]);
                positions.push([pt[0], WATER_Y_M, pt[1]]);
                normals.push([0.0, 1.0, 0.0]);
                uvs.push([pt[0], depth]);
                colors.push([1.0, 1.0, 1.0, 1.0]);
            }
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a crisp flat unit-square (`1×1 m`) hollow outline frame mesh resting on `y = 0.0`
/// for selection halos and build/merge ghost footprints.
#[must_use]
pub fn build_unit_frame_mesh(border: f32) -> Mesh {
    let b = border.clamp(0.02, 0.25);
    let mut batch = MeshBatch::with_capacity(16, 24);
    batch.push_top_quad(-0.5, 0.5, -0.5, -0.5 + b, 0.0, 1.0);
    batch.push_top_quad(-0.5, 0.5, 0.5 - b, 0.5, 0.0, 1.0);
    batch.push_top_quad(-0.5, -0.5 + b, -0.5 + b, 0.5 - b, 0.0, 1.0);
    batch.push_top_quad(0.5 - b, 0.5, -0.5 + b, 0.5 - b, 0.0, 1.0);
    batch.into_mesh(false)
}

/// Builds a crisp flat unit-square (`1×1 m`) dashed hollow outline frame mesh resting on `y = 0.0`
/// (3 dashes per edge) used for the gentle Stage-2 empty buildable lot hint.
#[must_use]
pub fn build_unit_dashed_frame_mesh(border: f32) -> Mesh {
    let b = border.clamp(0.02, 0.18);
    let mut batch = MeshBatch::with_capacity(48, 72);
    let spans = [[-0.48_f32, -0.22], [-0.11, 0.11], [0.22, 0.48]];
    for span in spans {
        batch.push_top_quad(span[0], span[1], -0.5, -0.5 + b, 0.0, 1.0);
        batch.push_top_quad(span[0], span[1], 0.5 - b, 0.5, 0.0, 1.0);
        batch.push_top_quad(-0.5, -0.5 + b, span[0], span[1], 0.0, 1.0);
        batch.push_top_quad(0.5 - b, 0.5, span[0], span[1], 0.0, 1.0);
    }
    batch.into_mesh(false)
}

/// Builds a sleek 3D unit-square (`1×1 m` XZ) 4-bar architectural plinth trim border spanning
/// `y = 0.0..=height_m` (no bottom face) hugging a building's base footprint.
#[must_use]
pub fn build_unit_plinth_frame_mesh(border_frac: f32, height_m: f32) -> Mesh {
    let b = border_frac.clamp(0.015, 0.16);
    let h = height_m.clamp(0.02, 0.30);
    let mut batch = MeshBatch::with_capacity(80, 120);
    batch.push_box_no_bottom(BoxSpec {
        min: Vec3::new(-0.5, 0.0, -0.5),
        max: Vec3::new(0.5, h, -0.5 + b),
        uv_scale: 1.0,
    });
    batch.push_box_no_bottom(BoxSpec {
        min: Vec3::new(-0.5, 0.0, 0.5 - b),
        max: Vec3::new(0.5, h, 0.5),
        uv_scale: 1.0,
    });
    batch.push_box_no_bottom(BoxSpec {
        min: Vec3::new(-0.5, 0.0, -0.5 + b),
        max: Vec3::new(-0.5 + b, h, 0.5 - b),
        uv_scale: 1.0,
    });
    batch.push_box_no_bottom(BoxSpec {
        min: Vec3::new(0.5 - b, 0.0, -0.5 + b),
        max: Vec3::new(0.5, h, 0.5 - b),
        uv_scale: 1.0,
    });
    batch.into_mesh(false)
}

/// Builds a crisp faceted 3D downward-pointing golden beacon diamond/chevron marker centered at
/// `y = 0.0` (sharp elongated lower tip pointing at the target house, compact beveled crown).
#[must_use]
pub fn build_beacon_diamond_mesh() -> Mesh {
    let r = 0.42_f32;
    let tip = Vec3::new(0.0, -0.78, 0.0);
    let crown = Vec3::new(0.0, 0.44, 0.0);
    let ring = [
        Vec3::new(r, 0.10, 0.0),
        Vec3::new(0.0, 0.10, -r),
        Vec3::new(-r, 0.10, 0.0),
        Vec3::new(0.0, 0.10, r),
    ];

    let mut positions = Vec::with_capacity(24);
    let mut normals = Vec::with_capacity(24);
    let mut uvs = Vec::with_capacity(24);
    let mut colors = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(24);

    let mut push_tri = |a: Vec3, b: Vec3, c: Vec3| {
        let base = u32::try_from(positions.len()).unwrap_or(0);
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y).to_array();
        positions.extend_from_slice(&[a.to_array(), b.to_array(), c.to_array()]);
        normals.extend_from_slice(&[n; 3]);
        uvs.extend_from_slice(&[[0.5, 0.0], [0.0, 1.0], [1.0, 1.0]]);
        colors.extend_from_slice(&[[1.0, 1.0, 1.0, 1.0]; 3]);
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    };

    for i in 0..4 {
        let p0 = ring[i];
        let p1 = ring[(i + 1) % 4];
        push_tri(crown, p0, p1);
        push_tri(tip, p1, p0);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Splits a 1D interval `[start, end]` around every crossing center `[c - pad, c + pad]` so
/// orthogonal outer horizon curbs and lane markings never intersect or z-fight.
#[must_use]
pub fn subtract_crossings(start: f32, end: f32, centers: &[f32], pad: f32) -> Vec<[f32; 2]> {
    let mut out = vec![[start, end]];
    for &c in centers {
        let lo = c - pad;
        let hi = c + pad;
        let mut next = Vec::with_capacity(out.len() + 1);
        for [a, b] in out {
            if hi <= a || lo >= b {
                next.push([a, b]);
            } else {
                if lo > a + 0.05 {
                    next.push([a, lo]);
                }
                if hi < b - 0.05 {
                    next.push([hi, b]);
                }
            }
        }
        out = next;
    }
    out
}
