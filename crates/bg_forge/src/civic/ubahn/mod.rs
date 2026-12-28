//! Iconic `1x1` Berlin *U-Bahn* street entrance pavilion (`ubahn_station`).

use std::f64::consts::FRAC_PI_8;

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{BuiltMesh, ForgeBuilder, FrustumSpec, PlanRect},
    ids::MaterialSlot,
};

const APRON_TOP_Y: f64 = 0.04;
const WELL_TOP_Y: f64 = 0.072;
const TERRACE_MID_Y: f64 = 0.22;
const TERRACE_TOP_Y: f64 = 0.34;
const CURB_TOP_Y: f64 = 0.64;
const COPING_TOP_Y: f64 = 0.71;

const PIT_X0: f64 = -0.88;
const PIT_X1: f64 = 0.52;
const PIT_CX: f64 = -0.18;
const PIT_Z0: f64 = -1.02;
const PIT_Z1: f64 = 1.22;

const CANOPY_Z0: f64 = -0.34;
const CANOPY_Z1: f64 = 1.46;
const CANOPY_EAVE_FRONT: f64 = 2.14;
const CANOPY_EAVE_BACK: f64 = 1.62;
const CANOPY_RISE: f64 = 0.40;
const CANOPY_HW: f64 = 1.00;

/// Builds `ubahn_station`: iconic `3.75 x 3.75 m` Berlin *U-Bahn* entrance flush on `y = 0.0`.
///
/// Open stair mouth faces `-Z` (toward the adjacent road). Includes a dressed-stone/limestone
/// plinth border, descending granite stairwell over a dark `WindowDark` shadow well, warm glowing
/// recessed stairwell lamp strips, dark-iron perimeter balustrade, forward-rising arched
/// smoked-glass & iron entrance canopy, and a tall slender cobalt-blue-and-white `U` transit pylon.
#[must_use]
pub fn build_ubahn_station() -> BuiltMesh {
    let mut b = ForgeBuilder::new("ubahn_station");
    add_terrace_and_plinth(&mut b);
    add_descending_stairwell(&mut b);
    add_stairwell_lamps(&mut b);
    add_iron_balustrade(&mut b);
    add_arched_glass_canopy(&mut b);
    add_transit_pylon(&mut b, 1.24, -0.96);
    add_info_totem(&mut b, 1.24, 0.72);
    b.finish_mesh(1.0, 0.54)
}

fn canopy_eave_y(z: f64) -> f64 {
    let t = (z - CANOPY_Z0) / (CANOPY_Z1 - CANOPY_Z0);
    (CANOPY_EAVE_BACK - CANOPY_EAVE_FRONT).mul_add(t, CANOPY_EAVE_FRONT)
}

fn canopy_arch_point(u: f64, z: f64, y_offset: f64) -> Vec3 {
    let x = u.mul_add(CANOPY_HW, PIT_CX);
    let y = CANOPY_RISE.mul_add(1.0 - u * u, canopy_eave_y(z)) + y_offset;
    Vec3::new(x, y, z)
}

fn rect_span(x0: f64, x1: f64, z0: f64, z1: f64) -> PlanRect {
    PlanRect::at(
        f64::midpoint(x0, x1),
        f64::midpoint(z0, z1),
        0.5 * (x1 - x0),
        0.5 * (z1 - z0),
    )
}

fn add_terrace_and_plinth(b: &mut ForgeBuilder) {
    // Full grounded stone base slab resting flush on y = 0.0 (below stairwell shadow well).
    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        PlanRect::centered(1.78, 1.78),
        0.0,
        APRON_TOP_Y,
        0.10,
    );

    // Two wide front (-Z) approach steps climbing smoothly from the apron to the terrace deck.
    b.rect_box(
        MaterialSlot::StonePlinth,
        rect_span(-1.66, 1.66, -1.70, -1.55),
        APRON_TOP_Y,
        0.14,
    );
    b.rect_box(
        MaterialSlot::StonePlinth,
        rect_span(-1.66, 1.66, -1.55, -1.40),
        APRON_TOP_Y,
        0.24,
    );

    // Strictly disjoint terrace slabs framing the recessed stairwell pit and tactile strip.
    let slabs = [
        rect_span(-1.66, PIT_X0, -1.40, 1.66),
        rect_span(PIT_X1, 1.66, -1.40, 1.66),
        rect_span(PIT_X0, PIT_X1, PIT_Z1, 1.66),
        rect_span(PIT_X0, PIT_X1, -1.40, -1.11),
        rect_span(PIT_X0, PIT_X1, -1.04, PIT_Z0),
    ];
    for slab in slabs {
        b.rect_box(MaterialSlot::StonePlinth, slab, APRON_TOP_Y, TERRACE_MID_Y);
        b.rect_box(
            MaterialSlot::PlasterLimestone,
            slab,
            TERRACE_MID_Y,
            TERRACE_TOP_Y,
        );
    }

    // Disjoint tactile Berlin yellow warning strip right before the descending entrance steps.
    b.rect_box(
        MaterialSlot::StonePlinth,
        rect_span(PIT_X0, PIT_X1, -1.11, -1.04),
        APRON_TOP_Y,
        TERRACE_MID_Y,
    );
    b.rect_box(
        MaterialSlot::TramYellow,
        rect_span(PIT_X0, PIT_X1, -1.11, -1.04),
        TERRACE_MID_Y,
        TERRACE_TOP_Y + 0.012,
    );

    // Four sturdy dressed-stone corner piers anchoring the parapet curb (disjoint from walls).
    let pier_coords = [
        (-1.01_f64, -1.08_f64),
        (0.65, -1.08),
        (-1.01, 1.35),
        (0.65, 1.35),
    ];
    for (px, pz) in pier_coords {
        let pier = PlanRect::at(px, pz, 0.14, 0.14);
        b.rect_box(MaterialSlot::StonePlinth, pier, TERRACE_TOP_Y, 0.44);
        b.rect_box(MaterialSlot::PlasterLimestone, pier, 0.44, 0.69);
        b.chamfered_slab(
            MaterialSlot::TrimCream,
            pier.expand(0.025, 0.025),
            0.69,
            0.76,
            0.03,
        );
    }

    // Three disjoint parapet curb walls spanning strictly between the corner piers.
    let curbs = [
        (rect_span(-1.14, PIT_X0, -0.94, 1.21), 0.018, 0.0),
        (rect_span(PIT_X1, 0.78, -0.94, 1.21), 0.018, 0.0),
        (rect_span(-0.87, 0.51, PIT_Z1, 1.48), 0.0, 0.018),
    ];
    for (curb, ox, oz) in curbs {
        b.rect_box(MaterialSlot::StonePlinth, curb, TERRACE_TOP_Y, 0.44);
        b.rect_box(MaterialSlot::PlasterLimestone, curb, 0.44, CURB_TOP_Y);
        b.rect_box(
            MaterialSlot::TrimCream,
            curb.expand(ox, oz),
            CURB_TOP_Y,
            COPING_TOP_Y,
        );
    }

    // Crisp glazed cream interior stairwell tile wainscoting along left/right cheeks.
    for (x0, x1) in [(PIT_X0, PIT_X0 + 0.018), (PIT_X1 - 0.018, PIT_X1)] {
        b.rect_box(
            MaterialSlot::PlasterCream,
            rect_span(x0, x1, -0.92, 1.14),
            0.34,
            0.525,
        );
    }
}

fn add_descending_stairwell(b: &mut ForgeBuilder) {
    // Seven descending granite steps with disjoint cream tactile nosing bars (zero overlap).
    let steps: u32 = 7;
    let tread_d = 0.23;
    for k in 0..steps {
        let z0 = f64::from(k).mul_add(tread_d, PIT_Z0);
        let z_nose = z0 + tread_d - 0.028;
        let z1 = z0 + tread_d;
        let y_top = f64::from(k).mul_add(-0.034, 0.312);
        b.rect_box(
            MaterialSlot::StonePlinth,
            rect_span(PIT_X0 + 0.02, PIT_X1 - 0.02, z0, z_nose),
            APRON_TOP_Y,
            y_top,
        );
        b.rect_box(
            MaterialSlot::TrimCream,
            rect_span(PIT_X0 + 0.02, PIT_X1 - 0.02, z_nose, z1),
            APRON_TOP_Y,
            y_top + 0.010,
        );
    }

    // Deep dark recessed shadow well strictly between last step and portal jambs (zero Z-fight).
    let well_z0 = f64::from(steps).mul_add(tread_d, PIT_Z0);
    b.rect_box(
        MaterialSlot::WindowDark,
        rect_span(PIT_X0 + 0.005, PIT_X1 - 0.005, well_z0, PIT_Z1 - 0.08),
        APRON_TOP_Y,
        WELL_TOP_Y,
    );

    // Dark recessed underground tunnel portal wall at the back of the stairwell.
    b.rect_box(
        MaterialSlot::WindowDark,
        rect_span(PIT_X0 + 0.08, PIT_X1 - 0.08, PIT_Z1 - 0.05, PIT_Z1),
        WELL_TOP_Y,
        1.14,
    );
    for (x0, x1) in [
        (PIT_X0 + 0.005, PIT_X0 + 0.08),
        (PIT_X1 - 0.08, PIT_X1 - 0.005),
    ] {
        b.rect_box(
            MaterialSlot::StonePlinth,
            rect_span(x0, x1, PIT_Z1 - 0.08, PIT_Z1),
            WELL_TOP_Y,
            1.26,
        );
    }
    b.rect_box(
        MaterialSlot::StonePlinth,
        rect_span(PIT_X0 + 0.005, PIT_X1 - 0.005, PIT_Z1 - 0.08, PIT_Z1),
        1.14,
        1.26,
    );

    // Slender central brushed-steel dividing handrail sloping down the stairs.
    b.tube(
        MaterialSlot::MetalSteel,
        &[
            Vec3::new(PIT_CX, 0.72, -0.94),
            Vec3::new(PIT_CX, 0.50, well_z0 - 0.08),
        ],
        0.018,
        6,
    );
    for (sz, y0, y1) in [(-0.88_f64, 0.31, 0.70), (0.36, 0.13, 0.52)] {
        b.cylinder(
            MaterialSlot::MetalSteel,
            FrustumSpec {
                cx: PIT_CX,
                cz: sz,
                y0,
                y1,
                r_bot: 0.016,
                r_top: 0.014,
                segs: 6,
                yaw_offset: 0.0,
            },
        );
    }
}

fn add_stairwell_lamps(b: &mut ForgeBuilder) {
    // Twin warm glowing recessed interior stairwell lamp strips under the stone coping.
    for (x0, x1) in [(PIT_X0, PIT_X0 + 0.022), (PIT_X1 - 0.022, PIT_X1)] {
        b.rect_box(
            MaterialSlot::MetalIron,
            rect_span(x0, x1, -0.90, 1.12),
            0.610,
            0.640,
        );
        b.rect_box(
            MaterialSlot::WindowLit,
            rect_span(x0, x1, -0.88, 1.10),
            0.555,
            0.610,
        );
        b.rect_box(
            MaterialSlot::MetalIron,
            rect_span(x0, x1, -0.90, 1.12),
            0.525,
            0.555,
        );
    }

    // Glowing overhead transom light strip above the dark underground tunnel portal.
    b.rect_box(
        MaterialSlot::WindowLit,
        rect_span(PIT_X0 + 0.12, PIT_X1 - 0.12, PIT_Z1 - 0.105, PIT_Z1 - 0.08),
        1.155,
        1.245,
    );

    // Warm soffit light tube suspended beneath the sloped arched canopy ridge.
    let p_front = canopy_arch_point(0.0, CANOPY_Z0 + 0.14, -0.055);
    let p_back = canopy_arch_point(0.0, CANOPY_Z1 - 0.18, -0.055);
    b.tube(MaterialSlot::WindowLit, &[p_front, p_back], 0.028, 6);
}

fn add_iron_balustrade(b: &mut ForgeBuilder) {
    let rail_bot = 0.79;
    let rail_mid = 1.10;
    let rail_top = 1.24;

    // Four slender corner finial posts seated on the stone corner piers.
    for (px, pz) in [
        (-1.01_f64, -1.08_f64),
        (0.65, -1.08),
        (-1.01, 1.35),
        (0.65, 1.35),
    ] {
        b.rect_box(
            MaterialSlot::MetalIron,
            PlanRect::at(px, pz, 0.032, 0.032),
            0.76,
            1.30,
        );
    }

    // Side balustrades (-X and +X).
    for rx in [-1.01_f64, 0.65] {
        for (ry, hh, hx) in [
            (rail_bot, 0.016, 0.018),
            (rail_mid, 0.015, 0.018),
            (rail_top, 0.022, 0.030),
        ] {
            b.rect_box(
                MaterialSlot::MetalIron,
                PlanRect::at(rx, 0.135, hx, 1.20),
                ry - hh,
                ry + hh,
            );
        }
        let posts: u32 = 11;
        for i in 0..posts {
            let t = (f64::from(i) + 0.5) / f64::from(posts);
            let pz = t.mul_add(2.26, -0.99);
            b.rect_box(
                MaterialSlot::MetalIron,
                PlanRect::at(rx, pz, 0.012, 0.012),
                COPING_TOP_Y,
                rail_top - 0.01,
            );
        }
    }

    // Rear balustrade (+Z).
    let rz = 1.35;
    for (ry, hh, hz) in [
        (rail_bot, 0.016, 0.018),
        (rail_mid, 0.015, 0.018),
        (rail_top, 0.022, 0.030),
    ] {
        b.rect_box(
            MaterialSlot::MetalIron,
            PlanRect::at(PIT_CX, rz, 0.82, hz),
            ry - hh,
            ry + hh,
        );
    }
    let back_posts: u32 = 7;
    for i in 0..back_posts {
        let t = (f64::from(i) + 0.5) / f64::from(back_posts);
        let px = t.mul_add(1.48, -0.92);
        b.rect_box(
            MaterialSlot::MetalIron,
            PlanRect::at(px, rz, 0.012, 0.012),
            COPING_TOP_Y,
            rail_top - 0.01,
        );
    }
}

fn add_arched_glass_canopy(b: &mut ForgeBuilder) {
    // Six dark-iron structural columns supporting the forward-rising canopy (front steps stay open).
    let col_zs = [-0.18_f64, 0.58, 1.34];
    for &cz in &col_zs {
        let y_top = canopy_eave_y(cz) + 0.04;
        for cx in [-1.01_f64, 0.65] {
            b.cylinder(
                MaterialSlot::MetalIron,
                FrustumSpec {
                    cx,
                    cz,
                    y0: COPING_TOP_Y,
                    y1: y_top,
                    r_bot: 0.044,
                    r_top: 0.038,
                    segs: 8,
                    yaw_offset: 0.0,
                },
            );
        }
    }

    // Rear bay smoked-glass wind-screen panels (front bay left open for bright airy sightlines).
    add_side_windscreen(b, -1.01, 0.58, 1.34);
    add_side_windscreen(b, 0.65, 0.58, 1.34);
    b.rect_box(
        MaterialSlot::GlassCrown,
        rect_span(-0.97, 0.61, 1.335, 1.365),
        1.26,
        canopy_eave_y(1.34) - 0.02,
    );

    // Six segmented solid smoked-glass vault panes (slightly inset from mullion seams).
    let vault_segs: u32 = 6;
    for i in 0..vault_segs {
        let u0 = (f64::from(i) / f64::from(vault_segs)).mul_add(2.0, -1.0) + 0.012;
        let u1 = (f64::from(i + 1) / f64::from(vault_segs)).mul_add(2.0, -1.0) - 0.012;
        add_sloped_arch_pane(b, u0, u1, CANOPY_Z0 + 0.02, CANOPY_Z1 - 0.02, 0.026);
    }

    // Seven longitudinal dark-iron purlin mullions and heavier eave gutter beams.
    for i in 0..=vault_segs {
        let u = (f64::from(i) / f64::from(vault_segs)).mul_add(2.0, -1.0);
        let radius = if i == 0 || i == vault_segs {
            0.034
        } else {
            0.020
        };
        let p0 = canopy_arch_point(u, CANOPY_Z0, 0.0);
        let p1 = canopy_arch_point(u, CANOPY_Z1, 0.0);
        b.tube(MaterialSlot::MetalIron, &[p0, p1], radius, 6);
    }

    // Four curved dark-iron transverse arch ribs framing the vault bays.
    let rib_pts: u32 = 10;
    for rz in [CANOPY_Z0, 0.18, 0.82, CANOPY_Z1] {
        let mut pts = Vec::with_capacity(usize::try_from(rib_pts + 1).unwrap_or(11));
        for k in 0..=rib_pts {
            let u = (f64::from(k) / f64::from(rib_pts)).mul_add(2.0, -1.0);
            pts.push(canopy_arch_point(u, rz, 0.008));
        }
        b.tube(MaterialSlot::MetalIron, &pts, 0.030, 6);
    }

    // Slender architectural front and rear horizontal tension tie rods.
    for rz in [-0.18_f64, 1.34] {
        let ty = canopy_eave_y(rz) + 0.02;
        b.tube(
            MaterialSlot::MetalIron,
            &[Vec3::new(-1.01, ty, rz), Vec3::new(0.65, ty, rz)],
            0.016,
            5,
        );
    }
}

fn add_side_windscreen(b: &mut ForgeBuilder, x: f64, z0: f64, z1: f64) {
    let ht = 0.014;
    let y_bot = 1.26;
    let yt0 = canopy_eave_y(z0) - 0.03;
    let yt1 = canopy_eave_y(z1) - 0.03;
    let left = vec![
        Vec3::new(x - ht, y_bot, z0 + 0.04),
        Vec3::new(x - ht, y_bot, z1 - 0.04),
        Vec3::new(x - ht, yt1, z1 - 0.04),
        Vec3::new(x - ht, yt0, z0 + 0.04),
    ];
    let right = vec![
        Vec3::new(x + ht, y_bot, z0 + 0.04),
        Vec3::new(x + ht, y_bot, z1 - 0.04),
        Vec3::new(x + ht, yt1, z1 - 0.04),
        Vec3::new(x + ht, yt0, z0 + 0.04),
    ];
    b.prism_loft(MaterialSlot::GlassCrown, &[left, right], true, true);
}

fn add_sloped_arch_pane(b: &mut ForgeBuilder, u0: f64, u1: f64, z0: f64, z1: f64, thick: f64) {
    let ht = thick * 0.5;
    let ring = |z: f64| -> Vec<Vec3> {
        let n0 = arch_normal_xy(u0);
        let n1 = arch_normal_xy(u1);
        let c0 = canopy_arch_point(u0, z, 0.0);
        let c1 = canopy_arch_point(u1, z, 0.0);
        vec![
            c0.plus(n0.scale(ht)),
            c1.plus(n1.scale(ht)),
            c1.minus(n1.scale(ht)),
            c0.minus(n0.scale(ht)),
        ]
    };
    b.prism_loft(MaterialSlot::GlassCrown, &[ring(z0), ring(z1)], true, true);
}

fn arch_normal_xy(u: f64) -> Vec3 {
    Vec3::new(2.0 * CANOPY_RISE * u, CANOPY_HW, 0.0).normalize_or_up()
}

fn add_transit_pylon(b: &mut ForgeBuilder, px: f64, pz: f64) {
    // Stepped stone collar and flanged dark-iron pedestal on the east terrace.
    b.cylinder(
        MaterialSlot::StonePlinth,
        FrustumSpec {
            cx: px,
            cz: pz,
            y0: TERRACE_TOP_Y,
            y1: 0.44,
            r_bot: 0.17,
            r_top: 0.14,
            segs: 8,
            yaw_offset: FRAC_PI_8,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: px,
            cz: pz,
            y0: 0.44,
            y1: 0.62,
            r_bot: 0.12,
            r_top: 0.082,
            segs: 10,
            yaw_offset: 0.0,
        },
    );
    // Tall slender mast shaft.
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: px,
            cz: pz,
            y0: 0.60,
            y1: 3.56,
            r_bot: 0.062,
            r_top: 0.048,
            segs: 10,
            yaw_offset: 0.0,
        },
    );
    // Subtle steel accent collar ring just beneath the lightbox.
    b.cylinder(
        MaterialSlot::MetalSteel,
        FrustumSpec {
            cx: px,
            cz: pz,
            y0: 3.42,
            y1: 3.48,
            r_bot: 0.064,
            r_top: 0.064,
            segs: 10,
            yaw_offset: 0.0,
        },
    );

    // Cobalt-blue Berlin U-Bahn lightbox cube with crisp iron top/bottom caps.
    let box_cy = 3.90;
    let box_h = 0.29;
    let box_y0 = box_cy - box_h;
    let box_y1 = box_cy + box_h;
    let box_rect = PlanRect::at(px, pz, box_h, box_h);
    b.rect_box(
        MaterialSlot::MetalIron,
        box_rect.expand(0.018, 0.018),
        box_y0 - 0.032,
        box_y0,
    );
    b.rect_box(MaterialSlot::PoliceNavy, box_rect, box_y0, box_y1);
    b.rect_box(
        MaterialSlot::MetalIron,
        box_rect.expand(0.018, 0.018),
        box_y1,
        box_y1 + 0.032,
    );

    // Crisp geometric white "U" on all four vertical faces (3 disjoint extruded bar segments each).
    for yaw in [
        0.0_f64,
        std::f64::consts::PI,
        std::f64::consts::FRAC_PI_2,
        -std::f64::consts::FRAC_PI_2,
    ] {
        add_u_emblem_face(b, px, box_cy, pz, box_h, yaw);
    }
}

fn add_u_emblem_face(b: &mut ForgeBuilder, cx: f64, cy: f64, cz: f64, box_h: f64, yaw: f64) {
    let sy = yaw.sin();
    let cyw = yaw.cos();
    let out = box_h + 0.014;
    let place = |u: f64, v: f64| -> Vec3 {
        Vec3::new(
            u.mul_add(cyw, cx) - out * sy,
            cy + v,
            u.mul_add(sy, cz) + out * cyw,
        )
    };
    let bar_t = 0.070;
    let half_w = 0.165;
    let half_h = 0.185;
    // Bottom horizontal crossbar.
    b.yaw_box(
        MaterialSlot::TrimCream,
        place(0.0, -half_h + bar_t * 0.5),
        Vec3::new(half_w, bar_t * 0.5, 0.014),
        yaw,
    );
    // Left and right vertical bars seated cleanly above the bottom crossbar (zero overlap).
    let leg_h = (half_h * 2.0 - bar_t) * 0.5;
    let leg_v = -half_h + bar_t + leg_h;
    for sgn in [-1.0_f64, 1.0] {
        b.yaw_box(
            MaterialSlot::TrimCream,
            place(sgn * (half_w - bar_t * 0.5), leg_v),
            Vec3::new(bar_t * 0.5, leg_h, 0.014),
            yaw,
        );
    }
}

fn add_info_totem(b: &mut ForgeBuilder, cx: f64, cz: f64) {
    // Compact BVG-inspired station map/ticket totem balancing the rear-east terrace.
    let body = PlanRect::at(cx, cz, 0.09, 0.24);
    b.rect_box(
        MaterialSlot::MetalIron,
        body.expand(0.025, 0.025),
        TERRACE_TOP_Y,
        0.42,
    );
    b.rect_box(MaterialSlot::MetalIron, body, 0.42, 1.56);
    b.rect_box(
        MaterialSlot::PoliceNavy,
        PlanRect::at(cx, cz, 0.096, 0.22),
        1.32,
        1.52,
    );
    b.rect_box(
        MaterialSlot::TramYellow,
        PlanRect::at(cx, cz, 0.096, 0.22),
        1.24,
        1.32,
    );
    b.rect_box(
        MaterialSlot::TrimCream,
        PlanRect::at(cx, cz, 0.096, 0.20),
        0.64,
        1.20,
    );
}
