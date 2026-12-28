//! Props, construction/squatter overlays, transit vehicles, and stylized diorama figurines.

pub mod banners;
pub mod berlin;
pub mod street;

pub use banners::build_squat_banner;
pub use berlin::{build_ampel, build_bike_rack, build_cafe_set, build_litfass};
pub use street::{build_park_fountain, build_parked_car, build_quay_pier};

use std::f64::consts::TAU;

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{
        BuiltMesh, ForgeBuilder, FrustumSpec, PlanRect, SmoothEllipsoidSpec,
        add_linden_foliage_tree,
    },
    ids::MaterialSlot,
};

/// Builds `linden_tree`: gnarled trunk, visible branches, cast-iron grate, and 64 leaf-sprig cards.
#[must_use]
pub fn build_linden_tree() -> BuiltMesh {
    let mut b = ForgeBuilder::new("linden_tree");
    add_linden_foliage_tree(&mut b);
    b.finish_mesh(0.9, 0.50)
}

/// Builds `street_lamp`: classic Berlin Schinkel-inspired dark cast-iron hexagonal streetlamp.
#[must_use]
pub fn build_street_lamp() -> BuiltMesh {
    let mut b = ForgeBuilder::new("street_lamp");
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.0,
            y1: 0.14,
            r_bot: 0.15,
            r_top: 0.11,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.14,
            y1: 0.52,
            r_bot: 0.095,
            r_top: 0.062,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.52,
            y1: 2.08,
            r_bot: 0.052,
            r_top: 0.032,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 2.04,
            y1: 2.16,
            r_bot: 0.06,
            r_top: 0.16,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::WindowLit,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 2.16,
            y1: 2.42,
            r_bot: 0.13,
            r_top: 0.17,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 2.42,
            y1: 2.58,
            r_bot: 0.22,
            r_top: 0.03,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalBrass,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 2.56,
            y1: 2.66,
            r_bot: 0.03,
            r_top: 0.01,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.finish(0.7, 0.55)
}

/// Builds `tower_crane`: yellow lattice-style construction mast, jib, counterweight, and hook.
#[must_use]
pub fn build_tower_crane() -> BuiltMesh {
    let mut b = ForgeBuilder::new("tower_crane");
    b.chamfered_slab(
        MaterialSlot::ConcretePanel,
        PlanRect::centered(0.72, 0.72),
        0.0,
        0.34,
        0.08,
    );

    let mast_hw = 0.28;
    let mast_top = 10.6;
    for sx in [-1.0_f64, 1.0_f64] {
        for sz in [-1.0_f64, 1.0_f64] {
            b.rect_box(
                MaterialSlot::CraneYellow,
                PlanRect::at(sx * mast_hw, sz * mast_hw, 0.058, 0.058),
                0.34,
                mast_top,
            );
        }
    }
    let tiers: u32 = 10;
    let step = (mast_top - 0.34) / f64::from(tiers);
    for t in 0..tiers {
        let y0 = f64::from(t).mul_add(step, 0.34);
        let y1 = y0 + step;
        let ym = f64::midpoint(y0, y1);
        b.rect_box(
            MaterialSlot::CraneYellow,
            PlanRect::centered(mast_hw, 0.036),
            ym - 0.028,
            ym + 0.028,
        );
        b.tube(
            MaterialSlot::CraneYellow,
            &[
                Vec3::new(-mast_hw, y0, -mast_hw),
                Vec3::new(mast_hw, y1, -mast_hw),
            ],
            0.032,
            5,
        );
        b.tube(
            MaterialSlot::CraneYellow,
            &[
                Vec3::new(mast_hw, y0, mast_hw),
                Vec3::new(-mast_hw, y1, mast_hw),
            ],
            0.032,
            5,
        );
    }

    b.chamfered_slab(
        MaterialSlot::CraneYellow,
        PlanRect::at(0.42, 0.0, 0.28, 0.32),
        9.45,
        10.18,
        0.04,
    );
    b.rect_box(
        MaterialSlot::WindowDark,
        PlanRect::at(0.46, -0.32, 0.20, 0.02),
        9.64,
        10.02,
    );
    b.rect_frustum(
        MaterialSlot::CraneYellow,
        PlanRect::centered(0.32, 0.32),
        PlanRect::centered(0.06, 0.06),
        mast_top,
        11.65,
    );

    add_crane_boom_and_hook(&mut b);
    b.finish(1.2, 0.56)
}

fn add_crane_boom_and_hook(b: &mut ForgeBuilder) {
    let boom_y = 10.28;
    for sx in [-0.22, 0.22] {
        b.rect_box(
            MaterialSlot::CraneYellow,
            PlanRect::at(sx, -0.95, 0.046, 3.85),
            boom_y - 0.042,
            boom_y + 0.042,
        );
    }
    b.rect_box(
        MaterialSlot::CraneYellow,
        PlanRect::at(0.0, -0.95, 0.046, 3.85),
        boom_y + 0.34,
        boom_y + 0.425,
    );
    for k in 0..10_u32 {
        let bz = f64::from(k).mul_add(0.76, -4.40);
        b.tube(
            MaterialSlot::CraneYellow,
            &[
                Vec3::new(-0.22, boom_y, bz),
                Vec3::new(0.0, boom_y + 0.38, bz),
            ],
            0.029,
            5,
        );
        b.tube(
            MaterialSlot::CraneYellow,
            &[
                Vec3::new(0.22, boom_y, bz),
                Vec3::new(0.0, boom_y + 0.38, bz),
            ],
            0.029,
            5,
        );
    }
    b.chamfered_slab(
        MaterialSlot::ConcretePanel,
        PlanRect::at(0.0, 2.38, 0.36, 0.46),
        boom_y - 0.22,
        boom_y + 0.36,
        0.04,
    );
    b.tube(
        MaterialSlot::MetalIron,
        &[
            Vec3::new(0.0, 11.60, 0.0),
            Vec3::new(0.0, boom_y + 0.37, -3.95),
        ],
        0.018,
        4,
    );
    b.tube(
        MaterialSlot::MetalIron,
        &[
            Vec3::new(0.0, 11.60, 0.0),
            Vec3::new(0.0, boom_y + 0.37, 2.52),
        ],
        0.018,
        4,
    );
    b.rect_box(
        MaterialSlot::MetalIron,
        PlanRect::at(0.0, -3.25, 0.16, 0.18),
        boom_y - 0.16,
        boom_y - 0.04,
    );
    b.tube(
        MaterialSlot::MetalSteel,
        &[
            Vec3::new(0.0, boom_y - 0.16, -3.25),
            Vec3::new(0.0, 6.45, -3.25),
        ],
        0.014,
        4,
    );
    b.chamfered_slab(
        MaterialSlot::CraneYellow,
        PlanRect::at(0.0, -3.25, 0.12, 0.12),
        6.22,
        6.48,
        0.03,
    );
    b.rect_box(
        MaterialSlot::MetalIron,
        PlanRect::at(0.0, -3.25, 0.06, 0.04),
        6.02,
        6.24,
    );
}

/// Builds `scaffold`: wraparound steel tubular scaffolding frame and planking for `1x1` upgrades.
#[must_use]
pub fn build_scaffold() -> BuiltMesh {
    let mut b = ForgeBuilder::new("scaffold");
    let r_out = 1.88;
    let r_in = 1.66;
    let height = 5.45;
    let stations = [-1.66, -0.56, 0.56, 1.66];

    for &s in &stations {
        for r in [r_in, r_out] {
            for sign in [-1.0_f64, 1.0_f64] {
                b.rect_box(
                    MaterialSlot::MetalSteel,
                    PlanRect::at(s, sign * r, 0.024, 0.024),
                    0.0,
                    height,
                );
                b.rect_box(
                    MaterialSlot::MetalSteel,
                    PlanRect::at(sign * r, s, 0.024, 0.024),
                    0.0,
                    height,
                );
            }
        }
    }

    for level in 1..=5_u32 {
        let y = f64::from(level) * 1.02;
        let rm = f64::midpoint(r_in, r_out);
        for sign in [-1.0_f64, 1.0_f64] {
            b.rect_box(
                MaterialSlot::WoodOak,
                PlanRect::at(0.0, sign * rm, 1.72, 0.10),
                y,
                y + 0.045,
            );
            b.rect_box(
                MaterialSlot::WoodOak,
                PlanRect::at(sign * rm, 0.0, 0.10, 1.72),
                y,
                y + 0.045,
            );
            b.rect_box(
                MaterialSlot::MetalSteel,
                PlanRect::at(0.0, sign * r_out, 1.74, 0.018),
                y + 0.34,
                y + 0.38,
            );
            b.rect_box(
                MaterialSlot::MetalSteel,
                PlanRect::at(sign * r_out, 0.0, 0.018, 1.74),
                y + 0.34,
                y + 0.38,
            );
            if level % 2 == 1 {
                b.rect_box(
                    MaterialSlot::AwningSage,
                    PlanRect::at(0.0, sign * (r_out + 0.02), 1.48, 0.012),
                    y + 0.06,
                    y + 0.32,
                );
                b.rect_box(
                    MaterialSlot::AwningSage,
                    PlanRect::at(sign * (r_out + 0.02), 0.0, 0.012, 1.48),
                    y + 0.06,
                    y + 0.32,
                );
            }
        }
    }
    b.finish(1.0, 0.62)
}

/// Builds `tram_car`: iconic Berlin yellow articulated 2-car tram (`~3.4 x 1.05 x 1.25 m`).
#[must_use]
pub fn build_tram_car() -> BuiltMesh {
    let mut b = ForgeBuilder::new("tram_car");
    for cz in [-0.88, 0.88] {
        let car = PlanRect::at(0.0, cz, 0.50, 0.78);
        b.chamfered_slab(
            MaterialSlot::MetalIron,
            car.expand(-0.04, -0.08),
            0.0,
            0.18,
            0.06,
        );
        b.chamfered_slab(MaterialSlot::TramYellow, car, 0.18, 1.04, 0.10);
        b.chamfered_slab(
            MaterialSlot::WindowDark,
            car.expand(0.01, -0.08),
            0.54,
            0.88,
            0.08,
        );
        b.chamfered_slab(
            MaterialSlot::PlasterWhite,
            car.expand(-0.06, -0.06),
            1.04,
            1.14,
            0.08,
        );
        for wz in [cz - 0.42, cz + 0.42] {
            for wx in [-0.36, 0.36] {
                b.cylinder(
                    MaterialSlot::MetalIron,
                    FrustumSpec {
                        cx: wx,
                        cz: wz,
                        y0: 0.0,
                        y1: 0.14,
                        r_bot: 0.09,
                        r_top: 0.09,
                        segs: 6,
                        yaw_offset: 0.0,
                    },
                );
            }
        }
    }
    b.rect_box(
        MaterialSlot::MetalIron,
        PlanRect::centered(0.42, 0.16),
        0.22,
        1.00,
    );
    for ez in [-1.67, 1.67] {
        b.rect_box(
            MaterialSlot::WindowDark,
            PlanRect::at(0.0, ez, 0.36, 0.02),
            0.56,
            0.88,
        );
        for lx in [-0.24, 0.24] {
            b.ellipsoid(
                MaterialSlot::WindowLit,
                Vec3::new(lx, 0.36, ez),
                Vec3::new(0.06, 0.05, 0.04),
                4,
                6,
            );
        }
    }
    b.tube(
        MaterialSlot::MetalSteel,
        &[
            Vec3::new(0.0, 1.14, -0.78),
            Vec3::new(0.0, 1.44, -0.96),
            Vec3::new(0.0, 1.54, -0.72),
        ],
        0.02,
        4,
    );
    b.rect_box(
        MaterialSlot::MetalIron,
        PlanRect::at(0.0, -0.72, 0.34, 0.03),
        1.52,
        1.56,
    );
    b.finish(0.6, 0.56)
}

/// Builds `police_van`: sleek silver-and-navy modern Berlin patrol van with blue lightbar.
#[must_use]
pub fn build_police_van() -> BuiltMesh {
    let mut b = ForgeBuilder::new("police_van");
    let body = PlanRect::centered(0.46, 0.92);
    b.chamfered_slab(
        MaterialSlot::MetalIron,
        body.expand(-0.04, -0.06),
        0.08,
        0.22,
        0.08,
    );
    b.chamfered_slab(MaterialSlot::PoliceNavy, body, 0.22, 0.44, 0.10);
    b.chamfered_slab(
        MaterialSlot::MetalSteel,
        body.expand(-0.01, -0.01),
        0.44,
        0.82,
        0.10,
    );
    b.chamfered_slab(
        MaterialSlot::WindowDark,
        PlanRect::at(0.0, -0.04, 0.46, 0.62),
        0.52,
        0.76,
        0.08,
    );
    b.chamfered_slab(
        MaterialSlot::PoliceNavy,
        body.expand(-0.05, -0.08),
        0.82,
        0.90,
        0.08,
    );
    for bx in [-0.185_f64, 0.185] {
        b.rect_box(
            MaterialSlot::WindowBeacon,
            PlanRect::at(bx, -0.18, 0.115, 0.09),
            0.90,
            1.00,
        );
    }
    b.rect_box(
        MaterialSlot::MetalSteel,
        PlanRect::at(0.0, -0.18, 0.07, 0.10),
        0.90,
        1.01,
    );
    for wx in [-0.42_f64, 0.42] {
        for wz in [-0.56_f64, 0.56] {
            b.wheel_x(Vec3::new(wx, 0.135, wz), 0.135, 0.055, 12);
        }
    }
    for lx in [-0.26, 0.26] {
        b.rect_box(
            MaterialSlot::WindowLit,
            PlanRect::at(lx, -0.92, 0.08, 0.02),
            0.32,
            0.40,
        );
    }
    b.finish(0.5, 0.56)
}

/// Builds `spree_barge`: compact European river cargo/sightseeing barge (`~4.04 x 1.21 m`).
#[must_use]
pub fn build_spree_barge() -> BuiltMesh {
    let mut b = ForgeBuilder::new("spree_barge");
    let hull_bot = PlanRect::centered(0.48, 1.78);
    let hull_top = PlanRect::centered(0.60, 2.02);
    b.rect_frustum(MaterialSlot::BrickDark, hull_bot, hull_top, 0.0, 0.42);
    b.chamfered_slab(
        MaterialSlot::WoodOak,
        PlanRect::centered(0.48, 1.84),
        0.42,
        0.46,
        0.14,
    );
    b.parapet(
        MaterialSlot::MetalIron,
        MaterialSlot::TrimCream,
        hull_top.expand(-0.02, -0.06),
        0.42,
        0.14,
    );

    let cabin = PlanRect::at(0.0, 1.18, 0.40, 0.42);
    b.chamfered_slab(MaterialSlot::PlasterCream, cabin, 0.46, 0.92, 0.05);
    b.rect_box(
        MaterialSlot::WindowLit,
        cabin.expand(0.02, -0.07),
        0.62,
        0.84,
    );
    b.chamfered_slab(
        MaterialSlot::RoofClay,
        cabin.expand(0.05, 0.05),
        0.92,
        1.02,
        0.05,
    );

    let awning = PlanRect::at(0.0, -0.44, 0.42, 0.96);
    b.chamfered_slab(MaterialSlot::BannerTeal, awning, 0.46, 0.68, 0.07);
    for pz in [-1.18, -0.44, 0.30] {
        for px in [-0.36, 0.36] {
            b.rect_box(
                MaterialSlot::TrimCream,
                PlanRect::at(px, pz, 0.022, 0.022),
                0.68,
                0.98,
            );
        }
    }
    b.chamfered_slab(
        MaterialSlot::AwningRed,
        awning.expand(0.04, 0.04),
        0.96,
        1.04,
        0.07,
    );
    b.finish(0.5, 0.60)
}

/// Builds `citizen`: charming stylized diorama pedestrian figurine flush on boots (`~0.80 m`).
#[must_use]
pub fn build_citizen() -> BuiltMesh {
    let mut b = ForgeBuilder::new("citizen");
    add_figurine_body(
        &mut b,
        MaterialSlot::ClothCoat,
        MaterialSlot::TrimCream,
        false,
    );
    b.finish(0.4, 0.60)
}

/// Builds `protester`: stylized figurine holding a raised tilted bright blank placard overhead.
#[must_use]
pub fn build_protester() -> BuiltMesh {
    let mut b = ForgeBuilder::new("protester");
    add_figurine_body(
        &mut b,
        MaterialSlot::BannerCoral,
        MaterialSlot::BannerAmber,
        true,
    );
    b.tube(
        MaterialSlot::WoodOak,
        &[Vec3::new(0.15, 0.70, -0.05), Vec3::new(0.08, 1.44, -0.08)],
        0.019,
        7,
    );
    b.yaw_box(
        MaterialSlot::TrimCream,
        Vec3::new(0.08, 1.28, -0.08),
        Vec3::new(0.26, 0.20, 0.022),
        0.22,
    );
    b.yaw_box(
        MaterialSlot::BannerCoral,
        Vec3::new(0.08, 1.36, -0.08),
        Vec3::new(0.23, 0.048, 0.026),
        0.22,
    );
    b.yaw_box(
        MaterialSlot::BannerAmber,
        Vec3::new(0.08, 1.23, -0.08),
        Vec3::new(0.21, 0.034, 0.026),
        0.22,
    );
    b.finish(0.4, 0.60)
}

fn add_figurine_body(
    b: &mut ForgeBuilder,
    coat: MaterialSlot,
    scarf: MaterialSlot,
    raised_arm: bool,
) {
    let s = 1.12;
    for lx in [-0.048 * s, 0.048 * s] {
        b.chamfered_slab(
            MaterialSlot::HairDark,
            PlanRect::at(lx, -0.015 * s, 0.034 * s, 0.054 * s),
            0.0,
            0.055 * s,
            0.016,
        );
        b.cylinder(
            MaterialSlot::MetalIron,
            FrustumSpec {
                cx: lx,
                cz: 0.0,
                y0: 0.05 * s,
                y1: 0.26 * s,
                r_bot: 0.031 * s,
                r_top: 0.037 * s,
                segs: 10,
                yaw_offset: 0.0,
            },
        );
    }
    b.cylinder(
        coat,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.24 * s,
            y1: 0.56 * s,
            r_bot: 0.128 * s,
            r_top: 0.092 * s,
            segs: 14,
            yaw_offset: TAU / 28.0,
        },
    );
    b.smooth_ellipsoid(
        coat,
        SmoothEllipsoidSpec {
            center: Vec3::new(0.0, 0.55 * s, 0.0),
            radii: Vec3::new(0.122 * s, 0.056 * s, 0.080 * s),
            lat: 6,
            lon: 12,
            up_bias: 0.0,
        },
    );
    b.cylinder(
        scarf,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.56 * s,
            y1: 0.605 * s,
            r_bot: 0.070 * s,
            r_top: 0.066 * s,
            segs: 12,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::SkinWarm,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.60 * s,
            y1: 0.635 * s,
            r_bot: 0.035 * s,
            r_top: 0.037 * s,
            segs: 10,
            yaw_offset: 0.0,
        },
    );
    add_figurine_head_and_arms(b, coat, raised_arm, s);
}

fn add_figurine_head_and_arms(b: &mut ForgeBuilder, coat: MaterialSlot, raised_arm: bool, s: f64) {
    b.tube(
        coat,
        &[
            Vec3::new(-0.11 * s, 0.54 * s, 0.0),
            Vec3::new(-0.14 * s, 0.42 * s, -0.02 * s),
            Vec3::new(-0.12 * s, 0.31 * s, -0.03 * s),
        ],
        0.029 * s,
        8,
    );
    let right_arm = if raised_arm {
        [
            Vec3::new(0.11 * s, 0.54 * s, 0.0),
            Vec3::new(0.16 * s, 0.64 * s, -0.04 * s),
            Vec3::new(0.13 * s, 0.72 * s, -0.06 * s),
        ]
    } else {
        [
            Vec3::new(0.11 * s, 0.54 * s, 0.0),
            Vec3::new(0.14 * s, 0.42 * s, 0.02 * s),
            Vec3::new(0.12 * s, 0.31 * s, 0.03 * s),
        ]
    };
    b.tube(coat, &right_arm, 0.029 * s, 8);
    b.smooth_ellipsoid(
        MaterialSlot::SkinWarm,
        SmoothEllipsoidSpec {
            center: Vec3::new(0.0, 0.705 * s, 0.0),
            radii: Vec3::new(0.088 * s, 0.095 * s, 0.088 * s),
            lat: 8,
            lon: 12,
            up_bias: 0.0,
        },
    );
    b.smooth_ellipsoid(
        MaterialSlot::HairDark,
        SmoothEllipsoidSpec {
            center: Vec3::new(0.0, 0.745 * s, 0.016 * s),
            radii: Vec3::new(0.091 * s, 0.066 * s, 0.091 * s),
            lat: 7,
            lon: 12,
            up_bias: 0.0,
        },
    );
}
