//! Draped cloth squatter banners, timber poles, rooftop speakers, and pennant bunting garlands.

use std::f64::consts::PI;

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{BuiltMesh, ForgeBuilder, FrustumSpec, PlanRect},
    ids::MaterialSlot,
};

#[derive(Clone, Copy)]
struct BannerSpec {
    center_u: f64,
    plane: f64,
    width: f64,
    y_top: f64,
    y_bot: f64,
    tilt_y: f64,
    bulge: f64,
    along_z: bool,
    mat: MaterialSlot,
}

const BANNER_OFFSET: f64 = 1.84;

const FACADE_BANNERS: [BannerSpec; 8] = [
    BannerSpec {
        center_u: 0.0,
        plane: BANNER_OFFSET,
        width: 2.86,
        y_top: 1.42,
        y_bot: 0.80,
        tilt_y: -0.06,
        bulge: 0.05,
        along_z: false,
        mat: MaterialSlot::BannerCoral,
    },
    BannerSpec {
        center_u: 0.0,
        plane: BANNER_OFFSET + 0.025,
        width: 2.64,
        y_top: 1.18,
        y_bot: 1.02,
        tilt_y: -0.06,
        bulge: 0.05,
        along_z: false,
        mat: MaterialSlot::BannerAmber,
    },
    BannerSpec {
        center_u: 0.0,
        plane: BANNER_OFFSET,
        width: 2.52,
        y_top: 3.98,
        y_bot: 3.12,
        tilt_y: -0.14,
        bulge: 0.06,
        along_z: false,
        mat: MaterialSlot::BannerTeal,
    },
    BannerSpec {
        center_u: 0.0,
        plane: BANNER_OFFSET + 0.026,
        width: 2.28,
        y_top: 3.64,
        y_bot: 3.44,
        tilt_y: -0.12,
        bulge: 0.06,
        along_z: false,
        mat: MaterialSlot::TrimCream,
    },
    BannerSpec {
        center_u: -0.64,
        plane: -BANNER_OFFSET,
        width: 1.24,
        y_top: 3.98,
        y_bot: 2.94,
        tilt_y: 0.08,
        bulge: -0.06,
        along_z: false,
        mat: MaterialSlot::BannerAmber,
    },
    BannerSpec {
        center_u: 0.68,
        plane: -BANNER_OFFSET,
        width: 1.24,
        y_top: 4.10,
        y_bot: 3.18,
        tilt_y: 0.10,
        bulge: -0.06,
        along_z: false,
        mat: MaterialSlot::BannerCoral,
    },
    BannerSpec {
        center_u: 0.0,
        plane: BANNER_OFFSET,
        width: 2.36,
        y_top: 3.92,
        y_bot: 3.04,
        tilt_y: -0.16,
        bulge: 0.06,
        along_z: true,
        mat: MaterialSlot::BannerCoral,
    },
    BannerSpec {
        center_u: 0.0,
        plane: -BANNER_OFFSET,
        width: 2.36,
        y_top: 3.80,
        y_bot: 2.92,
        tilt_y: 0.16,
        bulge: -0.06,
        along_z: true,
        mat: MaterialSlot::BannerTeal,
    },
];

/// Builds `squat_banner`: angled draped cloth banners on timber poles & diagonal pennant garlands.
#[must_use]
pub fn build_squat_banner() -> BuiltMesh {
    let mut b = ForgeBuilder::new("squat_banner");
    add_banner_poles(&mut b);
    for spec in FACADE_BANNERS {
        emit_draped_banner(&mut b, spec);
    }
    add_pennant_garland(
        &mut b,
        Vec3::new(-1.82, 4.92, BANNER_OFFSET),
        Vec3::new(1.82, 2.18, BANNER_OFFSET),
        7,
        1,
    );
    add_pennant_garland(
        &mut b,
        Vec3::new(BANNER_OFFSET, 4.86, 1.82),
        Vec3::new(BANNER_OFFSET, 2.24, -1.82),
        7,
        2,
    );
    add_rooftop_rig(&mut b);
    b.finish(1.0, 0.62)
}

fn add_banner_poles(b: &mut ForgeBuilder) {
    for sx in [-1.52, 1.52] {
        b.cylinder(
            MaterialSlot::WoodOak,
            FrustumSpec {
                cx: sx,
                cz: BANNER_OFFSET,
                y0: 0.0,
                y1: 1.52,
                r_bot: 0.038,
                r_top: 0.028,
                segs: 6,
                yaw_offset: 0.0,
            },
        );
    }
    let bars = [
        [
            Vec3::new(-1.58, 1.44, BANNER_OFFSET),
            Vec3::new(1.58, 1.36, BANNER_OFFSET),
        ],
        [
            Vec3::new(-1.38, 4.02, BANNER_OFFSET),
            Vec3::new(1.38, 3.84, BANNER_OFFSET),
        ],
        [
            Vec3::new(-1.42, 3.96, -BANNER_OFFSET),
            Vec3::new(1.42, 4.14, -BANNER_OFFSET),
        ],
        [
            Vec3::new(BANNER_OFFSET, 3.96, -1.28),
            Vec3::new(BANNER_OFFSET, 3.74, 1.28),
        ],
        [
            Vec3::new(-BANNER_OFFSET, 3.76, -1.28),
            Vec3::new(-BANNER_OFFSET, 3.98, 1.28),
        ],
    ];
    for bar in bars {
        b.tube(MaterialSlot::WoodOak, &bar, 0.026, 5);
    }
}

fn emit_draped_banner(b: &mut ForgeBuilder, s: BannerSpec) {
    let segs: u32 = 6;
    let hw = s.width * 0.5;
    let mut rings = Vec::with_capacity(7);
    let mut top_hem = Vec::with_capacity(2);
    let mut bot_hem = Vec::with_capacity(2);
    for i in 0..=segs {
        let t = f64::from(i) / f64::from(segs);
        let y_l = (s.y_bot - s.y_top).mul_add(t, s.y_top);
        let y_m = y_l + s.tilt_y * 0.5 - (t * PI).sin() * 0.035;
        let y_r = y_l + s.tilt_y;
        let wave = (t * PI * 2.5).sin() * (s.bulge.abs() * 0.42);
        let out_l = s.plane + (t * PI).sin() * s.bulge + wave;
        let out_m = s.plane + (t * PI).sin() * (s.bulge * 1.18) - wave * 0.7;
        let out_r = s.plane + (t * PI).sin() * s.bulge + wave * 0.85;
        let thick = 0.012;
        let pt = |u: f64, y: f64, out: f64, off: f64| -> Vec3 {
            if s.along_z {
                Vec3::new(out + off, y, s.center_u + u)
            } else {
                Vec3::new(s.center_u + u, y, out + off)
            }
        };
        rings.push(vec![
            pt(-hw, y_l, out_l, -thick),
            pt(0.0, y_m, out_m, -thick),
            pt(hw, y_r, out_r, -thick),
            pt(hw, y_r, out_r, thick),
            pt(0.0, y_m, out_m, thick),
            pt(-hw, y_l, out_l, thick),
        ]);
        if i == 0 || i == segs {
            let line = vec![
                pt(-hw, y_l, out_l, 0.0),
                pt(0.0, y_m, out_m, 0.0),
                pt(hw, y_r, out_r, 0.0),
            ];
            if i == 0 {
                top_hem = line;
            } else {
                bot_hem = line;
            }
        }
    }
    b.prism_loft(s.mat, &rings, true, true);
    if s.y_top - s.y_bot > 0.35 {
        b.tube(MaterialSlot::MetalIron, &top_hem, 0.018, 4);
        b.tube(MaterialSlot::MetalIron, &bot_hem, 0.018, 4);
    }
}

fn add_pennant_garland(b: &mut ForgeBuilder, start: Vec3, end: Vec3, count: u32, offset: usize) {
    let colors = [
        MaterialSlot::BannerCoral,
        MaterialSlot::BannerAmber,
        MaterialSlot::BannerTeal,
        MaterialSlot::TrimCream,
    ];
    b.tube(MaterialSlot::MetalIron, &[start, end], 0.012, 4);
    for k in 1..=count {
        let t = f64::from(k) / f64::from(count + 1);
        let sag = (t * PI).sin() * 0.22;
        let px = (end.x - start.x).mul_add(t, start.x);
        let py = (end.y - start.y).mul_add(t, start.y) - sag;
        let pz = (end.z - start.z).mul_add(t, start.z);
        let mat = colors[(offset + usize::try_from(k).unwrap_or(0)) % colors.len()];
        b.rect_frustum(
            mat,
            PlanRect::at(px, pz, 0.11, 0.04),
            PlanRect::at(px, pz, 0.01, 0.01),
            py - 0.18,
            py,
        );
    }
}

fn add_rooftop_rig(b: &mut ForgeBuilder) {
    for px in [-0.96, 0.96] {
        b.rect_box(
            MaterialSlot::MetalIron,
            PlanRect::at(px, 1.05, 0.24, 0.20),
            5.15,
            5.72,
        );
        b.cylinder(
            MaterialSlot::MetalSteel,
            FrustumSpec {
                cx: px,
                cz: 1.25,
                y0: 5.34,
                y1: 5.56,
                r_bot: 0.11,
                r_top: 0.11,
                segs: 8,
                yaw_offset: 0.0,
            },
        );
    }
    let poles = [
        Vec3::new(-1.58, 6.08, -1.58),
        Vec3::new(1.58, 6.08, -1.58),
        Vec3::new(1.58, 6.08, 1.58),
        Vec3::new(-1.58, 6.08, 1.58),
    ];
    for p in poles {
        b.cylinder(
            MaterialSlot::WoodOak,
            FrustumSpec {
                cx: p.x,
                cz: p.z,
                y0: 4.92,
                y1: p.y,
                r_bot: 0.032,
                r_top: 0.024,
                segs: 6,
                yaw_offset: 0.0,
            },
        );
    }
    for edge in 0..4_usize {
        add_pennant_garland(b, poles[edge], poles[(edge + 1) % 4], 6, edge);
    }
    add_pennant_garland(b, poles[0], poles[2], 7, 1);
    add_pennant_garland(b, poles[1], poles[3], 6, 3);
}
