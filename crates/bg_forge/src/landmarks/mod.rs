//! Flagship Berlin landmarks and perimeter horizon block silhouettes.

use std::f64::consts::{FRAC_PI_4, TAU};

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{
        ArcadeSpec, BuiltMesh, ChimneySpec, DormerSpec, FacadePlane, FacadeStyle, ForgeBuilder,
        FrustumSpec, PlanRect, WindowGridSpec, diorama_window_cfg, is_window_lit, rect_facades,
        symmetric_corners,
    },
    ids::{MaterialSlot, SPREE_BRIDGE_DECK_Y_M},
};

/// Builds `mega_tower`: stepped Art-Deco/2027-modernist *Kaltmiete-Spitze* skyscraper (`~19.5 m`).
#[must_use]
pub fn build_mega_tower() -> BuiltMesh {
    let mut b = ForgeBuilder::new("mega_tower");
    let plaza = PlanRect::centered(3.68, 3.68);
    b.chamfered_slab(MaterialSlot::StonePlinth, plaza, 0.0, 0.16, 0.18);

    let podium = PlanRect::centered(3.38, 3.38);
    b.stepped_plinth_from(MaterialSlot::PlasterLimestone, podium, 0.16, 0.38);
    b.chamfered_slab(MaterialSlot::PlasterLimestone, podium, 0.54, 2.52, 0.20);
    for face in rect_facades(podium) {
        b.ground_arcade(
            face,
            MaterialSlot::PlasterLimestone,
            MaterialSlot::WindowLit,
            ArcadeSpec {
                y0: 0.54,
                height: 1.88,
                bays: 5,
            },
        );
    }
    b.cornice_band(MaterialSlot::MetalBrass, podium, 2.48, 0.16, 0.14);
    for pt in symmetric_corners(2.92, 2.92) {
        b.mini_tree(pt.x, pt.z, 2.62, 0.72);
    }

    add_tower_tier(&mut b, 2.42, 2.64, 7.60, 5, 1401);
    for pt in symmetric_corners(1.98, 1.98) {
        b.planter_box(
            PlanRect::at(pt.x, pt.z, 0.28, 0.28),
            7.68,
            0.18,
            MaterialSlot::MetalBrass,
        );
    }
    add_tower_tier(&mut b, 1.78, 7.68, 12.10, 4, 1409);
    for pt in symmetric_corners(1.38, 1.38) {
        b.planter_box(
            PlanRect::at(pt.x, pt.z, 0.22, 0.22),
            12.18,
            0.16,
            MaterialSlot::MetalBrass,
        );
    }
    add_tower_tier(&mut b, 1.18, 12.18, 15.20, 3, 1423);

    let crown = PlanRect::centered(0.84, 0.84);
    b.chamfered_slab(MaterialSlot::GlassCrown, crown, 15.28, 16.48, 0.16);
    for face in rect_facades(crown) {
        for u in [-0.36, 0.0, 0.36] {
            b.facade_box(
                MaterialSlot::MetalBrass,
                face,
                Vec3::new(u, 15.88, 0.03),
                Vec3::new(0.032, 0.66, 0.04),
            );
        }
        b.facade_box(
            MaterialSlot::WindowLit,
            face,
            Vec3::new(0.0, 15.96, 0.015),
            Vec3::new(0.28, 0.32, 0.012),
        );
    }
    b.cornice_band(MaterialSlot::MetalBrass, crown, 16.48, 0.20, 0.12);
    b.rect_frustum(
        MaterialSlot::MetalBrass,
        PlanRect::centered(0.66, 0.66),
        PlanRect::centered(0.18, 0.18),
        16.68,
        17.85,
    );
    b.cylinder(
        MaterialSlot::MetalBrass,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 17.80,
            y1: 19.55,
            r_bot: 0.14,
            r_top: 0.02,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.ellipsoid(
        MaterialSlot::WindowLit,
        Vec3::new(0.0, 19.50, 0.0),
        Vec3::new(0.09, 0.12, 0.09),
        4,
        6,
    );
    b.finish(1.8, 0.50)
}

fn add_tower_tier(b: &mut ForgeBuilder, half: f64, y0: f64, y1: f64, fins: u32, seed: u32) {
    let rect = PlanRect::centered(half, half);
    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        rect.expand(-0.08, -0.08),
        y0 + 0.04,
        y1 - 0.16,
        0.14,
    );
    let fin_y0 = y0 + 0.04;
    let fin_y1 = y1 - 0.12;
    let mid_y = f64::midpoint(fin_y0, fin_y1);
    let hh = 0.5 * (fin_y1 - fin_y0);
    let span = (half - 0.20) * 2.0;
    let bays = fins.max(1);
    let step_u = span / f64::from(bays);
    let bands = 4_u32;
    let step_y = (fin_y1 - fin_y0) / f64::from(bands);
    for (idx, face) in rect_facades(rect).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        for i in 0..=bays {
            let u = f64::from(i).mul_add(step_u, -(half - 0.20));
            let is_edge = i == 0 || i == bays;
            let mat = if is_edge {
                MaterialSlot::PlasterLimestone
            } else {
                MaterialSlot::MetalBrass
            };
            let fw = if is_edge { 0.14 } else { 0.045 };
            let fd = if is_edge { 0.10 } else { 0.08 };
            b.facade_box(mat, face, Vec3::new(u, mid_y, fd), Vec3::new(fw, hh, fd));
        }
        for row in 0..bands {
            let ry = (f64::from(row) + 0.5).mul_add(step_y, fin_y0);
            for bay in 0..bays {
                let bu = (f64::from(bay) + 0.5).mul_add(step_u, -(half - 0.20));
                let pane_mat = if is_window_lit(seed, fi, row, bay) {
                    MaterialSlot::WindowLit
                } else {
                    MaterialSlot::GlassCrown
                };
                b.facade_box(
                    pane_mat,
                    face,
                    Vec3::new(bu, ry, -0.02),
                    Vec3::new((step_u * 0.44).max(0.08), (step_y * 0.34).max(0.08), 0.014),
                );
            }
            if row > 0 {
                let sy = f64::from(row).mul_add(step_y, fin_y0);
                b.facade_box(
                    MaterialSlot::PlasterLimestone,
                    face,
                    Vec3::new(0.0, sy, 0.04),
                    Vec3::new(half - 0.14, 0.06, 0.04),
                );
            }
        }
    }
    b.cornice_band(MaterialSlot::PlasterLimestone, rect, y1 - 0.12, 0.12, 0.10);
    b.cornice_band(MaterialSlot::MetalBrass, rect, y1, 0.08, 0.12);
}

/// Builds `rathaus`: *Rotes Rathaus*-inspired red-brick civic hall with central clock tower.
#[must_use]
pub fn build_rathaus() -> BuiltMesh {
    let mut b = ForgeBuilder::new("rathaus");
    let hall = PlanRect::centered(3.48, 3.22);
    let style = FacadeStyle {
        wall: MaterialSlot::BrickRed,
        trim: MaterialSlot::StonePlinth,
        frame: MaterialSlot::TrimCream,
        win_lit: MaterialSlot::WindowLit,
        win_dark: MaterialSlot::WindowDark,
    };

    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        PlanRect::centered(3.72, 3.52),
        0.0,
        0.14,
        0.14,
    );
    b.stepped_plinth(MaterialSlot::StonePlinth, hall, 0.54);
    b.rect_box(
        MaterialSlot::WindowDark,
        hall.expand(-0.22, -0.22),
        0.48,
        5.20,
    );
    b.cornice_band(MaterialSlot::StonePlinth, hall, 1.72, 0.16, 0.10);
    b.cornice_band(MaterialSlot::TrimCream, hall, 5.06, 0.22, 0.14);
    b.parapet(
        MaterialSlot::BrickRed,
        MaterialSlot::StonePlinth,
        hall,
        5.28,
        0.34,
    );

    for (idx, face) in rect_facades(hall).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        let bays = if fi < 2 { 7 } else { 6 };
        b.ground_arcade(
            face,
            MaterialSlot::BrickRed,
            if fi == 1 || fi == 0 {
                MaterialSlot::WindowLit
            } else {
                MaterialSlot::WindowDark
            },
            ArcadeSpec {
                y0: 0.54,
                height: 1.18,
                bays,
            },
        );
        b.pierced_window_grid(
            face,
            style,
            WindowGridSpec {
                y_bot: 1.88,
                y_top: 5.06,
                cols: bays,
                rows: 3,
                win_hw: 0.21,
                win_hh: 0.29,
                seed: 1501,
            },
            fi,
            diorama_window_cfg(),
        );
    }

    add_rathaus_roof_details(&mut b, hall);
    for pt in symmetric_corners(3.32, 3.06) {
        let turret = PlanRect::at(pt.x, pt.z, 0.42, 0.42);
        b.chamfered_slab(MaterialSlot::BrickRed, turret, 0.54, 6.10, 0.06);
        b.cornice_band(MaterialSlot::StonePlinth, turret, 6.10, 0.14, 0.08);
        b.rect_frustum(
            MaterialSlot::CopperPatina,
            turret.expand(0.06, 0.06),
            PlanRect::at(pt.x, pt.z, 0.05, 0.05),
            6.24,
            7.42,
        );
    }

    add_rathaus_clock_tower(&mut b);
    b.finish(1.6, 0.50)
}

fn add_rathaus_roof_details(b: &mut ForgeBuilder, hall: PlanRect) {
    let roof_rect = hall.expand(-0.16, -0.16);
    b.hip_roof(
        MaterialSlot::RoofSlate,
        MaterialSlot::CopperPatina,
        roof_rect,
        5.32,
        1.18,
    );
    for (idx, face) in rect_facades(roof_rect).into_iter().enumerate() {
        let dormers: &[f64] = match idx {
            0 => &[-1.95, 0.0, 1.95],
            1 => &[-2.05, 2.05],
            _ => &[-1.05, 1.05],
        };
        for &du in dormers {
            b.dormer(
                face,
                DormerSpec {
                    lat_u: du,
                    y_base: 5.60,
                    out_offset: -0.34,
                    width: 0.44,
                    height: 0.40,
                    depth: 0.54,
                    wall: MaterialSlot::BrickRed,
                    roof: MaterialSlot::CopperPatina,
                    trim: MaterialSlot::BrickRed,
                    lit: (idx == 1) || du.abs() < 0.1,
                },
            );
        }
    }
    for cx in [-1.85_f64, 1.85] {
        b.chimney(
            MaterialSlot::BrickRed,
            MaterialSlot::StonePlinth,
            ChimneySpec {
                cx,
                cz: -1.55,
                y0: 5.95,
                y1: 6.72,
                half_w: 0.16,
            },
        );
    }
}

fn add_rathaus_clock_tower(b: &mut ForgeBuilder) {
    let tower = PlanRect::at(0.0, 2.02, 0.96, 0.96);
    b.chamfered_slab(MaterialSlot::BrickRed, tower, 5.20, 10.65, 0.08);
    b.cornice_band(MaterialSlot::StonePlinth, tower, 7.80, 0.16, 0.09);
    b.cornice_band(MaterialSlot::StonePlinth, tower, 10.50, 0.20, 0.12);
    for face in rect_facades(tower) {
        b.facade_box(
            MaterialSlot::WindowLit,
            face,
            Vec3::new(0.0, 6.65, 0.03),
            Vec3::new(0.18, 0.62, 0.02),
        );
        add_rathaus_clock_dial(b, face, 9.22);
    }
    let belfry = PlanRect::at(0.0, 2.02, 0.66, 0.66);
    b.chamfered_slab(MaterialSlot::BrickRed, belfry, 10.70, 11.72, 0.06);
    b.rect_frustum(
        MaterialSlot::CopperPatina,
        belfry.expand(0.08, 0.08),
        PlanRect::at(0.0, 2.02, 0.06, 0.06),
        11.72,
        13.25,
    );
    b.cylinder(
        MaterialSlot::MetalBrass,
        FrustumSpec {
            cx: 0.0,
            cz: 2.02,
            y0: 13.18,
            y1: 13.68,
            r_bot: 0.04,
            r_top: 0.015,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
}

fn add_rathaus_clock_dial(b: &mut ForgeBuilder, face: FacadePlane, yc: f64) {
    let segs: u32 = 16;
    let bezel_r = 0.49;
    let dial_r = 0.42;
    let mut b_back = Vec::with_capacity(16);
    let mut b_front = Vec::with_capacity(16);
    let mut d_back = Vec::with_capacity(16);
    let mut d_front = Vec::with_capacity(16);
    for i in 0..segs {
        let a = TAU * f64::from(i) / f64::from(segs);
        let ca = a.cos();
        let sa = a.sin();
        b_back.push(crate::glb_kit::math::wall_point(
            face.origin,
            face.yaw,
            bezel_r * ca,
            bezel_r.mul_add(sa, yc),
            0.0,
        ));
        b_front.push(crate::glb_kit::math::wall_point(
            face.origin,
            face.yaw,
            bezel_r * ca,
            bezel_r.mul_add(sa, yc),
            0.068,
        ));
        d_back.push(crate::glb_kit::math::wall_point(
            face.origin,
            face.yaw,
            dial_r * ca,
            dial_r.mul_add(sa, yc),
            0.055,
        ));
        d_front.push(crate::glb_kit::math::wall_point(
            face.origin,
            face.yaw,
            dial_r * ca,
            dial_r.mul_add(sa, yc),
            0.078,
        ));
    }
    b.prism_loft(MaterialSlot::MetalIron, &[b_back, b_front], false, true);
    b.prism_loft(MaterialSlot::TrimCream, &[d_back, d_front], false, true);
    for i in 0..4_u32 {
        let a = TAU * f64::from(i) / 4.0;
        b.facade_box(
            MaterialSlot::MetalIron,
            face,
            Vec3::new(0.32 * a.cos(), 0.32_f64.mul_add(a.sin(), yc), 0.088),
            Vec3::new(0.024, 0.048, 0.012),
        );
    }
    let ctr = crate::glb_kit::math::wall_point(face.origin, face.yaw, 0.0, yc, 0.094);
    let min_tip = crate::glb_kit::math::wall_point(face.origin, face.yaw, 0.08, yc + 0.31, 0.096);
    let hr_tip = crate::glb_kit::math::wall_point(face.origin, face.yaw, -0.20, yc + 0.11, 0.098);
    b.tube(MaterialSlot::MetalIron, &[ctr, min_tip], 0.022, 5);
    b.tube(MaterialSlot::MetalIron, &[ctr, hr_tip], 0.026, 5);
    b.facade_box(
        MaterialSlot::MetalBrass,
        face,
        Vec3::new(0.0, yc, 0.102),
        Vec3::new(0.042, 0.042, 0.018),
    );
}

/// Builds `alex_turm`: iconic `32.0 m` Berlin TV tower landmark with fluted pavilion & steel sphere.
#[must_use]
pub fn build_alex_turm() -> BuiltMesh {
    let mut b = ForgeBuilder::new("alex_turm");
    add_alex_pavilion(&mut b);
    add_alex_shaft(&mut b);
    add_alex_sphere(&mut b);
    add_alex_spire(&mut b);
    b.finish(2.6, 0.58)
}

fn add_alex_pavilion(b: &mut ForgeBuilder) {
    b.cylinder(
        MaterialSlot::StonePlinth,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.0,
            y1: 0.55,
            r_bot: 4.90,
            r_top: 4.55,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::GlassCrown,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.55,
            y1: 2.35,
            r_bot: 4.05,
            r_top: 3.72,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::WindowLit,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 1.05,
            y1: 1.68,
            r_bot: 4.02,
            r_top: 3.92,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::PlasterWhite,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 2.32,
            y1: 2.78,
            r_bot: 4.55,
            r_top: 4.35,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::PlasterWhite,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 2.76,
            y1: 3.55,
            r_bot: 4.15,
            r_top: 1.68,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    for i in 0..12_u32 {
        let a = TAU * f64::from(i) / 12.0;
        let ca = a.cos();
        let sa = a.sin();
        b.yaw_box(
            MaterialSlot::PlasterCream,
            Vec3::new(3.98 * ca, 1.52, 3.98 * sa),
            Vec3::new(0.11, 1.02, 0.52),
            -a + FRAC_PI_4 * 2.0,
        );
        b.tube(
            MaterialSlot::PlasterWhite,
            &[
                Vec3::new(4.35 * ca, 2.76, 4.35 * sa),
                Vec3::new(1.66 * ca, 3.55, 1.66 * sa),
            ],
            0.10,
            5,
        );
    }
}

fn add_alex_shaft(b: &mut ForgeBuilder) {
    b.cylinder(
        MaterialSlot::ConcretePanel,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 3.40,
            y1: 10.8,
            r_bot: 1.65,
            r_top: 1.24,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::PlasterWhite,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 10.8,
            y1: 17.8,
            r_bot: 1.24,
            r_top: 0.92,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    for i in 0..8_u32 {
        let a = TAU * f64::from(i) / 8.0;
        b.tube(
            MaterialSlot::PlasterMuted,
            &[
                Vec3::new(1.62 * a.cos(), 3.6, 1.62 * a.sin()),
                Vec3::new(0.91 * a.cos(), 17.6, 0.91 * a.sin()),
            ],
            0.065,
            4,
        );
    }
}

fn add_alex_sphere(b: &mut ForgeBuilder) {
    let sphere_y = 20.2;
    b.cylinder(
        MaterialSlot::ConcretePanel,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 16.8,
            y1: 17.9,
            r_bot: 0.98,
            r_top: 1.62,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    b.ellipsoid(
        MaterialSlot::MetalSteel,
        Vec3::new(0.0, sphere_y, 0.0),
        Vec3::new(2.95, 2.86, 2.95),
        16,
        24,
    );
    b.cylinder(
        MaterialSlot::WindowDark,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: sphere_y - 0.34,
            y1: sphere_y + 0.06,
            r_bot: 3.00,
            r_top: 3.03,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::WindowLit,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: sphere_y + 0.14,
            y1: sphere_y + 0.52,
            r_bot: 3.02,
            r_top: 2.96,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    for i in 0..16_u32 {
        let a = TAU * f64::from(i) / 16.0;
        b.cylinder(
            MaterialSlot::MetalSteel,
            FrustumSpec {
                cx: 3.02 * a.cos(),
                cz: 3.02 * a.sin(),
                y0: sphere_y - 0.36,
                y1: sphere_y + 0.54,
                r_bot: 0.04,
                r_top: 0.04,
                segs: 4,
                yaw_offset: 0.0,
            },
        );
    }
    b.cylinder(
        MaterialSlot::PlasterWhite,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: sphere_y - 0.84,
            y1: sphere_y - 0.62,
            r_bot: 2.88,
            r_top: 3.08,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::PlasterWhite,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: sphere_y + 0.72,
            y1: sphere_y + 0.94,
            r_bot: 3.02,
            r_top: 2.82,
            segs: 24,
            yaw_offset: 0.0,
        },
    );
}

fn add_alex_spire(b: &mut ForgeBuilder) {
    let mast_segs: u32 = 10;
    let mast_start = 22.8;
    let mast_end = 31.9;
    let step = (mast_end - mast_start) / f64::from(mast_segs);
    for i in 0..mast_segs {
        let t0 = f64::from(i) / f64::from(mast_segs);
        let t1 = f64::from(i + 1) / f64::from(mast_segs);
        let mat = if i.is_multiple_of(2) {
            MaterialSlot::AwningRed
        } else {
            MaterialSlot::PlasterWhite
        };
        b.cylinder(
            mat,
            FrustumSpec {
                cx: 0.0,
                cz: 0.0,
                y0: f64::from(i).mul_add(step, mast_start),
                y1: f64::from(i + 1).mul_add(step, mast_start),
                r_bot: 0.46 * (1.0 - t0 * 0.90),
                r_top: 0.46 * (1.0 - t1 * 0.90),
                segs: 12,
                yaw_offset: 0.0,
            },
        );
    }
    b.ellipsoid(
        MaterialSlot::WindowLit,
        Vec3::new(0.0, 31.95, 0.0),
        Vec3::new(0.09, 0.11, 0.09),
        5,
        8,
    );
}

/// Builds `spree_bridge`: *Oberbaumbrücke*-inspired twin-tower brick viaduct (`4.0 x 8.4 m`).
///
/// Pier bases sit flush on local `y = 0.0` (matching the `-2.6 m` riverbed when spawned at
/// [`crate::ids::SPREE_BRIDGE_EMBED_Y_M`]). Roadway deck ends rest at `y = 2.60 m` and the
/// waterline sits around `y = 1.75 m` beneath two vaulted brick-and-stone arches.
#[must_use]
pub fn build_spree_bridge() -> BuiltMesh {
    let mut b = ForgeBuilder::new("spree_bridge");
    let deck_y = SPREE_BRIDGE_DECK_Y_M;
    let half_w = 1.88;

    for pz in [-3.72_f64, 0.0, 3.72] {
        let pier_hz = if pz.abs() < 0.1 { 0.56 } else { 0.38 };
        let pier = PlanRect::at(0.0, pz, half_w, pier_hz);
        b.chamfered_slab(
            MaterialSlot::StonePlinth,
            pier.expand(0.08, 0.08),
            0.0,
            1.82,
            0.18,
        );
        b.chamfered_slab(MaterialSlot::BrickRed, pier, 1.82, deck_y - 0.02, 0.10);
    }

    for arch_cz in [-1.86, 1.86] {
        add_bridge_arch_span(&mut b, arch_cz, 1.38, half_w, deck_y);
    }

    // Dark charcoal asphalt bridge deck (matching the Berlin street surface seamlessly)
    // flanked by slim dressed-stone pedestrian walkways tucked cleanly inside both brick parapets.
    b.rect_box(
        MaterialSlot::RoofTar,
        PlanRect::centered(half_w - 0.18, 4.16),
        deck_y - 0.12,
        deck_y + 0.04,
    );
    for sx in [-1.0_f64, 1.0_f64] {
        b.rect_box(
            MaterialSlot::StonePlinth,
            PlanRect::at(sx * (half_w - 0.38), 0.0, 0.16, 4.14),
            deck_y + 0.04,
            deck_y + 0.11,
        );
    }
    for sx in [-1.0_f64, 1.0_f64] {
        let px = sx * (half_w - 0.08);
        b.rect_box(
            MaterialSlot::BrickRed,
            PlanRect::at(px, 0.0, 0.10, 4.14),
            deck_y,
            deck_y + 0.54,
        );
        b.rect_box(
            MaterialSlot::TrimCream,
            PlanRect::at(px, 0.0, 0.13, 4.16),
            deck_y + 0.54,
            deck_y + 0.62,
        );
        b.rect_box(
            MaterialSlot::BrickRed,
            PlanRect::at(px, 0.0, 0.12, 4.10),
            deck_y + 1.98,
            deck_y + 2.48,
        );
        b.rect_box(
            MaterialSlot::TrimCream,
            PlanRect::at(px, 0.0, 0.15, 4.12),
            deck_y + 2.46,
            deck_y + 2.56,
        );
        for cz in [-3.1, -1.9, -0.95, 0.95, 1.9, 3.1] {
            b.rect_box(
                MaterialSlot::BrickRed,
                PlanRect::at(px, cz, 0.11, 0.11),
                deck_y + 0.62,
                deck_y + 2.02,
            );
        }
    }

    add_bridge_gate_towers(&mut b, deck_y);
    b.finish(1.2, 0.58)
}

fn add_bridge_gate_towers(b: &mut ForgeBuilder, deck_y: f64) {
    for sx in [-1.0_f64, 1.0_f64] {
        let tx = sx * 1.38;
        let tower = PlanRect::at(tx, 0.0, 0.56, 0.58);
        b.chamfered_slab(
            MaterialSlot::BrickRed,
            tower,
            deck_y + 0.50,
            deck_y + 4.35,
            0.08,
        );
        b.cornice_band(MaterialSlot::TrimCream, tower, deck_y + 4.25, 0.16, 0.08);
        for face in rect_facades(tower) {
            b.facade_box(
                MaterialSlot::WindowLit,
                face,
                Vec3::new(0.0, deck_y + 3.28, 0.03),
                Vec3::new(0.14, 0.30, 0.02),
            );
        }
        for (px, pz) in [
            (tx - 0.46, -0.48),
            (tx + 0.46, -0.48),
            (tx - 0.46, 0.48),
            (tx + 0.46, 0.48),
        ] {
            b.rect_box(
                MaterialSlot::BrickRed,
                PlanRect::at(px, pz, 0.10, 0.10),
                deck_y + 4.44,
                deck_y + 5.14,
            );
            b.cylinder(
                MaterialSlot::CopperPatina,
                FrustumSpec {
                    cx: px,
                    cz: pz,
                    y0: deck_y + 5.14,
                    y1: deck_y + 5.58,
                    r_bot: 0.12,
                    r_top: 0.015,
                    segs: 4,
                    yaw_offset: FRAC_PI_4,
                },
            );
        }
        b.cylinder(
            MaterialSlot::CopperPatina,
            FrustumSpec {
                cx: tx,
                cz: 0.0,
                y0: deck_y + 4.40,
                y1: deck_y + 7.25,
                r_bot: 0.62,
                r_top: 0.04,
                segs: 4,
                yaw_offset: FRAC_PI_4,
            },
        );
        b.cylinder(
            MaterialSlot::MetalBrass,
            FrustumSpec {
                cx: tx,
                cz: 0.0,
                y0: deck_y + 7.18,
                y1: deck_y + 7.58,
                r_bot: 0.04,
                r_top: 0.015,
                segs: 6,
                yaw_offset: 0.0,
            },
        );
    }
    b.rect_box(
        MaterialSlot::BrickRed,
        PlanRect::centered(0.86, 0.42),
        deck_y + 2.86,
        deck_y + 3.62,
    );
    b.rect_box(
        MaterialSlot::TrimCream,
        PlanRect::centered(0.88, 0.46),
        deck_y + 3.58,
        deck_y + 3.72,
    );
    for sx in [-0.62_f64, 0.62] {
        b.rect_box(
            MaterialSlot::BrickRed,
            PlanRect::at(sx, 0.0, 0.22, 0.38),
            deck_y + 2.48,
            deck_y + 2.88,
        );
    }
}

fn add_bridge_arch_span(b: &mut ForgeBuilder, cz: f64, half_span: f64, half_w: f64, deck_y: f64) {
    let segs: u32 = 8;
    let spring_y = 1.68;
    let rise = 0.72;
    let dz = (half_span * 2.0) / f64::from(segs);
    for i in 0..segs {
        let t = (f64::from(i) + 0.5) / f64::from(segs);
        let z = t.mul_add(half_span * 2.0, cz - half_span);
        let u = t * 2.0 - 1.0;
        let arch_y = (1.0 - u * u).max(0.0).sqrt().mul_add(rise, spring_y);
        b.rect_box(
            MaterialSlot::BrickRed,
            PlanRect::at(0.0, z, half_w - 0.04, dz * 0.52),
            arch_y,
            deck_y - 0.08,
        );
        for sx in [-1.0_f64, 1.0_f64] {
            b.rect_box(
                MaterialSlot::StonePlinth,
                PlanRect::at(sx * (half_w - 0.02), z, 0.06, dz * 0.54),
                arch_y - 0.05,
                arch_y + 0.08,
            );
        }
    }
    for sx in [-1.0_f64, 1.0_f64] {
        b.ellipsoid(
            MaterialSlot::WindowLit,
            Vec3::new(sx * (half_w - 0.12), spring_y + rise - 0.12, cz),
            Vec3::new(0.08, 0.09, 0.08),
            4,
            6,
        );
    }
}

/// Builds `horizon_block`: Berlin perimeter-block courtyard (`7.7 x 7.7 x 6.1 m`).
#[must_use]
pub fn build_horizon_block() -> BuiltMesh {
    let mut b = ForgeBuilder::new("horizon_block");
    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        PlanRect::centered(3.72, 3.72),
        0.0,
        0.22,
        0.14,
    );
    b.rect_box(
        MaterialSlot::FoliageDark,
        PlanRect::centered(1.78, 1.78),
        0.22,
        0.26,
    );
    b.rect_box(
        MaterialSlot::TrimCream,
        PlanRect::centered(1.78, 0.22),
        0.26,
        0.30,
    );
    b.rect_box(
        MaterialSlot::TrimCream,
        PlanRect::centered(0.22, 1.78),
        0.26,
        0.30,
    );
    for (tx, tz, ts) in [
        (-1.02_f64, -0.92_f64, 1.12_f64),
        (1.02, 0.90, 1.06),
        (-0.94, 0.94, 1.02),
        (0.94, -0.92, 1.14),
        (-0.62, 0.56, 0.98),
    ] {
        b.mini_tree(tx, tz, 0.26, ts);
    }

    let wings = [
        HorizonWing {
            rect: PlanRect::at(0.0, -2.72, 3.60, 0.90),
            h: 4.85,
            wall: MaterialSlot::PlasterCream,
            roof: MaterialSlot::RoofClay,
            is_ns: true,
            seed: 1801,
        },
        HorizonWing {
            rect: PlanRect::at(0.0, 2.72, 3.60, 0.90),
            h: 4.55,
            wall: MaterialSlot::PlasterOchre,
            roof: MaterialSlot::RoofClay,
            is_ns: true,
            seed: 1811,
        },
        HorizonWing {
            rect: PlanRect::at(-2.72, 0.0, 0.90, 1.78),
            h: 5.05,
            wall: MaterialSlot::PlasterRose,
            roof: MaterialSlot::RoofSlate,
            is_ns: false,
            seed: 1823,
        },
        HorizonWing {
            rect: PlanRect::at(2.72, 0.0, 0.90, 1.78),
            h: 4.20,
            wall: MaterialSlot::PlasterMuted,
            roof: MaterialSlot::RoofClay,
            is_ns: false,
            seed: 1831,
        },
    ];
    for wing in wings {
        add_horizon_wing(&mut b, wing);
    }
    b.finish(1.4, 0.56)
}

fn add_horizon_wing(b: &mut ForgeBuilder, wing: HorizonWing) {
    b.rect_box(
        MaterialSlot::StonePlinth,
        wing.rect.expand(0.03, 0.03),
        0.22,
        0.68,
    );
    b.rect_box(wing.wall, wing.rect, 0.68, wing.h);
    b.cornice_band(
        MaterialSlot::TrimCream,
        wing.rect,
        wing.h - 0.12,
        0.16,
        0.09,
    );
    let style = FacadeStyle {
        wall: wing.wall,
        trim: MaterialSlot::TrimCream,
        frame: MaterialSlot::TrimCream,
        win_lit: MaterialSlot::WindowLit,
        win_dark: MaterialSlot::WindowDark,
    };
    for (idx, face) in rect_facades(wing.rect).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        if !wing.is_ns && fi < 2 {
            continue;
        }
        let cols: u32 = if wing.is_ns && fi < 2 {
            6
        } else if wing.is_ns {
            2
        } else {
            4
        };
        b.simple_window_grid(
            face,
            style,
            WindowGridSpec {
                y_bot: 0.92,
                y_top: wing.h - 0.30,
                cols,
                rows: 3,
                win_hw: 0.19,
                win_hh: 0.25,
                seed: wing.seed,
            },
            fi,
        );
        if (wing.is_ns && fi < 2) || (!wing.is_ns && fi >= 2) {
            let dormers: &[f64] = if wing.is_ns {
                &[-1.65, 0.0, 1.65]
            } else {
                &[-0.85, 0.85]
            };
            for &du in dormers {
                b.dormer(
                    face,
                    DormerSpec {
                        lat_u: du,
                        y_base: wing.h + 0.18,
                        out_offset: -0.14,
                        width: 0.36,
                        height: 0.34,
                        depth: 0.42,
                        wall: MaterialSlot::TrimCream,
                        roof: wing.roof,
                        trim: MaterialSlot::TrimCream,
                        lit: false,
                    },
                );
            }
        }
    }
    b.hip_roof(
        wing.roof,
        MaterialSlot::TrimCream,
        wing.rect,
        wing.h + 0.04,
        1.22,
    );
    b.chimney(
        MaterialSlot::BrickRed,
        MaterialSlot::StonePlinth,
        ChimneySpec {
            cx: wing.rect.cx + if wing.is_ns { 1.15 } else { 0.0 },
            cz: wing.rect.cz + if wing.is_ns { 0.0 } else { 0.65 },
            y0: wing.h + 0.56,
            y1: wing.h + 1.24,
            half_w: 0.11,
        },
    );
}

#[derive(Clone, Copy)]
struct HorizonWing {
    rect: PlanRect,
    h: f64,
    wall: MaterialSlot,
    roof: MaterialSlot,
    is_ns: bool,
    seed: u32,
}
