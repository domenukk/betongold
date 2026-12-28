//! Material-bucketed 3D procedural mesh builder and solid primitives (`box`, `prism_loft`,
//! `swept_tube`, and ground/underside vertex AO baking).

use std::f64::consts::TAU;

use super::math::{Aabb3, UvRect, Vec3, f64_to_f32};

/// Vertex ambient-occlusion baking parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VertexAoSpec {
    /// World ground elevation (`m`).
    pub ground_y: f64,
    /// Height above `ground_y` over which contact AO fades smoothly to `1.0` (`m`).
    pub contact_height: f64,
    /// Minimum AO luminance right on the ground plane (`0.0..=1.0`).
    pub min_ao: f64,
    /// Extra darkening applied to downward-facing surfaces (`n.y < 0.0`).
    pub underside_strength: f64,
}

/// Finalized material-grouped mesh primitive in local space (`f32` vertex buffers + `u32` indices).
#[derive(Debug, Clone, PartialEq)]
pub struct LocalPrimitive {
    /// Semantic material slot name.
    pub mat_name: String,
    /// Local vertex positions (`m`).
    pub positions: Vec<[f32; 3]>,
    /// Unit outward vertex normals.
    pub normals: Vec<[f32; 3]>,
    /// UV coordinates (`TEXCOORD_0`).
    pub uvs: Vec<[f32; 2]>,
    /// Linear RGBA vertex colors (`COLOR_0`).
    pub colors: Vec<[f32; 4]>,
    /// Triangle index buffer.
    pub indices: Vec<u32>,
}

#[derive(Debug, Clone)]
struct MaterialBucket {
    mat_name: String,
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<[f64; 2]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl MaterialBucket {
    fn new(mat_name: &str) -> Self {
        Self {
            mat_name: mat_name.to_owned(),
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
        }
    }
}

/// Deterministic multi-material node mesh builder.
#[derive(Debug, Clone)]
pub struct NodeMeshBuilder {
    name: String,
    origin: Vec3,
    buckets: Vec<MaterialBucket>,
}

impl NodeMeshBuilder {
    /// Creates an empty builder named `name` anchored at `origin`.
    #[must_use]
    pub fn new(name: &str, origin: Vec3) -> Self {
        Self {
            name: name.to_owned(),
            origin,
            buckets: Vec::new(),
        }
    }

    /// Returns this node's canonical name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    fn bucket_mut(&mut self, mat: &str) -> &mut MaterialBucket {
        if let Some(pos) = self.buckets.iter().position(|b| b.mat_name == mat) {
            return &mut self.buckets[pos];
        }
        self.buckets.push(MaterialBucket::new(mat));
        let last = self.buckets.len() - 1;
        &mut self.buckets[last]
    }

    /// Appends an indexed triangle mesh into material bucket `mat`.
    pub fn add_mesh(
        &mut self,
        mat: &str,
        pos: &[Vec3],
        nrm: &[Vec3],
        uvs: &[[f64; 2]],
        tris: &[[u32; 3]],
    ) {
        let count = pos.len().min(nrm.len()).min(uvs.len());
        if count == 0 || tris.is_empty() {
            return;
        }
        let bucket = self.bucket_mut(mat);
        let base = u32::try_from(bucket.positions.len()).unwrap_or(u32::MAX);
        for i in 0..count {
            bucket.positions.push(pos[i]);
            bucket.normals.push(nrm[i].normalize_or_up());
            bucket.uvs.push(uvs[i]);
            bucket.colors.push([1.0, 1.0, 1.0, 1.0]);
        }
        let count_u32 = u32::try_from(count).unwrap_or(0);
        for &[a, b, c] in tris {
            if a < count_u32 && b < count_u32 && c < count_u32 {
                bucket.indices.push(base.saturating_add(a));
                bucket.indices.push(base.saturating_add(b));
                bucket.indices.push(base.saturating_add(c));
            }
        }
    }

    /// Appends a quad automatically wound CCW with respect to `expected_normal`.
    pub fn add_oriented_quad(
        &mut self,
        mat: &str,
        pts: [Vec3; 4],
        expected_normal: Vec3,
        uv: UvRect,
    ) {
        let n = expected_normal.normalize_or_up();
        let face = pts[1].minus(pts[0]).cross(pts[2].minus(pts[0]));
        let flip = face.dot(n) < 0.0;
        let q_uv = [
            [uv.u0, uv.v0],
            [uv.u1, uv.v0],
            [uv.u1, uv.v1],
            [uv.u0, uv.v1],
        ];
        let tris = if flip {
            [[0, 2, 1], [0, 3, 2]]
        } else {
            [[0, 1, 2], [0, 2, 3]]
        };
        self.add_mesh(mat, &pts, &[n; 4], &q_uv, &tris);
    }

    /// Bakes ground-contact and underside ambient occlusion into vertex `COLOR_0`.
    pub fn bake_contact_and_crevice_ao(&mut self, spec: VertexAoSpec) {
        let h_span = spec.contact_height.max(1.0e-4);
        let min_ao = spec.min_ao.clamp(0.15, 1.0);
        let under = spec.underside_strength.clamp(0.0, 0.85);
        for bucket in &mut self.buckets {
            for idx in 0..bucket.positions.len() {
                let p = bucket.positions[idx];
                let n = bucket.normals[idx];
                let t = ((p.y - spec.ground_y) / h_span).clamp(0.0, 1.0);
                let smooth = t * t * 2.0_f64.mul_add(-t, 3.0);
                let ground_ao = (1.0 - min_ao).mul_add(smooth, min_ao);
                let down = (-n.y).clamp(0.0, 1.0);
                let underside_ao = 1.0 - down * under;
                let ao = f64_to_f32((ground_ao * underside_ao).clamp(min_ao * 0.85, 1.0));
                bucket.colors[idx] = [ao, ao, ao, 1.0];
            }
        }
    }

    /// Computes the world-space axis-aligned bounding box of all appended vertices.
    #[must_use]
    pub fn world_aabb(&self) -> Aabb3 {
        let mut aabb = Aabb3::EMPTY;
        for bucket in &self.buckets {
            for &p in &bucket.positions {
                aabb.expand_point(p);
            }
        }
        if !aabb.is_valid() {
            return Aabb3 {
                min: self.origin,
                max: self.origin,
            };
        }
        aabb
    }

    /// Exports all material buckets as local-space [`LocalPrimitive`]s (shifted by `-origin`).
    #[must_use]
    pub fn build_local_primitives(&self) -> Vec<LocalPrimitive> {
        let mut out = Vec::with_capacity(self.buckets.len());
        for bucket in &self.buckets {
            if bucket.indices.is_empty() {
                continue;
            }
            let positions = bucket
                .positions
                .iter()
                .map(|p| p.minus(self.origin).to_f32_array())
                .collect();
            let normals = bucket.normals.iter().map(|n| n.to_f32_array()).collect();
            let uvs = bucket
                .uvs
                .iter()
                .map(|&[u, v]| [f64_to_f32(u), f64_to_f32(v)])
                .collect();
            out.push(LocalPrimitive {
                mat_name: bucket.mat_name.clone(),
                positions,
                normals,
                uvs,
                colors: bucket.colors.clone(),
                indices: bucket.indices.clone(),
            });
        }
        out
    }
}

/// Appends an axis-aligned solid box centered at `center` with half-extents `half_ext`.
pub fn add_axis_box(b: &mut NodeMeshBuilder, mat: &str, center: Vec3, half_ext: Vec3, uv: UvRect) {
    add_box(b, mat, center, half_ext, uv, 0.0, true);
}

/// Appends an oriented solid box rotated around `+Y` by `yaw` radians.
pub fn add_box(
    b: &mut NodeMeshBuilder,
    mat: &str,
    center: Vec3,
    half_ext: Vec3,
    uv: UvRect,
    yaw: f64,
    include_bottom: bool,
) {
    let hx = half_ext.x.abs();
    let hy = half_ext.y.abs();
    let hz = half_ext.z.abs();
    if hx <= 1.0e-5 || hy <= 1.0e-5 || hz <= 1.0e-5 {
        return;
    }
    let c = yaw.cos();
    let s = yaw.sin();
    let xf = |lx: f64, ly: f64, lz: f64| {
        Vec3::new(
            lx.mul_add(c, lz.mul_add(s, center.x)),
            center.y + ly,
            (-lx).mul_add(s, lz.mul_add(c, center.z)),
        )
    };
    let rn = |nx: f64, ny: f64, nz: f64| Vec3::new(nx * c + nz * s, ny, -nx * s + nz * c);

    // +Z, -Z, +X, -X, +Y, optional -Y
    b.add_oriented_quad(
        mat,
        [
            xf(-hx, -hy, hz),
            xf(hx, -hy, hz),
            xf(hx, hy, hz),
            xf(-hx, hy, hz),
        ],
        rn(0.0, 0.0, 1.0),
        uv,
    );
    b.add_oriented_quad(
        mat,
        [
            xf(hx, -hy, -hz),
            xf(-hx, -hy, -hz),
            xf(-hx, hy, -hz),
            xf(hx, hy, -hz),
        ],
        rn(0.0, 0.0, -1.0),
        uv,
    );
    b.add_oriented_quad(
        mat,
        [
            xf(hx, -hy, hz),
            xf(hx, -hy, -hz),
            xf(hx, hy, -hz),
            xf(hx, hy, hz),
        ],
        rn(1.0, 0.0, 0.0),
        uv,
    );
    b.add_oriented_quad(
        mat,
        [
            xf(-hx, -hy, -hz),
            xf(-hx, -hy, hz),
            xf(-hx, hy, hz),
            xf(-hx, hy, -hz),
        ],
        rn(-1.0, 0.0, 0.0),
        uv,
    );
    b.add_oriented_quad(
        mat,
        [
            xf(-hx, hy, hz),
            xf(hx, hy, hz),
            xf(hx, hy, -hz),
            xf(-hx, hy, -hz),
        ],
        rn(0.0, 1.0, 0.0),
        uv,
    );
    if include_bottom {
        b.add_oriented_quad(
            mat,
            [
                xf(-hx, -hy, -hz),
                xf(hx, -hy, -hz),
                xf(hx, -hy, hz),
                xf(-hx, -hy, hz),
            ],
            rn(0.0, -1.0, 0.0),
            uv,
        );
    }
}

/// Lofts consecutive closed polygon rings into a solid prism/frustum with outward normals.
pub fn add_prism_loft(
    b: &mut NodeMeshBuilder,
    mat: &str,
    rings: &[Vec<Vec3>],
    uv: UvRect,
    cap_bot: bool,
    cap_top: bool,
) {
    if rings.len() < 2 {
        return;
    }
    let n = rings[0].len();
    if n < 3 || rings.iter().any(|r| r.len() != n) {
        return;
    }

    let centroids: Vec<Vec3> = rings.iter().map(|r| ring_centroid(r)).collect();

    for seg in 0..(rings.len() - 1) {
        let r0 = &rings[seg];
        let r1 = &rings[seg + 1];
        let c_mid = centroids[seg].plus(centroids[seg + 1]).scale(0.5);
        let v0 = uv.v0 + (uv.v1 - uv.v0) * (f64_from_usize(seg) / f64_from_usize(rings.len() - 1));
        let v1 =
            uv.v0 + (uv.v1 - uv.v0) * (f64_from_usize(seg + 1) / f64_from_usize(rings.len() - 1));
        for i in 0..n {
            let j = (i + 1) % n;
            let p00 = r0[i];
            let p10 = r0[j];
            let p11 = r1[j];
            let p01 = r1[i];
            let raw_n = p10.minus(p00).cross(p01.minus(p00));
            let mid = p00.plus(p10).plus(p11).plus(p01).scale(0.25);
            let out_dir = mid.minus(c_mid);
            let nrm = if raw_n.len() > 1.0e-9 {
                let unit = raw_n.normalize_or_up();
                if unit.dot(out_dir) < 0.0 {
                    unit.scale(-1.0)
                } else {
                    unit
                }
            } else {
                out_dir.normalize_or_up()
            };
            let u0 = uv.u0 + (uv.u1 - uv.u0) * (f64_from_usize(i) / f64_from_usize(n));
            let u1 = uv.u0 + (uv.u1 - uv.u0) * (f64_from_usize(i + 1) / f64_from_usize(n));
            b.add_oriented_quad(mat, [p00, p10, p11, p01], nrm, UvRect::new(u0, v0, u1, v1));
        }
    }

    if cap_bot {
        let out_dir = centroids[0].minus(centroids[1]);
        add_ring_cap(b, mat, &rings[0], centroids[0], out_dir, uv);
    }
    if cap_top {
        let last = rings.len() - 1;
        let out_dir = centroids[last].minus(centroids[last - 1]);
        add_ring_cap(b, mat, &rings[last], centroids[last], out_dir, uv);
    }
}

/// Sweeps a circular cross-section along polyline `pts` using parallel-transport frames
/// and smooth radial vertex normals.
pub fn add_swept_tube(
    b: &mut NodeMeshBuilder,
    mat: &str,
    pts: &[Vec3],
    radius: f64,
    segs: usize,
    uv: UvRect,
    cap_ends: bool,
) {
    if pts.len() < 2 || radius <= 1.0e-5 {
        return;
    }
    let sides = segs.max(3);
    let mut rings = Vec::with_capacity(pts.len());
    let mut normals_by_ring = Vec::with_capacity(pts.len());
    let mut prev_n = Vec3::ZERO;

    for idx in 0..pts.len() {
        let tangent = if idx == 0 {
            pts[1].minus(pts[0]).normalize_or_up()
        } else if idx + 1 == pts.len() {
            pts[idx].minus(pts[idx - 1]).normalize_or_up()
        } else {
            pts[idx + 1].minus(pts[idx - 1]).normalize_or_up()
        };
        let side_u = if idx == 0 {
            let ref_ax = if tangent.y.abs() > 0.9 {
                Vec3::new(1.0, 0.0, 0.0)
            } else {
                Vec3::UP
            };
            ref_ax.cross(tangent).normalize_or_up()
        } else {
            let proj = prev_n.minus(tangent.scale(prev_n.dot(tangent)));
            if proj.len() > 1.0e-6 {
                proj.normalize_or_up()
            } else {
                let ref_ax = if tangent.y.abs() > 0.9 {
                    Vec3::new(1.0, 0.0, 0.0)
                } else {
                    Vec3::UP
                };
                ref_ax.cross(tangent).normalize_or_up()
            }
        };
        prev_n = side_u;
        let side_v = tangent.cross(side_u).normalize_or_up();

        let mut ring = Vec::with_capacity(sides);
        let mut ring_n = Vec::with_capacity(sides);
        for s_i in 0..sides {
            let a = TAU * f64_from_usize(s_i) / f64_from_usize(sides);
            let radial = side_u
                .scale(a.cos())
                .plus(side_v.scale(a.sin()))
                .normalize_or_up();
            ring.push(pts[idx].plus(radial.scale(radius)));
            ring_n.push(radial);
        }
        rings.push(ring);
        normals_by_ring.push(ring_n);
    }

    let ring_count = rings.len();
    let cols = sides + 1;
    let mut pos = Vec::with_capacity(ring_count * cols);
    let mut nrm = Vec::with_capacity(ring_count * cols);
    let mut uvs = Vec::with_capacity(ring_count * cols);
    for r_i in 0..ring_count {
        let v = uv.v0 + (uv.v1 - uv.v0) * (f64_from_usize(r_i) / f64_from_usize(ring_count - 1));
        for s_i in 0..=sides {
            let wrap = s_i % sides;
            let u = uv.u0 + (uv.u1 - uv.u0) * (f64_from_usize(s_i) / f64_from_usize(sides));
            pos.push(rings[r_i][wrap]);
            nrm.push(normals_by_ring[r_i][wrap]);
            uvs.push([u, v]);
        }
    }
    let mut tris = Vec::with_capacity((ring_count - 1) * sides * 2);
    for r_i in 0..(ring_count - 1) {
        let row0 = r_i * cols;
        let row1 = (r_i + 1) * cols;
        for s_i in 0..sides {
            let i00 = u32::try_from(row0 + s_i).unwrap_or(0);
            let i10 = u32::try_from(row0 + s_i + 1).unwrap_or(0);
            let i11 = u32::try_from(row1 + s_i + 1).unwrap_or(0);
            let i01 = u32::try_from(row1 + s_i).unwrap_or(0);
            let face_n = pos[row0 + s_i + 1]
                .minus(pos[row0 + s_i])
                .cross(pos[row1 + s_i].minus(pos[row0 + s_i]));
            let avg_rad = nrm[row0 + s_i].plus(nrm[row0 + s_i + 1]);
            if face_n.dot(avg_rad) >= 0.0 {
                tris.push([i00, i10, i11]);
                tris.push([i00, i11, i01]);
            } else {
                tris.push([i00, i11, i10]);
                tris.push([i00, i01, i11]);
            }
        }
    }
    b.add_mesh(mat, &pos, &nrm, &uvs, &tris);

    if cap_ends {
        let out0 = pts[0].minus(pts[1]);
        add_ring_cap(b, mat, &rings[0], pts[0], out0, uv);
        let last = pts.len() - 1;
        let out1 = pts[last].minus(pts[last - 1]);
        add_ring_cap(b, mat, &rings[last], pts[last], out1, uv);
    }
}

fn ring_centroid(ring: &[Vec3]) -> Vec3 {
    if ring.is_empty() {
        return Vec3::ZERO;
    }
    let mut sum = Vec3::ZERO;
    for &p in ring {
        sum = sum.plus(p);
    }
    sum.scale(1.0 / f64_from_usize(ring.len()))
}

fn add_ring_cap(
    b: &mut NodeMeshBuilder,
    mat: &str,
    ring: &[Vec3],
    center: Vec3,
    out_hint: Vec3,
    uv: UvRect,
) {
    let n = ring.len();
    if n < 3 {
        return;
    }
    let mut plane_n = Vec3::ZERO;
    for i in 0..n {
        let a = ring[i].minus(center);
        let c = ring[(i + 1) % n].minus(center);
        plane_n = plane_n.plus(a.cross(c));
    }
    if plane_n.len() <= 1.0e-10 {
        return;
    }
    let mut nrm = plane_n.normalize_or_up();
    if out_hint.len() > 1.0e-9 && nrm.dot(out_hint) < 0.0 {
        nrm = nrm.scale(-1.0);
    }
    let mut pos = Vec::with_capacity(n + 1);
    let mut norms = Vec::with_capacity(n + 1);
    let mut uvs = Vec::with_capacity(n + 1);
    let uc = f64::midpoint(uv.u0, uv.u1);
    let vc = f64::midpoint(uv.v0, uv.v1);
    pos.push(center);
    norms.push(nrm);
    uvs.push([uc, vc]);
    for &p in ring {
        pos.push(p);
        norms.push(nrm);
        uvs.push([uv.u0, uv.v0]);
    }
    let mut tris = Vec::with_capacity(n);
    for i in 0..n {
        let j = (i + 1) % n;
        let p1 = ring[i];
        let p2 = ring[j];
        let i1 = u32::try_from(i + 1).unwrap_or(1);
        let i2 = u32::try_from(j + 1).unwrap_or(1);
        let tri_n = p1.minus(center).cross(p2.minus(center));
        if tri_n.dot(nrm) >= 0.0 {
            tris.push([0, i1, i2]);
        } else {
            tris.push([0, i2, i1]);
        }
    }
    b.add_mesh(mat, &pos, &norms, &uvs, &tris);
}

fn f64_from_usize(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}
