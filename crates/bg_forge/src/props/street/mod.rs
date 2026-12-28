//! Street-level life props: parked Berlin sedans, waterfront timber quay piers, and fountains.

use std::f64::consts::TAU;

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{BuiltMesh, ForgeBuilder, FrustumSpec, PlanRect},
    ids::MaterialSlot,
};

/// Builds `parked_car`: sculpted stylized European sedan (`~0.82 x 1.62 x 0.65 m`, `~1,000` tris).
#[must_use]
pub fn build_parked_car() -> BuiltMesh {
    let mut b = ForgeBuilder::new("parked_car");
    b.chamfered_slab(
        MaterialSlot::MetalIron,
        PlanRect::centered(0.35, 0.72),
        0.08,
        0.16,
        0.08,
    );
    b.chamfered_slab(
        MaterialSlot::MetalIron,
        PlanRect::centered(0.39, 0.79),
        0.14,
        0.20,
        0.10,
    );
    b.chamfered_slab(
        MaterialSlot::ClothCoat,
        PlanRect::centered(0.39, 0.78),
        0.19,
        0.34,
        0.11,
    );
    b.rect_frustum(
        MaterialSlot::ClothCoat,
        PlanRect::at(0.0, 0.0, 0.39, 0.77),
        PlanRect::at(0.0, 0.02, 0.36, 0.73),
        0.33,
        0.39,
    );
    b.rect_frustum(
        MaterialSlot::ClothCoat,
        PlanRect::at(0.0, -0.50, 0.36, 0.26),
        PlanRect::at(0.0, -0.44, 0.32, 0.20),
        0.34,
        0.41,
    );
    b.rect_frustum(
        MaterialSlot::ClothCoat,
        PlanRect::at(0.0, 0.56, 0.36, 0.20),
        PlanRect::at(0.0, 0.52, 0.32, 0.16),
        0.34,
        0.41,
    );
    add_car_greenhouse_and_trim(&mut b);
    for wx in [-0.36_f64, 0.36] {
        for wz in [-0.48_f64, 0.48] {
            b.wheel_x(Vec3::new(wx, 0.125, wz), 0.125, 0.048, 14);
            b.chamfered_slab(
                MaterialSlot::MetalIron,
                PlanRect::at(wx * 1.04, wz, 0.042, 0.155),
                0.15,
                0.28,
                0.04,
            );
            b.chamfered_slab(
                MaterialSlot::ClothCoat,
                PlanRect::at(wx * 1.05, wz, 0.036, 0.165),
                0.25,
                0.31,
                0.04,
            );
        }
    }
    b.finish(0.4, 0.58)
}

fn add_car_greenhouse_and_trim(b: &mut ForgeBuilder) {
    let cab_bot = PlanRect::at(0.0, 0.06, 0.34, 0.44);
    let cab_top = PlanRect::at(0.0, 0.08, 0.26, 0.27);
    b.rect_frustum(MaterialSlot::WindowDark, cab_bot, cab_top, 0.38, 0.61);
    b.chamfered_slab(
        MaterialSlot::ClothCoat,
        cab_top.expand(-0.005, 0.0),
        0.60,
        0.645,
        0.06,
    );
    for sx in [-1.0_f64, 1.0] {
        b.tube(
            MaterialSlot::ClothCoat,
            &[
                Vec3::new(sx * 0.32, 0.39, -0.34),
                Vec3::new(sx * 0.25, 0.61, -0.17),
            ],
            0.022,
            5,
        );
        b.tube(
            MaterialSlot::ClothCoat,
            &[
                Vec3::new(sx * 0.32, 0.39, 0.08),
                Vec3::new(sx * 0.25, 0.61, 0.08),
            ],
            0.024,
            5,
        );
        b.tube(
            MaterialSlot::ClothCoat,
            &[
                Vec3::new(sx * 0.32, 0.39, 0.46),
                Vec3::new(sx * 0.25, 0.61, 0.32),
            ],
            0.028,
            5,
        );
        b.chamfered_slab(
            MaterialSlot::ClothCoat,
            PlanRect::at(sx * 0.38, -0.22, 0.045, 0.032),
            0.39,
            0.44,
            0.015,
        );
    }
    b.chamfered_slab(
        MaterialSlot::MetalSteel,
        PlanRect::at(0.0, -0.825, 0.34, 0.028),
        0.14,
        0.21,
        0.02,
    );
    b.chamfered_slab(
        MaterialSlot::MetalSteel,
        PlanRect::at(0.0, 0.825, 0.34, 0.028),
        0.14,
        0.21,
        0.02,
    );
    b.rect_box(
        MaterialSlot::MetalIron,
        PlanRect::at(0.0, -0.78, 0.16, 0.02),
        0.24,
        0.31,
    );
    b.rect_box(
        MaterialSlot::MetalSteel,
        PlanRect::at(0.0, -0.814, 0.14, 0.012),
        0.270,
        0.290,
    );
    b.rect_box(
        MaterialSlot::TrimCream,
        PlanRect::at(0.0, -0.86, 0.08, 0.012),
        0.17,
        0.21,
    );
    b.rect_box(
        MaterialSlot::TrimCream,
        PlanRect::at(0.0, 0.86, 0.08, 0.012),
        0.17,
        0.21,
    );
    for lx in [-0.24, 0.24] {
        b.rect_box(
            MaterialSlot::WindowLit,
            PlanRect::at(lx, -0.78, 0.075, 0.022),
            0.25,
            0.31,
        );
        b.rect_box(
            MaterialSlot::AwningRed,
            PlanRect::at(lx, 0.78, 0.082, 0.022),
            0.26,
            0.31,
        );
    }
}

/// Builds `quay_pier`: waterfront timber dock with driven pilings, steps, and tiny moored boat.
///
/// Spawn at [`crate::ids::QUAY_PIER_EMBED_Y_M`] (`-2.6 m`) so pilings rest on the riverbed, the
/// boat floats at `WATER_Y_M = -0.85`, and the quay landing steps meet `GROUND_Y_M = 0.0`.
#[must_use]
pub fn build_quay_pier() -> BuiltMesh {
    let mut b = ForgeBuilder::new("quay_pier");
    let deck_y = 2.26;

    // Solid dark-timber sub-deck fascia and stone abutment anchoring the pier into the brick quay.
    b.rect_box(
        MaterialSlot::WoodBark,
        PlanRect::at(-0.44, 0.0, 0.92, 1.38),
        deck_y - 0.14,
        deck_y - 0.03,
    );
    b.rect_box(
        MaterialSlot::StonePlinth,
        PlanRect::at(-1.48, 0.0, 0.16, 0.58),
        0.0,
        deck_y + 0.28,
    );
    for px in [-1.24, -0.44, 0.36] {
        for pz in [-1.28_f64, -0.42, 0.44, 1.24] {
            if px > 0.0 && pz.abs() < 0.9 {
                continue;
            }
            b.cylinder(
                MaterialSlot::WoodBark,
                FrustumSpec {
                    cx: px,
                    cz: pz,
                    y0: 0.0,
                    y1: deck_y + 0.46,
                    r_bot: 0.09,
                    r_top: 0.075,
                    segs: 7,
                    yaw_offset: 0.0,
                },
            );
        }
    }

    for px in [-1.24, -0.44, 0.36] {
        b.rect_box(
            MaterialSlot::WoodBark,
            PlanRect::at(px, 0.0, 0.06, 1.38),
            deck_y - 0.10,
            deck_y,
        );
    }
    for k in 0..14_u32 {
        let pz = (f64::from(k) + 0.5).mul_add(2.72 / 14.0, -1.36);
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(-0.44, pz, 0.92, 0.082),
            deck_y,
            deck_y + 0.07,
        );
    }
    for pz in [-1.18, 1.18] {
        b.cylinder(
            MaterialSlot::MetalIron,
            FrustumSpec {
                cx: 0.36,
                cz: pz,
                y0: deck_y + 0.07,
                y1: deck_y + 0.28,
                r_bot: 0.065,
                r_top: 0.085,
                segs: 7,
                yaw_offset: 0.0,
            },
        );
    }
    for step in 0..3_u32 {
        let sx = f64::from(step).mul_add(-0.16, -1.16);
        let sy = f64::from(step).mul_add(0.11, deck_y + 0.07);
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(sx, 0.0, 0.14, 0.46),
            sy,
            sy + 0.07,
        );
    }
    add_moored_rowboat(&mut b, 0.80, 0.05, 1.72);
    for (pier_z, boat_z) in [(-1.18_f64, -0.82_f64), (1.18, 0.90)] {
        b.tube(
            MaterialSlot::TrimCream,
            &[
                Vec3::new(0.36, deck_y + 0.24, pier_z),
                Vec3::new(0.60, 2.06, f64::midpoint(pier_z, boat_z)),
                Vec3::new(0.80, 2.00, boat_z),
            ],
            0.018,
            4,
        );
    }
    b.finish(1.0, 0.58)
}

fn add_moored_rowboat(b: &mut ForgeBuilder, cx: f64, cz: f64, y_water: f64) {
    let bot = PlanRect::at(cx, cz, 0.24, 0.72);
    let top = PlanRect::at(cx, cz, 0.38, 0.94);
    b.rect_frustum(MaterialSlot::WoodOak, bot, top, y_water, y_water + 0.28);
    b.rect_box(
        MaterialSlot::WoodBark,
        PlanRect::at(cx, cz, 0.26, 0.76),
        y_water + 0.28,
        y_water + 0.315,
    );
    b.parapet(
        MaterialSlot::TrimCream,
        MaterialSlot::AwningRed,
        top,
        y_water + 0.28,
        0.06,
    );
    for bz in [-0.36, 0.06, 0.46] {
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(cx, cz + bz, 0.26, 0.09),
            y_water + 0.315,
            y_water + 0.355,
        );
    }
}

/// Builds `park_fountain`: circular limestone Berlin plaza fountain with tiered bowls & water jets.
#[must_use]
pub fn build_park_fountain() -> BuiltMesh {
    let mut b = ForgeBuilder::new("park_fountain");
    b.cylinder(
        MaterialSlot::StonePlinth,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.0,
            y1: 0.14,
            r_bot: 1.28,
            r_top: 1.24,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::PlasterLimestone,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.14,
            y1: 0.26,
            r_bot: 1.12,
            r_top: 1.10,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::PlasterLimestone,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.26,
            y1: 0.60,
            r_bot: 1.04,
            r_top: 1.08,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::TrimCream,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.56,
            y1: 0.66,
            r_bot: 1.12,
            r_top: 1.12,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::WaterBasin,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.66,
            y1: 0.695,
            r_bot: 0.94,
            r_top: 0.94,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    add_fountain_tiers(&mut b);
    b.finish(0.7, 0.56)
}

fn add_fountain_tiers(b: &mut ForgeBuilder) {
    b.cylinder(
        MaterialSlot::PlasterLimestone,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.60,
            y1: 1.12,
            r_bot: 0.24,
            r_top: 0.16,
            segs: 12,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::TrimCream,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 1.08,
            y1: 1.24,
            r_bot: 0.22,
            r_top: 0.56,
            segs: 12,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::WaterBasin,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 1.24,
            y1: 1.275,
            r_bot: 0.48,
            r_top: 0.48,
            segs: 12,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::PlasterLimestone,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 1.275,
            y1: 1.58,
            r_bot: 0.12,
            r_top: 0.08,
            segs: 10,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::TrimCream,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 1.54,
            y1: 1.66,
            r_bot: 0.10,
            r_top: 0.30,
            segs: 10,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalBrass,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 1.66,
            y1: 1.88,
            r_bot: 0.06,
            r_top: 0.02,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    for i in 0..6_u32 {
        let a = TAU * f64::from(i) / 6.0;
        let ca = a.cos();
        let sa = a.sin();
        b.tube(
            MaterialSlot::TrimCream,
            &[
                Vec3::new(0.08 * ca, 1.82, 0.08 * sa),
                Vec3::new(0.28 * ca, 1.94, 0.28 * sa),
                Vec3::new(0.56 * ca, 1.48, 0.56 * sa),
                Vec3::new(0.72 * ca, 0.68, 0.72 * sa),
            ],
            0.014,
            4,
        );
    }
}
