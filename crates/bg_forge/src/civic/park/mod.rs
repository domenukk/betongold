//! Sculpted `1x1` Berlin pocket park (`city_park`) with pergola, benches, and `FoliageCard` trees.

use std::f64::consts::{FRAC_PI_8, PI, TAU};

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{
        BuiltMesh, CanopyColorAnchor, ForgeBuilder, FrustumSpec, PlanRect, add_leaf_card,
        symmetric_corners,
    },
    ids::MaterialSlot,
};

const BASE_TOP_Y: f64 = 0.07;
const PATH_TOP_Y: f64 = 0.105;
const PLAZA_TOP_Y: f64 = 0.125;
const CURB_TOP_Y: f64 = 0.138;
const LAWN_TOP_Y: f64 = 0.168;

/// Builds `city_park`: sculpted `3.75 x 3.75 m` Berlin pocket park resting flush on `y = 0.0`.
///
/// Features a raised hollow octagonal warm-stone central planter, warm gravel cross-walkways,
/// four kerbed lawn quadrants, subtle low dark-iron corner posts, two timber-and-iron benches,
/// a sleek central oak pergola trellis archway, three varied-height asymmetric `FoliageCard`
/// mini-trees, and four low terracotta flower-bed planters with coral and amber blooms.
#[must_use]
pub fn build_city_park() -> BuiltMesh {
    let mut b = ForgeBuilder::new("city_park");
    add_park_ground_and_paths(&mut b);
    add_central_planter(&mut b);
    add_oak_pergola_archway(&mut b);
    add_park_bench(&mut b, 1.18, -0.34, PATH_TOP_Y, 0.0);
    add_park_bench(&mut b, -1.18, 0.34, PATH_TOP_Y, PI);
    add_park_trees(&mut b);
    add_flower_bed_planters(&mut b);
    add_corner_iron_posts(&mut b);
    b.finish_mesh(0.85, 0.56)
}

fn add_park_ground_and_paths(b: &mut ForgeBuilder) {
    // Grounded dressed-stone base terrace (cleanly above the y = 0.02 contact AO quad).
    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        PlanRect::centered(1.78, 1.78),
        0.0,
        BASE_TOP_Y,
        0.08,
    );

    // Four disjoint warm gravel cross-walkway arms flanking the central plaza disc.
    let arms = [
        PlanRect::at(0.0, -1.20, 0.46, 0.52),
        PlanRect::at(0.0, 1.20, 0.46, 0.52),
        PlanRect::at(-1.20, 0.0, 0.52, 0.46),
        PlanRect::at(1.20, 0.0, 0.52, 0.46),
    ];
    for arm in arms {
        b.rect_box(MaterialSlot::PlasterLimestone, arm, BASE_TOP_Y, PATH_TOP_Y);
    }

    // Tactile cream stepping-stone flagstones centered along each gravel arm.
    for dist in [1.02_f64, 1.30, 1.56] {
        for sgn in [-1.0_f64, 1.0] {
            b.chamfered_slab(
                MaterialSlot::TrimCream,
                PlanRect::at(0.0, sgn * dist, 0.14, 0.08),
                PATH_TOP_Y,
                PATH_TOP_Y + 0.030,
                0.02,
            );
            b.chamfered_slab(
                MaterialSlot::TrimCream,
                PlanRect::at(sgn * dist, 0.0, 0.08, 0.14),
                PATH_TOP_Y,
                PATH_TOP_Y + 0.030,
                0.02,
            );
        }
    }

    // Subtle stone entrance thresholds strictly outside the 1.72 gravel path mouths.
    for sgn in [-1.0_f64, 1.0] {
        b.rect_box(
            MaterialSlot::TrimCream,
            PlanRect::at(0.0, sgn * 1.745, 0.50, 0.020),
            BASE_TOP_Y,
            PATH_TOP_Y + 0.015,
        );
        b.rect_box(
            MaterialSlot::TrimCream,
            PlanRect::at(sgn * 1.745, 0.0, 0.020, 0.50),
            BASE_TOP_Y,
            PATH_TOP_Y + 0.015,
        );
    }

    // Central raised 16-sided warm gravel plaza disc (strictly above PATH_TOP_Y, zero Z-fight).
    b.cylinder(
        MaterialSlot::PlasterLimestone,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: BASE_TOP_Y,
            y1: PLAZA_TOP_Y,
            r_bot: 0.90,
            r_top: 0.88,
            segs: 16,
            yaw_offset: FRAC_PI_8,
        },
    );

    // Four kerbed chamfered lawn quadrants (inner chamfer clears central plaza, outer clears posts).
    for pt in symmetric_corners(1.11, 1.11) {
        let curb = PlanRect::at(pt.x, pt.z, 0.54, 0.54);
        b.chamfered_slab(MaterialSlot::TrimCream, curb, BASE_TOP_Y, CURB_TOP_Y, 0.20);
        b.chamfered_slab(
            MaterialSlot::FoliageDark,
            curb.expand(-0.06, -0.06),
            CURB_TOP_Y,
            LAWN_TOP_Y,
            0.17,
        );
    }
}

fn add_central_planter(b: &mut ForgeBuilder) {
    // Three-tier hollow octagonal warm-stone planter rim (watertight, zero overlapping corners).
    add_annular_prism(
        b,
        MaterialSlot::StonePlinth,
        AnnularSpec {
            y0: PLAZA_TOP_Y,
            y1: 0.22,
            r_in: 0.40,
            r_out_bot: 0.56,
            r_out_top: 0.54,
            segs: 8,
            yaw_offset: FRAC_PI_8,
        },
    );
    add_annular_prism(
        b,
        MaterialSlot::StonePlinth,
        AnnularSpec {
            y0: 0.22,
            y1: 0.34,
            r_in: 0.40,
            r_out_bot: 0.52,
            r_out_top: 0.52,
            segs: 8,
            yaw_offset: FRAC_PI_8,
        },
    );
    add_annular_prism(
        b,
        MaterialSlot::TrimCream,
        AnnularSpec {
            y0: 0.34,
            y1: 0.41,
            r_in: 0.38,
            r_out_bot: 0.57,
            r_out_top: 0.55,
            segs: 8,
            yaw_offset: FRAC_PI_8,
        },
    );
    // Recessed dark garden soil bed.
    b.cylinder(
        MaterialSlot::WoodBark,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: PLAZA_TOP_Y,
            y1: 0.34,
            r_bot: 0.375,
            r_top: 0.375,
            segs: 8,
            yaw_offset: FRAC_PI_8,
        },
    );
    // Low layered foliage-card herbs and coral/amber blossoms inside the central planter.
    let anchor = Vec3::new(0.0, 0.44, 0.0);
    b.push_foliage_anchor(CanopyColorAnchor {
        center: anchor.to_f32_array(),
        radius: 0.36,
    });
    scatter_card_cluster(
        b,
        anchor,
        anchor,
        Vec3::new(0.24, 0.11, 0.24),
        14,
        (0.16, 0.24),
        8101,
    );
    for i in 0..8_u32 {
        let a = FRAC_PI_8 + TAU * f64::from(i) / 8.0;
        let r = if i.is_multiple_of(2) { 0.22 } else { 0.13 };
        let mat = if i.is_multiple_of(2) {
            MaterialSlot::BannerCoral
        } else {
            MaterialSlot::BannerAmber
        };
        let by = if i % 3 == 0 { 0.49 } else { 0.45 };
        b.yaw_box(
            mat,
            Vec3::new(r * a.cos(), by, r * a.sin()),
            Vec3::new(0.044, 0.036, 0.040),
            a * 0.7,
        );
    }
}

fn add_oak_pergola_archway(b: &mut ForgeBuilder) {
    let hx = 0.62;
    let hz = 0.46;
    let post_top = 1.44;
    let rise: f64 = 0.30;

    // Four stout oak posts anchored in dark-iron shoe boots on the central plaza.
    for pt in symmetric_corners(hx, hz) {
        b.rect_box(
            MaterialSlot::MetalIron,
            PlanRect::at(pt.x, pt.z, 0.056, 0.056),
            PLAZA_TOP_Y,
            0.25,
        );
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(pt.x, pt.z, 0.042, 0.042),
            0.24,
            post_top,
        );
    }

    // Open side trellis lattice frames on the +/-X flanks (keeps +/-Z archway walk-through open).
    for sx in [-hx, hx] {
        for ty in [0.52_f64, 0.88, 1.24] {
            b.rect_box(
                MaterialSlot::WoodOak,
                PlanRect::at(sx, 0.0, 0.018, hz - 0.03),
                ty - 0.016,
                ty + 0.016,
            );
        }
        for tz in [-0.22_f64, 0.0, 0.22] {
            b.rect_box(
                MaterialSlot::WoodOak,
                PlanRect::at(sx, tz, 0.016, 0.016),
                0.56,
                post_top - 0.04,
            );
        }
        // Top side eave header beam with crisp cantilevered tails.
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(sx, 0.0, 0.048, hz + 0.14),
            post_top,
            post_top + 0.075,
        );
    }

    // Three gracefully arched oak ribs spanning across X.
    let arch_segs: u32 = 8;
    for rz in [-hz, 0.0, hz] {
        let mut pts = Vec::with_capacity(usize::try_from(arch_segs + 1).unwrap_or(9));
        for i in 0..=arch_segs {
            let u = (f64::from(i) / f64::from(arch_segs)).mul_add(2.0, -1.0);
            let y = rise.mul_add(1.0 - u * u, post_top + 0.05);
            pts.push(Vec3::new(u * (hx + 0.05), y, rz));
        }
        b.tube(MaterialSlot::WoodOak, &pts, 0.034, 6);
    }

    // Seven slim longitudinal oak purlin slats seated atop the arched ribs.
    let purlins: u32 = 7;
    for k in 0..purlins {
        let u = (f64::from(k) / f64::from(purlins - 1)).mul_add(1.76, -0.88);
        let y = rise.mul_add(1.0 - u * u, post_top + 0.095);
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(u * hx, 0.0, 0.022, hz + 0.14),
            y - 0.018,
            y + 0.018,
        );
    }

    // Delicate climbing-vine accent draping one upper oak shoulder.
    let vine_c = Vec3::new(0.56, 1.50, -0.34);
    b.push_foliage_anchor(CanopyColorAnchor {
        center: vine_c.to_f32_array(),
        radius: 0.30,
    });
    scatter_card_cluster(
        b,
        vine_c,
        vine_c,
        Vec3::new(0.18, 0.16, 0.16),
        10,
        (0.14, 0.21),
        8219,
    );
    for (dx, dy, dz) in [
        (0.08, 0.06, -0.06),
        (-0.06, 0.10, 0.04),
        (0.04, -0.08, 0.08),
    ] {
        b.yaw_box(
            MaterialSlot::BannerCoral,
            Vec3::new(vine_c.x + dx, vine_c.y + dy, vine_c.z + dz),
            Vec3::new(0.028, 0.024, 0.024),
            0.4,
        );
    }
}

fn add_park_bench(b: &mut ForgeBuilder, cx: f64, cz: f64, y0: f64, yaw: f64) {
    let cy = yaw.cos();
    let sy = yaw.sin();
    let to_w = |lx: f64, y: f64, lz: f64| -> Vec3 {
        Vec3::new(
            lx.mul_add(cy, cx) - lz * sy,
            y,
            lx.mul_add(sy, cz) + lz * cy,
        )
    };

    // Sculpted cast-iron leg frames, backrest stanchions, and tiny armrests.
    for sx in [-0.24_f64, 0.24] {
        b.tube(
            MaterialSlot::MetalIron,
            &[
                to_w(sx, y0, 0.085),
                to_w(sx, y0 + 0.19, 0.080),
                to_w(sx, y0 + 0.20, -0.080),
                to_w(sx, y0, -0.090),
            ],
            0.015,
            5,
        );
        b.tube(
            MaterialSlot::MetalIron,
            &[to_w(sx, y0 + 0.19, -0.080), to_w(sx, y0 + 0.40, -0.115)],
            0.014,
            5,
        );
        b.tube(
            MaterialSlot::MetalIron,
            &[
                to_w(sx, y0 + 0.20, 0.075),
                to_w(sx, y0 + 0.29, 0.065),
                to_w(sx, y0 + 0.29, -0.090),
            ],
            0.012,
            5,
        );
    }

    // Three spaced warm oak seat slats.
    for sz in [-0.056_f64, 0.0, 0.056] {
        b.yaw_box(
            MaterialSlot::WoodOak,
            to_w(0.0, y0 + 0.215, sz),
            Vec3::new(0.285, 0.014, 0.022),
            yaw,
        );
    }
    // Two spaced warm oak backrest slats.
    for (by, bz) in [(0.305_f64, -0.098), (0.375, -0.110)] {
        b.yaw_box(
            MaterialSlot::WoodOak,
            to_w(0.0, y0 + by, bz),
            Vec3::new(0.285, 0.022, 0.012),
            yaw,
        );
    }
}

#[derive(Clone, Copy)]
struct ParkTreeSpec {
    cx: f64,
    cz: f64,
    trunk_h: f64,
    r_bot: f64,
    r_top: f64,
    lean_x: f64,
    lean_z: f64,
    crown_r: f64,
    card_min: f64,
    card_max: f64,
    seed: u32,
}

fn add_park_trees(b: &mut ForgeBuilder) {
    // Three varied-height asymmetric FoliageCard mini-trees (leaving NE lawn sunny and open).
    let trees = [
        // Tall graceful anchor tree (SW quadrant, leaning subtly inward above the pergola).
        ParkTreeSpec {
            cx: -1.04,
            cz: 0.94,
            trunk_h: 1.58,
            r_bot: 0.115,
            r_top: 0.062,
            lean_x: 0.18,
            lean_z: -0.14,
            crown_r: 0.78,
            card_min: 0.44,
            card_max: 0.64,
            seed: 8301,
        },
        // Medium airy tree (SE quadrant, leaning slightly inward-north).
        ParkTreeSpec {
            cx: 1.06,
            cz: 0.94,
            trunk_h: 1.18,
            r_bot: 0.095,
            r_top: 0.052,
            lean_x: -0.16,
            lean_z: -0.12,
            crown_r: 0.62,
            card_min: 0.36,
            card_max: 0.54,
            seed: 8419,
        },
        // Compact young ornamental tree (NW quadrant, leaning softly east-south).
        ParkTreeSpec {
            cx: -1.04,
            cz: -0.94,
            trunk_h: 0.88,
            r_bot: 0.078,
            r_top: 0.044,
            lean_x: 0.14,
            lean_z: 0.12,
            crown_r: 0.50,
            card_min: 0.32,
            card_max: 0.46,
            seed: 8537,
        },
    ];
    for spec in trees {
        add_asymmetric_park_tree(b, spec);
    }

    // Tiny low sunlit foliage-card shrub tuft in the open NE quadrant (no sphere blobs).
    let tuft = Vec3::new(1.24, LAWN_TOP_Y + 0.11, -1.02);
    b.push_foliage_anchor(CanopyColorAnchor {
        center: tuft.to_f32_array(),
        radius: 0.24,
    });
    scatter_card_cluster(
        b,
        tuft,
        tuft,
        Vec3::new(0.14, 0.08, 0.14),
        10,
        (0.16, 0.24),
        8641,
    );
}

fn add_asymmetric_park_tree(b: &mut ForgeBuilder, t: ParkTreeSpec) {
    let base = Vec3::new(t.cx, LAWN_TOP_Y, t.cz);
    let mid = Vec3::new(
        t.lean_x.mul_add(0.45, t.cx),
        LAWN_TOP_Y + t.trunk_h * 0.52,
        t.lean_z.mul_add(0.45, t.cz),
    );
    let top = Vec3::new(t.cx + t.lean_x, LAWN_TOP_Y + t.trunk_h, t.cz + t.lean_z);

    b.cylinder(
        MaterialSlot::WoodBark,
        FrustumSpec {
            cx: t.cx,
            cz: t.cz,
            y0: LAWN_TOP_Y,
            y1: LAWN_TOP_Y + 0.18,
            r_bot: t.r_bot,
            r_top: t.r_top * 1.25,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.tube(MaterialSlot::WoodBark, &[base, mid, top], t.r_top, 7);

    // Four asymmetric forked dark-bark branches.
    let fork_y = t.trunk_h.mul_add(0.76, LAWN_TOP_Y);
    let fork = Vec3::new(
        t.lean_x.mul_add(0.78, t.cx),
        fork_y,
        t.lean_z.mul_add(0.78, t.cz),
    );
    let dirs = [
        Vec3::new(0.28, 0.34, -0.14),
        Vec3::new(-0.22, 0.30, 0.16),
        Vec3::new(-0.10, 0.38, -0.24),
        Vec3::new(0.16, 0.36, 0.22),
    ];
    for (idx, d) in dirs.into_iter().enumerate() {
        let tip = Vec3::new(
            (d.x * t.crown_r * 1.25).mul_add(1.0, fork.x),
            (d.y * t.crown_r * 1.25).mul_add(1.0, fork.y),
            (d.z * t.crown_r * 1.25).mul_add(1.0, fork.z),
        );
        b.tube(MaterialSlot::WoodBark, &[fork, tip], t.r_top * 0.48, 5);
        if idx == 0 || idx == 2 {
            let twig = Vec3::new(tip.x + d.z * 0.14, tip.y + 0.14, tip.z - d.x * 0.14);
            b.tube(MaterialSlot::WoodBark, &[tip, twig], t.r_top * 0.28, 4);
        }
    }

    // Unified crown color anchor for sunlit lime-gold tips & shaded forest-green interior.
    let crown_ctr = Vec3::new(
        t.lean_x.mul_add(1.25, t.cx),
        t.crown_r.mul_add(0.62, top.y),
        t.lean_z.mul_add(1.25, t.cz),
    );
    b.push_foliage_anchor(CanopyColorAnchor {
        center: crown_ctr.to_f32_array(),
        radius: f64_to_f32(t.crown_r * 1.25),
    });

    // Three offset asymmetric sub-crown lobes biased subtly inward for clean footprint margin.
    let lobes = [
        (
            Vec3::new(0.26, -0.06, -0.14),
            Vec3::new(0.42, 0.32, 0.38),
            12_u32,
            11_u32,
        ),
        (
            Vec3::new(-0.20, 0.04, 0.18),
            Vec3::new(0.38, 0.32, 0.38),
            11_u32,
            29_u32,
        ),
        (
            Vec3::new(0.04, 0.30, -0.06),
            Vec3::new(0.44, 0.30, 0.40),
            12_u32,
            53_u32,
        ),
    ];
    for (off, rad, count, salt) in lobes {
        let ctr = Vec3::new(
            (off.x * t.crown_r).mul_add(1.0, crown_ctr.x),
            (off.y * t.crown_r).mul_add(1.0, crown_ctr.y),
            (off.z * t.crown_r).mul_add(1.0, crown_ctr.z),
        );
        let radii = Vec3::new(rad.x * t.crown_r, rad.y * t.crown_r, rad.z * t.crown_r);
        scatter_card_cluster(
            b,
            ctr,
            crown_ctr,
            radii,
            count,
            (t.card_min, t.card_max),
            t.seed.wrapping_add(salt),
        );
    }
}

fn add_flower_bed_planters(b: &mut ForgeBuilder) {
    let spots = [
        (-0.88_f64, -1.39_f64, 8701_u32, true),
        (0.88, -1.39, 8737, false),
        (-0.88, 1.39, 8761, false),
        (0.88, 1.39, 8797, true),
    ];
    for (cx, cz, seed, coral_first) in spots {
        let rect = PlanRect::at(cx, cz, 0.24, 0.13);
        b.chamfered_slab(MaterialSlot::RoofClay, rect, LAWN_TOP_Y, 0.30, 0.03);
        b.chamfered_slab(
            MaterialSlot::RoofClay,
            rect.expand(0.024, 0.022),
            0.30,
            0.34,
            0.03,
        );
        b.rect_box(
            MaterialSlot::WoodBark,
            rect.expand(-0.035, -0.028),
            0.34,
            0.365,
        );
        let anchor = Vec3::new(cx, 0.42, cz);
        b.push_foliage_anchor(CanopyColorAnchor {
            center: anchor.to_f32_array(),
            radius: 0.24,
        });
        scatter_card_cluster(
            b,
            anchor,
            anchor,
            Vec3::new(0.16, 0.06, 0.08),
            8,
            (0.12, 0.18),
            seed,
        );
        for k in 0..5_u32 {
            let t = (f64::from(k) + 0.5) / 5.0;
            let bx = t.mul_add(0.36, cx - 0.18);
            let bz = if k.is_multiple_of(2) {
                cz - 0.025
            } else {
                cz + 0.025
            };
            let by = if k % 3 == 0 { 0.455 } else { 0.425 };
            let use_coral = k.is_multiple_of(2) == coral_first;
            let mat = if use_coral {
                MaterialSlot::BannerCoral
            } else {
                MaterialSlot::BannerAmber
            };
            b.yaw_box(
                mat,
                Vec3::new(bx, by, bz),
                Vec3::new(0.034, 0.028, 0.028),
                f64::from(k) * 0.55,
            );
        }
    }
}

fn add_corner_iron_posts(b: &mut ForgeBuilder) {
    // Seated along the outer stone plinth margin (1.70 clears the 1.65 curb and 1.78/0.08 chamfer).
    let off = 1.70;
    for pt in symmetric_corners(off, off) {
        let sx = pt.x.signum();
        let sz = pt.z.signum();
        b.cylinder(
            MaterialSlot::MetalIron,
            FrustumSpec {
                cx: pt.x,
                cz: pt.z,
                y0: BASE_TOP_Y,
                y1: 0.15,
                r_bot: 0.056,
                r_top: 0.042,
                segs: 8,
                yaw_offset: 0.0,
            },
        );
        b.cylinder(
            MaterialSlot::MetalIron,
            FrustumSpec {
                cx: pt.x,
                cz: pt.z,
                y0: 0.15,
                y1: 0.48,
                r_bot: 0.034,
                r_top: 0.026,
                segs: 8,
                yaw_offset: 0.0,
            },
        );
        b.cylinder(
            MaterialSlot::MetalIron,
            FrustumSpec {
                cx: pt.x,
                cz: pt.z,
                y0: 0.48,
                y1: 0.55,
                r_bot: 0.036,
                r_top: 0.012,
                segs: 8,
                yaw_offset: 0.0,
            },
        );
        // Short low decorative iron corner rail arms wrapping slightly inward along the apron.
        let stub_x = sx.mul_add(-0.28, pt.x);
        let stub_z = sz.mul_add(-0.28, pt.z);
        for (ex, ez) in [(stub_x, pt.z), (pt.x, stub_z)] {
            b.cylinder(
                MaterialSlot::MetalIron,
                FrustumSpec {
                    cx: ex,
                    cz: ez,
                    y0: BASE_TOP_Y,
                    y1: 0.42,
                    r_bot: 0.020,
                    r_top: 0.018,
                    segs: 6,
                    yaw_offset: 0.0,
                },
            );
            b.tube(
                MaterialSlot::MetalIron,
                &[Vec3::new(pt.x, 0.36, pt.z), Vec3::new(ex, 0.36, ez)],
                0.012,
                5,
            );
        }
    }
}

#[derive(Clone, Copy)]
struct AnnularSpec {
    y0: f64,
    y1: f64,
    r_in: f64,
    r_out_bot: f64,
    r_out_top: f64,
    segs: u32,
    yaw_offset: f64,
}

fn add_annular_prism(b: &mut ForgeBuilder, mat: MaterialSlot, s: AnnularSpec) {
    let n = s.segs.max(4);
    for i in 0..n {
        let a0 = s.yaw_offset + TAU * f64::from(i) / f64::from(n);
        let a1 = s.yaw_offset + TAU * f64::from(i + 1) / f64::from(n);
        let (c0, s0) = (a0.cos(), a0.sin());
        let (c1, s1) = (a1.cos(), a1.sin());
        let r0 = vec![
            Vec3::new(s.r_in * c0, s.y0, s.r_in * s0),
            Vec3::new(s.r_out_bot * c0, s.y0, s.r_out_bot * s0),
            Vec3::new(s.r_out_top * c0, s.y1, s.r_out_top * s0),
            Vec3::new(s.r_in * c0, s.y1, s.r_in * s0),
        ];
        let r1 = vec![
            Vec3::new(s.r_in * c1, s.y0, s.r_in * s1),
            Vec3::new(s.r_out_bot * c1, s.y0, s.r_out_bot * s1),
            Vec3::new(s.r_out_top * c1, s.y1, s.r_out_top * s1),
            Vec3::new(s.r_in * c1, s.y1, s.r_in * s1),
        ];
        b.prism_loft(mat, &[r0, r1], false, false);
    }
}

fn scatter_card_cluster(
    b: &mut ForgeBuilder,
    center: Vec3,
    normal_center: Vec3,
    radii: Vec3,
    count: u32,
    size_range: (f64, f64),
    seed: u32,
) {
    let n = count.max(1);
    let golden_angle = PI * (3.0 - 5.0_f64.sqrt());
    for i in 0..n {
        let t = (f64::from(i) + 0.5) / f64::from(n);
        let y_unit = 1.0 - 2.0 * t;
        let ring_r = (1.0 - y_unit * y_unit).max(0.0).sqrt();
        let theta = f64::from(i).mul_add(golden_angle, (hash_unit(seed, i, 1) - 0.5) * 0.72);
        let shell = 0.52_f64.mul_add(hash_unit(seed, i, 2), 0.48);
        let pos_c = Vec3::new(
            (radii.x * ring_r * shell).mul_add(theta.cos(), center.x),
            (radii.y * y_unit * shell).mul_add(1.0, center.y),
            (radii.z * ring_r * shell).mul_add(theta.sin(), center.z),
        );
        let size = (size_range.1 - size_range.0).mul_add(hash_unit(seed, i, 3), size_range.0);
        let roll = hash_unit(seed, i, 4) * TAU;
        let tilt_u = (hash_unit(seed, i, 5) - 0.5) * 1.05;
        let tilt_v = (hash_unit(seed, i, 6) - 0.5) * 1.05;
        add_leaf_card(b, pos_c, normal_center, size, roll, tilt_u, tilt_v);
    }
}

fn hash_unit(seed: u32, idx: u32, salt: u32) -> f64 {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(idx.wrapping_mul(0x85EB_CA6B))
        .wrapping_add(salt.wrapping_mul(0xC2B2_AE35));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    f64::from(h & 0xFFFF) / 65_535.0
}

fn f64_to_f32(val: f64) -> f32 {
    Vec3::new(val, 0.0, 0.0).to_f32_array()[0]
}
