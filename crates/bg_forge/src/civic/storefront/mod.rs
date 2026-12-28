//! Ground-floor sidewalk and storefront craft for `Spaeti` and `MatchaBistro`.

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{FacadePlane, ForgeBuilder, FrustumSpec, PlanRect},
    ids::MaterialSlot,
};

/// Appends timber counter ledge, glowing interior display shelves with bottles, and awning arms.
pub fn add_spaeti_display_face(b: &mut ForgeBuilder, face: FacadePlane, is_front: bool) {
    let hw = (face.half_w - 0.14).max(0.4);
    b.facade_box(
        MaterialSlot::WoodOak,
        face,
        Vec3::new(0.0, 0.44, 0.08),
        Vec3::new(hw, 0.036, 0.09),
    );
    for sgn in [-1.0_f64, 1.0_f64] {
        b.facade_box(
            MaterialSlot::MetalIron,
            face,
            Vec3::new(sgn * (hw - 0.08), 1.24, 0.18),
            Vec3::new(0.016, 0.016, 0.19),
        );
    }
    if !is_front {
        return;
    }
    b.facade_box(
        MaterialSlot::WindowLit,
        face,
        Vec3::new(0.0, 0.88, -0.048),
        Vec3::new(hw - 0.06, 0.36, 0.012),
    );
    let palette = [
        MaterialSlot::AwningRed,
        MaterialSlot::BannerAmber,
        MaterialSlot::BannerTeal,
        MaterialSlot::FoliageLight,
        MaterialSlot::TrimCream,
    ];
    for (ri, sy) in [0.64_f64, 0.90, 1.12].into_iter().enumerate() {
        b.facade_box(
            MaterialSlot::WoodOak,
            face,
            Vec3::new(0.0, sy, -0.015),
            Vec3::new(hw - 0.10, 0.016, 0.038),
        );
        for k in 0..8_u32 {
            let t = (f64::from(k) + 0.5) / 8.0;
            let u = t.mul_add((hw - 0.18) * 2.0, -(hw - 0.18));
            let mat = palette[(ri * 3 + usize::try_from(k).unwrap_or(0)) % palette.len()];
            b.facade_box(
                mat,
                face,
                Vec3::new(u, sy + 0.068, -0.010),
                Vec3::new(0.032, 0.052, 0.024),
            );
        }
    }
}

/// Appends wooden sidewalk drink/fruit crates and a blank A-frame chalkboard easel.
pub fn add_spaeti_sidewalk_props(b: &mut ForgeBuilder, y0: f64) {
    add_wooden_crate(b, -0.96, 1.24, y0, MaterialSlot::BannerAmber);
    add_wooden_crate(b, -0.52, 1.24, y0, MaterialSlot::FoliageLight);
    add_wooden_crate(b, 1.28, -0.78, y0, MaterialSlot::AwningRed);
    add_chalkboard_easel(b, 1.32, 1.32, y0, 0.42);
    add_chalkboard_easel(b, -1.26, -0.88, y0, -0.25);
}

fn add_wooden_crate(b: &mut ForgeBuilder, cx: f64, cz: f64, y0: f64, contents: MaterialSlot) {
    let r = PlanRect::at(cx, cz, 0.17, 0.14);
    b.rect_box(MaterialSlot::WoodOak, r, y0, y0 + 0.04);
    b.parapet(
        MaterialSlot::WoodOak,
        MaterialSlot::WoodBark,
        r,
        y0 + 0.04,
        0.18,
    );
    b.rect_box(contents, r.expand(-0.04, -0.04), y0 + 0.14, y0 + 0.30);
    for sx in [-0.07, 0.0, 0.07] {
        b.rect_box(
            MaterialSlot::TrimCream,
            PlanRect::at(cx + sx, cz, 0.022, 0.022),
            y0 + 0.30,
            y0 + 0.35,
        );
    }
}

/// Appends a tiny wooden A-frame sidewalk chalkboard easel (no text).
pub fn add_chalkboard_easel(b: &mut ForgeBuilder, cx: f64, cz: f64, y0: f64, yaw: f64) {
    for sx in [-0.11_f64, 0.11] {
        let off_x = sx * yaw.cos();
        let off_z = -sx * yaw.sin();
        b.tube(
            MaterialSlot::WoodOak,
            &[
                Vec3::new(
                    cx + off_x - 0.06 * yaw.sin(),
                    y0,
                    cz + off_z - 0.06 * yaw.cos(),
                ),
                Vec3::new(cx + off_x, y0 + 0.46, cz + off_z),
                Vec3::new(
                    cx + off_x + 0.06 * yaw.sin(),
                    y0,
                    cz + off_z + 0.06 * yaw.cos(),
                ),
            ],
            0.014,
            4,
        );
    }
    b.yaw_box(
        MaterialSlot::MetalIron,
        Vec3::new(cx, y0 + 0.28, cz),
        Vec3::new(0.105, 0.14, 0.026),
        yaw,
    );
}

/// Appends a tiny iron café bistro table with two curved-back chairs, counter ledge, and easel.
pub fn add_matcha_sidewalk_craft(b: &mut ForgeBuilder, body: PlanRect, y0: f64) {
    for face in crate::builder::rect_facades(body) {
        let hw = (face.half_w - 0.18).max(0.4);
        b.facade_box(
            MaterialSlot::WoodOak,
            face,
            Vec3::new(0.0, 0.36, 0.08),
            Vec3::new(hw, 0.032, 0.08),
        );
        for u in [-0.46_f64, 0.46] {
            if u.abs() < hw - 0.12 {
                b.facade_box(
                    MaterialSlot::FoliageLeaf,
                    face,
                    Vec3::new(u, 0.44, 0.08),
                    Vec3::new(0.06, 0.05, 0.05),
                );
            }
        }
    }
    add_bistro_table_set(b, 0.96, 1.44, y0);
    add_chalkboard_easel(b, 1.44, 0.92, y0, -0.35);
    add_wooden_crate(b, -1.46, 1.38, y0, MaterialSlot::FoliageLight);
}

fn add_bistro_table_set(b: &mut ForgeBuilder, cx: f64, cz: f64, y0: f64) {
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx,
            cz,
            y0,
            y1: y0 + 0.44,
            r_bot: 0.020,
            r_top: 0.016,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx,
            cz,
            y0,
            y1: y0 + 0.03,
            r_bot: 0.12,
            r_top: 0.08,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::TrimCream,
        FrustumSpec {
            cx,
            cz,
            y0: y0 + 0.43,
            y1: y0 + 0.46,
            r_bot: 0.21,
            r_top: 0.21,
            segs: 10,
            yaw_offset: 0.0,
        },
    );
    for sgn in [-1.0_f64, 1.0_f64] {
        let chx = cx + sgn * 0.29;
        b.cylinder(
            MaterialSlot::MetalIron,
            FrustumSpec {
                cx: chx,
                cz,
                y0,
                y1: y0 + 0.26,
                r_bot: 0.018,
                r_top: 0.014,
                segs: 6,
                yaw_offset: 0.0,
            },
        );
        b.cylinder(
            MaterialSlot::WoodOak,
            FrustumSpec {
                cx: chx,
                cz,
                y0: y0 + 0.25,
                y1: y0 + 0.28,
                r_bot: 0.095,
                r_top: 0.095,
                segs: 8,
                yaw_offset: 0.0,
            },
        );
        b.rect_box(
            MaterialSlot::MetalIron,
            PlanRect::at(chx + sgn * 0.08, cz, 0.014, 0.085),
            y0 + 0.27,
            y0 + 0.49,
        );
    }
}
