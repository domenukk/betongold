//! Layered alpha-tested leaf-card foliage canopies, geranium flower boxes, and crown AO tinting.
//!
//! Replaces smooth sphere-cluster canopies with crisp cupped/angled quad leaf-sprig cards
//! carrying `[0, 0]..[1, 1]` UVs for `tex_linden_leaf_sprig.png`, radial upward-biased smooth
//! vertex normals, and 3-stop linear-RGB `COLOR_0` tints (shaded forest core -> lush mid
//! olive-emerald -> sunlit warm lime-gold crown tips).

use std::f64::consts::{PI, TAU};

use crate::glb_kit::math::Vec3;

use crate::ids::{ForgeSubmesh, MaterialSlot};

use super::{FacadePlane, ForgeBuilder, FrustumSpec, PlanRect};

/// Spherical crown reference used to paint per-vertex `COLOR_0` canopy gradients on `FoliageCard`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanopyColorAnchor {
    /// Center of the foliage crown (`m`).
    pub center: [f32; 3],
    /// Characteristic outer radius of the crown (`m`).
    pub radius: f32,
}

/// Parameters for generating a layered cupped leaf-card canopy volume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeafCrownSpec {
    /// Crown center (`m`).
    pub center: Vec3,
    /// Ellipsoidal distribution radii `(rx, ry, rz)` (`m`).
    pub radii: Vec3,
    /// Number of leaf-sprig cards to scatter.
    pub count: u32,
    /// Minimum card full width/height (`m`).
    pub min_size: f64,
    /// Maximum card full width/height (`m`).
    pub max_size: f64,
    /// Deterministic placement seed.
    pub seed: u32,
}

/// Deterministic `[0.0, 1.0]` hash used for organic leaf-card scatter.
fn hash_f64(seed: u32, idx: u32, salt: u32) -> f64 {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(idx.wrapping_mul(0x85EB_CA6B))
        .wrapping_add(salt.wrapping_mul(0xC2B2_AE35));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    f64::from(h & 0xFFFF) / 65_535.0
}

/// Appends one gently cupped 5-vertex (4-triangle) leaf-sprig card with `[0, 0]..[1, 1]` UVs
/// and smooth radial outward-and-upward normals relative to `crown_center`.
pub fn add_leaf_card(
    b: &mut ForgeBuilder,
    pos_c: Vec3,
    crown_center: Vec3,
    size: f64,
    roll: f64,
    tilt_u: f64,
    tilt_v: f64,
) {
    let outward = pos_c.minus(crown_center).normalize_or_up();
    let ref_axis = if outward.y.abs() < 0.92 {
        Vec3::UP
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let raw_t = ref_axis.cross(outward).normalize_or_up();
    let raw_b = outward.cross(raw_t).normalize_or_up();
    let card_n = outward
        .plus(raw_t.scale(tilt_u))
        .plus(raw_b.scale(tilt_v))
        .normalize_or_up();
    let u0 = ref_axis.cross(card_n).normalize_or_up();
    let v0 = card_n.cross(u0).normalize_or_up();
    let cr = roll.cos();
    let sr = roll.sin();
    let tangent = u0.scale(cr).plus(v0.scale(sr));
    let bitangent = v0.scale(cr).minus(u0.scale(sr));
    let hs = size * 0.5;
    let cup = size * 0.09;

    let corners = [
        pos_c.minus(tangent.scale(hs)).minus(bitangent.scale(hs)),
        pos_c.plus(tangent.scale(hs)).minus(bitangent.scale(hs)),
        pos_c.plus(tangent.scale(hs)).plus(bitangent.scale(hs)),
        pos_c.minus(tangent.scale(hs)).plus(bitangent.scale(hs)),
        pos_c.plus(card_n.scale(cup)),
    ];
    let mut normals = [Vec3::UP; 5];
    for (dst, pt) in normals.iter_mut().zip(corners.iter()) {
        let rad = pt.minus(crown_center).normalize_or_up();
        *dst = Vec3::new(rad.x * 0.60, rad.y.mul_add(0.60, 0.40), rad.z * 0.60).normalize_or_up();
    }
    let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.5, 0.5]];
    let tris = [[4, 0, 1], [4, 1, 2], [4, 2, 3], [4, 3, 0]];
    b.inner_mut().add_mesh(
        MaterialSlot::FoliageCard.as_str(),
        &corners,
        &normals,
        &uvs,
        &tris,
    );
}

/// Scatters layered, varied-size, Fibonacci-jittered cupped leaf-sprig cards across a crown.
pub fn add_leaf_card_crown(b: &mut ForgeBuilder, spec: LeafCrownSpec) {
    let max_r = spec.radii.x.max(spec.radii.y).max(spec.radii.z);
    let anchor_r = max_r.mul_add(1.0, spec.max_size * 0.45);
    b.push_foliage_anchor(CanopyColorAnchor {
        center: spec.center.to_f32_array(),
        radius: f64_to_f32(anchor_r),
    });
    scatter_leaf_cards(b, spec, spec.center);
}

fn scatter_leaf_cards(b: &mut ForgeBuilder, spec: LeafCrownSpec, normal_center: Vec3) {
    let n = spec.count.max(1);
    let golden_angle = PI * (3.0 - 5.0_f64.sqrt());
    for i in 0..n {
        let t = (f64::from(i) + 0.5) / f64::from(n);
        let y_unit = 1.0 - 2.0 * t;
        let ring_r = (1.0 - y_unit * y_unit).max(0.0).sqrt();
        let theta = f64::from(i) * golden_angle + (hash_f64(spec.seed, i, 1) - 0.5) * 0.72;
        let shell = 0.50 + 0.54 * hash_f64(spec.seed, i, 2);
        let asym = 0.88 + 0.26 * hash_f64(spec.seed, i, 3);
        let pos_c = Vec3::new(
            (spec.radii.x * ring_r * shell * asym).mul_add(theta.cos(), spec.center.x),
            (spec.radii.y * y_unit * shell).mul_add(1.0, spec.center.y),
            (spec.radii.z * ring_r * shell * asym).mul_add(theta.sin(), spec.center.z),
        );
        let size =
            (spec.max_size - spec.min_size).mul_add(hash_f64(spec.seed, i, 4), spec.min_size);
        let roll = hash_f64(spec.seed, i, 5) * TAU;
        let tilt_u = (hash_f64(spec.seed, i, 6) - 0.5) * 1.05;
        let tilt_v = (hash_f64(spec.seed, i, 7) - 0.5) * 1.05;
        add_leaf_card(b, pos_c, normal_center, size, roll, tilt_u, tilt_v);
    }
}

/// Builds the full `linden_tree`: cast-iron grate, gnarled curving trunk, 7 primary + 8 secondary
/// visible dark-bark branches, and 64 layered alpha-tested leaf-sprig cards.
pub fn add_linden_foliage_tree(b: &mut ForgeBuilder) {
    add_tree_grate(b);
    b.cylinder(
        MaterialSlot::WoodBark,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.03,
            y1: 0.34,
            r_bot: 0.24,
            r_top: 0.145,
            segs: 10,
            yaw_offset: 0.0,
        },
    );
    b.tube(
        MaterialSlot::WoodBark,
        &[
            Vec3::new(0.0, 0.28, 0.0),
            Vec3::new(0.04, 0.72, -0.03),
            Vec3::new(-0.03, 1.18, 0.02),
            Vec3::new(0.02, 1.68, -0.01),
            Vec3::new(-0.01, 2.15, 0.02),
        ],
        0.095,
        9,
    );
    let branches = [
        [
            Vec3::new(0.0, 1.24, 0.0),
            Vec3::new(0.32, 1.64, 0.18),
            Vec3::new(0.68, 2.04, 0.34),
        ],
        [
            Vec3::new(-0.01, 1.28, 0.01),
            Vec3::new(-0.34, 1.66, -0.14),
            Vec3::new(-0.70, 2.08, -0.32),
        ],
        [
            Vec3::new(0.01, 1.36, 0.0),
            Vec3::new(-0.14, 1.76, 0.34),
            Vec3::new(-0.32, 2.18, 0.68),
        ],
        [
            Vec3::new(0.0, 1.40, -0.01),
            Vec3::new(0.24, 1.80, -0.32),
            Vec3::new(0.50, 2.22, -0.66),
        ],
        [
            Vec3::new(0.02, 1.54, 0.0),
            Vec3::new(0.42, 1.98, -0.12),
            Vec3::new(0.72, 2.42, -0.22),
        ],
        [
            Vec3::new(-0.01, 1.58, 0.0),
            Vec3::new(-0.38, 2.02, 0.24),
            Vec3::new(-0.66, 2.46, 0.44),
        ],
        [
            Vec3::new(0.0, 1.72, 0.0),
            Vec3::new(0.06, 2.18, -0.26),
            Vec3::new(0.14, 2.66, -0.46),
        ],
    ];
    for (idx, pts) in branches.into_iter().enumerate() {
        b.tube(MaterialSlot::WoodBark, &pts, 0.052, 6);
        let sign: f64 = if idx.is_multiple_of(2) { 1.0 } else { -1.0 };
        let fork = Vec3::new(
            sign.mul_add(0.22, pts[1].x),
            pts[1].y + 0.42,
            (-sign).mul_add(0.18, pts[1].z),
        );
        b.tube(MaterialSlot::WoodBark, &[pts[1], fork], 0.030, 5);
    }
    add_linden_sub_crowns(b);
}

fn add_linden_sub_crowns(b: &mut ForgeBuilder) {
    let crown_ctr = Vec3::new(0.0, 2.48, 0.0);
    b.push_foliage_anchor(CanopyColorAnchor {
        center: crown_ctr.to_f32_array(),
        radius: 1.46,
    });
    let boughs = [
        LeafCrownSpec {
            center: Vec3::new(0.60, 2.04, 0.30),
            radii: Vec3::new(0.56, 0.40, 0.52),
            count: 17,
            min_size: 0.70,
            max_size: 1.12,
            seed: 4201,
        },
        LeafCrownSpec {
            center: Vec3::new(-0.58, 2.16, -0.28),
            radii: Vec3::new(0.54, 0.42, 0.52),
            count: 16,
            min_size: 0.68,
            max_size: 1.08,
            seed: 4231,
        },
        LeafCrownSpec {
            center: Vec3::new(-0.30, 2.42, 0.54),
            radii: Vec3::new(0.54, 0.40, 0.52),
            count: 16,
            min_size: 0.68,
            max_size: 1.08,
            seed: 4261,
        },
        LeafCrownSpec {
            center: Vec3::new(0.42, 2.54, -0.48),
            radii: Vec3::new(0.56, 0.44, 0.52),
            count: 16,
            min_size: 0.68,
            max_size: 1.10,
            seed: 4291,
        },
        LeafCrownSpec {
            center: Vec3::new(0.08, 2.98, -0.04),
            radii: Vec3::new(0.64, 0.44, 0.58),
            count: 17,
            min_size: 0.72,
            max_size: 1.16,
            seed: 4321,
        },
    ];
    for bough in boughs {
        scatter_leaf_cards(b, bough, crown_ctr);
    }
}

/// Appends a miniature courtyard/rooftop tree with forked trunk and 22 layered leaf-sprig cards.
pub fn add_mini_foliage_tree(b: &mut ForgeBuilder, cx: f64, cz: f64, y0: f64, scale: f64) {
    let trunk_h = 0.64 * scale;
    b.cylinder(
        MaterialSlot::WoodBark,
        FrustumSpec {
            cx,
            cz,
            y0,
            y1: y0 + trunk_h,
            r_bot: 0.08 * scale,
            r_top: 0.044 * scale,
            segs: 7,
            yaw_offset: 0.0,
        },
    );
    let fork_y = y0 + trunk_h * 0.78;
    for dir in [
        Vec3::new(0.24, 0.34, 0.14),
        Vec3::new(-0.22, 0.32, -0.16),
        Vec3::new(-0.10, 0.36, 0.24),
        Vec3::new(0.16, 0.36, -0.22),
    ] {
        b.tube(
            MaterialSlot::WoodBark,
            &[
                Vec3::new(cx, fork_y, cz),
                Vec3::new(
                    dir.x.mul_add(scale, cx),
                    dir.y.mul_add(scale, fork_y),
                    dir.z.mul_add(scale, cz),
                ),
            ],
            0.024 * scale,
            5,
        );
    }
    let crown_ctr = Vec3::new(cx, y0 + trunk_h + 0.34 * scale, cz);
    b.push_foliage_anchor(CanopyColorAnchor {
        center: crown_ctr.to_f32_array(),
        radius: f64_to_f32(0.58 * scale),
    });
    let clusters = [
        LeafCrownSpec {
            center: Vec3::new(
                0.20_f64.mul_add(scale, cx),
                y0 + trunk_h + 0.28 * scale,
                0.10_f64.mul_add(scale, cz),
            ),
            radii: Vec3::new(0.24 * scale, 0.20 * scale, 0.22 * scale),
            count: 8,
            min_size: 0.30 * scale,
            max_size: 0.48 * scale,
            seed: 5107,
        },
        LeafCrownSpec {
            center: Vec3::new(
                (-0.20_f64).mul_add(scale, cx),
                y0 + trunk_h + 0.32 * scale,
                (-0.12_f64).mul_add(scale, cz),
            ),
            radii: Vec3::new(0.24 * scale, 0.20 * scale, 0.24 * scale),
            count: 8,
            min_size: 0.30 * scale,
            max_size: 0.46 * scale,
            seed: 5137,
        },
        LeafCrownSpec {
            center: Vec3::new(
                0.04_f64.mul_add(scale, cx),
                y0 + trunk_h + 0.48 * scale,
                (-0.04_f64).mul_add(scale, cz),
            ),
            radii: Vec3::new(0.26 * scale, 0.18 * scale, 0.24 * scale),
            count: 8,
            min_size: 0.32 * scale,
            max_size: 0.48 * scale,
            seed: 5167,
        },
    ];
    for cluster in clusters {
        scatter_leaf_cards(b, cluster, crown_ctr);
    }
}

/// Appends a planter box with dark soil and 8 crisp mini leaf-sprig cards (zero broccoli spheres).
pub fn add_planter_shrub_cards(
    b: &mut ForgeBuilder,
    rect: PlanRect,
    y0: f64,
    height: f64,
    box_mat: MaterialSlot,
) {
    b.rect_box(box_mat, rect, y0, y0 + height);
    b.rect_box(
        MaterialSlot::WoodBark,
        rect.expand(-0.03, -0.03),
        y0 + height,
        y0 + height + 0.04,
    );
    let thin = rect.hx.min(rect.hz) < 0.12;
    let card_min = if thin { 0.10 } else { 0.20 };
    let card_max = if thin { 0.15 } else { 0.30 };
    add_leaf_card_crown(
        b,
        LeafCrownSpec {
            center: Vec3::new(rect.cx, y0 + height + 0.11, rect.cz),
            radii: Vec3::new((rect.hx * 0.65).max(0.05), 0.08, (rect.hz * 0.65).max(0.05)),
            count: 8,
            min_size: card_min,
            max_size: card_max,
            seed: 6113,
        },
    );
}

/// Appends a charming Berlin terracotta/oak geranium flower box along a facade window or balcony.
pub fn add_geranium_box(
    b: &mut ForgeBuilder,
    face: FacadePlane,
    lat_u: f64,
    y: f64,
    width: f64,
    out_m: f64,
) {
    let hw = width * 0.5;
    b.facade_box(
        MaterialSlot::RoofClay,
        face,
        Vec3::new(lat_u, y + 0.055, out_m),
        Vec3::new(hw, 0.055, 0.068),
    );
    let world_c = crate::glb_kit::math::wall_point(face.origin, face.yaw, lat_u, y + 0.14, out_m);
    add_leaf_card_crown(
        b,
        LeafCrownSpec {
            center: world_c,
            radii: Vec3::new(0.055, 0.05, 0.055),
            count: 6,
            min_size: 0.10,
            max_size: 0.14,
            seed: 7211,
        },
    );
    let blooms = 5_u32;
    for k in 0..blooms {
        let t = (f64::from(k) + 0.5) / f64::from(blooms);
        let u = t.mul_add(width - 0.08, lat_u - hw + 0.04);
        let mat = if k.is_multiple_of(2) {
            MaterialSlot::AwningRed
        } else {
            MaterialSlot::BannerCoral
        };
        let lift = if k % 3 == 0 { 0.035 } else { 0.015 };
        b.facade_box(
            mat,
            face,
            Vec3::new(u, y + 0.15 + lift, out_m + 0.03),
            Vec3::new(0.032, 0.028, 0.028),
        );
    }
}

/// Paints rich 3-stop linear-RGB Berlin linden-green gradients into `COLOR_0` of `FoliageCard`
/// submeshes (shaded forest core -> lush olive-emerald mid -> sunlit warm lime-gold tips).
pub fn apply_foliage_vertex_colors(sub: &mut ForgeSubmesh, anchors: &[CanopyColorAnchor]) {
    if sub.material != MaterialSlot::FoliageCard || anchors.is_empty() {
        return;
    }
    sub.colors
        .resize(sub.positions.len(), [0.4, 0.6, 0.25, 1.0]);
    for (idx, (&pt, color)) in sub.positions.iter().zip(sub.colors.iter_mut()).enumerate() {
        let anchor = nearest_anchor(pt, anchors);
        let inv_r = 1.0 / anchor.radius.max(0.05);
        let dx = (pt[0] - anchor.center[0]) * inv_r;
        let dy = (pt[1] - anchor.center[1]) * inv_r;
        let dz = (pt[2] - anchor.center[2]) * inv_r;
        let dist = dx
            .mul_add(dx, dy.mul_add(dy, dz * dz))
            .sqrt()
            .clamp(0.0, 1.0);
        let up = dy.mul_add(0.5, 0.5).clamp(0.0, 1.0);
        let card_id = u32::try_from(idx / 5).unwrap_or(0);
        let jitter = (f64_to_f32(hash_f64(9001, card_id, 17)) - 0.5) * 0.14;
        let sun = up.mul_add(0.56, dist * 0.44 + jitter).clamp(0.0, 1.0);
        let rgb = sample_linden_gradient(sun);
        *color = [rgb[0], rgb[1], rgb[2], 1.0];
    }
}

fn nearest_anchor(pt: [f32; 3], anchors: &[CanopyColorAnchor]) -> CanopyColorAnchor {
    let mut best = anchors[0];
    let mut best_d2 = f32::INFINITY;
    for &anc in anchors {
        let dx = pt[0] - anc.center[0];
        let dy = pt[1] - anc.center[1];
        let dz = pt[2] - anc.center[2];
        let d2 = dx.mul_add(dx, dy.mul_add(dy, dz * dz));
        if d2 < best_d2 {
            best_d2 = d2;
            best = anc;
        }
    }
    best
}

fn add_tree_grate(b: &mut ForgeBuilder) {
    b.rect_box(
        MaterialSlot::MetalIron,
        PlanRect::centered(0.48, 0.48),
        0.0,
        0.026,
    );
    for off in [-0.30, 0.30] {
        b.rect_box(
            MaterialSlot::StonePlinth,
            PlanRect::at(off, 0.0, 0.04, 0.40),
            0.026,
            0.056,
        );
        b.rect_box(
            MaterialSlot::StonePlinth,
            PlanRect::at(0.0, off, 0.40, 0.04),
            0.026,
            0.056,
        );
    }
}

fn sample_linden_gradient(sun: f32) -> [f32; 3] {
    // tex_linden_leaf_sprig.png already carries rich linden-green sRGB ~[94, 127, 55],
    // so COLOR_0 acts as a luminous AO + sunlit golden-lime tint multiplier (no double-darkening).
    let core = [0.34_f32, 0.42, 0.32];
    let mid = [0.80_f32, 0.86, 0.72];
    let tip = [1.00_f32, 0.96, 0.62];
    if sun < 0.5 {
        let t = sun * 2.0;
        [
            (mid[0] - core[0]).mul_add(t, core[0]),
            (mid[1] - core[1]).mul_add(t, core[1]),
            (mid[2] - core[2]).mul_add(t, core[2]),
        ]
    } else {
        let t = (sun - 0.5) * 2.0;
        [
            (tip[0] - mid[0]).mul_add(t, mid[0]),
            (tip[1] - mid[1]).mul_add(t, mid[1]),
            (tip[2] - mid[2]).mul_add(t, mid[2]),
        ]
    }
}

fn f64_to_f32(val: f64) -> f32 {
    Vec3::new(val, 0.0, 0.0).to_f32_array()[0]
}
