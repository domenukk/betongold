//! Commercial, nightlife, utility, and civic `1x1` Berlin diorama buildings.

pub mod park;
pub mod storefront;
pub mod ubahn;

pub use park::build_city_park;
pub use ubahn::build_ubahn_station;

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{
        ArcadeSpec, AwningSpec, BuiltMesh, ChimneySpec, DormerSpec, FacadePlane, FacadeStyle,
        ForgeBuilder, FrustumSpec, PlanRect, WindowGridSpec, add_geranium_box, diorama_window_cfg,
        rect_facades, slim_window_cfg,
    },
    ids::MaterialSlot,
};

/// Builds `spaeti`: cozy 2-story corner kiosk with striped awning, fridge glow, and umbrellas.
#[must_use]
pub fn build_spaeti() -> BuiltMesh {
    let mut b = ForgeBuilder::new("spaeti");
    let apron = PlanRect::centered(1.78, 1.78);
    let body = PlanRect::at(-0.22, -0.22, 1.24, 1.22);

    b.chamfered_slab(MaterialSlot::StonePlinth, apron, 0.0, 0.04, 0.08);
    b.stepped_plinth(MaterialSlot::StonePlinth, body, 0.36);
    b.rect_box(
        MaterialSlot::WindowDark,
        body.expand(-0.22, -0.22),
        0.40,
        2.90,
    );
    b.cornice_band(MaterialSlot::TrimCream, body, 1.54, 0.12, 0.08);
    b.cornice_band(MaterialSlot::TrimCream, body, 2.94, 0.16, 0.10);

    let style = FacadeStyle {
        wall: MaterialSlot::PlasterOchre,
        trim: MaterialSlot::TrimCream,
        frame: MaterialSlot::TrimCream,
        win_lit: MaterialSlot::WindowLit,
        win_dark: MaterialSlot::WindowDark,
    };
    let grid = WindowGridSpec {
        y_bot: 1.66,
        y_top: 2.94,
        cols: 3,
        rows: 1,
        win_hw: 0.21,
        win_hh: 0.29,
        seed: 911,
    };
    for (idx, face) in rect_facades(body).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        b.ground_arcade(
            face,
            MaterialSlot::PlasterCream,
            if fi == 1 || fi == 3 || fi == 0 {
                MaterialSlot::WindowLit
            } else {
                MaterialSlot::WindowDark
            },
            ArcadeSpec {
                y0: 0.36,
                height: 1.18,
                bays: 3,
            },
        );
        b.pierced_window_grid(face, style, grid, fi, slim_window_cfg());
        if fi == 1 || fi == 3 || fi == 0 {
            b.striped_awning(
                face,
                MaterialSlot::AwningRed,
                MaterialSlot::TrimCream,
                AwningSpec {
                    lat_u: 0.0,
                    width: face.half_w * 1.72,
                    y_top: 1.50,
                    drop: 0.28,
                    proj: 0.42,
                    stripes: 7,
                },
            );
            storefront::add_spaeti_display_face(&mut b, face, fi == 1 || fi == 3);
        }
        if fi == 1 {
            add_geranium_box(&mut b, face, 0.0, 2.02, 0.44, 0.07);
            b.dormer(
                face,
                DormerSpec {
                    lat_u: 0.0,
                    y_base: 3.24,
                    out_offset: -0.14,
                    width: 0.46,
                    height: 0.40,
                    depth: 0.52,
                    wall: MaterialSlot::TrimCream,
                    roof: MaterialSlot::RoofSlate,
                    trim: MaterialSlot::TrimCream,
                    lit: true,
                },
            );
        }
    }

    add_spaeti_roof_and_patio(&mut b, body);
    b.finish(1.0, 0.54)
}

fn add_spaeti_roof_and_patio(b: &mut ForgeBuilder, body: PlanRect) {
    b.hip_roof(
        MaterialSlot::RoofClay,
        MaterialSlot::TrimCream,
        body,
        3.10,
        1.02,
    );
    b.chimney(
        MaterialSlot::BrickRed,
        MaterialSlot::StonePlinth,
        ChimneySpec {
            cx: -0.68,
            cz: -0.56,
            y0: 3.65,
            y1: 4.30,
            half_w: 0.13,
        },
    );
    add_cafe_umbrella_table(b, 1.38, 0.54, 0.04, MaterialSlot::AwningRed);
    add_cafe_umbrella_table(b, 0.52, 1.38, 0.04, MaterialSlot::BannerAmber);
    storefront::add_spaeti_sidewalk_props(b, 0.04);
}

fn add_cafe_umbrella_table(b: &mut ForgeBuilder, cx: f64, cz: f64, y0: f64, canopy: MaterialSlot) {
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx,
            cz,
            y0,
            y1: y0 + 0.04,
            r_bot: 0.14,
            r_top: 0.10,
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
            y1: y0 + 1.12,
            r_bot: 0.022,
            r_top: 0.018,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::WoodOak,
        FrustumSpec {
            cx,
            cz,
            y0: y0 + 0.44,
            y1: y0 + 0.48,
            r_bot: 0.24,
            r_top: 0.24,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        canopy,
        FrustumSpec {
            cx,
            cz,
            y0: y0 + 0.96,
            y1: y0 + 1.18,
            r_bot: 0.40,
            r_top: 0.03,
            segs: 8,
            yaw_offset: 0.2,
        },
    );
    for sgn in [-1.0_f64, 1.0_f64] {
        b.cylinder(
            MaterialSlot::WoodOak,
            FrustumSpec {
                cx: cx + sgn * 0.30,
                cz,
                y0,
                y1: y0 + 0.28,
                r_bot: 0.07,
                r_top: 0.08,
                segs: 6,
                yaw_offset: 0.0,
            },
        );
    }
}

/// Builds `matcha_bistro`: sage-and-oak minimalist café with tall arched windows and rooftop deck.
#[must_use]
pub fn build_matcha_bistro() -> BuiltMesh {
    let mut b = ForgeBuilder::new("matcha_bistro");
    let apron = PlanRect::centered(1.78, 1.78);
    let body = PlanRect::at(0.0, -0.14, 1.38, 1.24);

    b.chamfered_slab(MaterialSlot::StonePlinth, apron, 0.0, 0.04, 0.08);
    b.stepped_plinth_from(MaterialSlot::PlasterLimestone, body, 0.04, 0.24);
    b.rect_box(MaterialSlot::PlasterMint, body, 0.28, 2.24);
    b.cornice_band(MaterialSlot::WoodOak, body, 2.20, 0.16, 0.10);

    for (idx, face) in rect_facades(body).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        for u in [-0.76_f64, 0.0, 0.76] {
            if fi >= 2 && u.abs() > 0.6 {
                continue;
            }
            add_tall_arched_window(&mut b, face, u, 0.36, 1.66, 0.24, fi != 2);
        }
        for sgn in [-1.0_f64, 1.0_f64] {
            let su = sgn * (face.half_w - 0.12);
            for k in 0..3_u32 {
                let off = (f64::from(k) - 1.0) * 0.05;
                b.facade_box(
                    MaterialSlot::WoodOak,
                    face,
                    Vec3::new(su + off, 1.24, 0.03),
                    Vec3::new(0.014, 0.94, 0.03),
                );
            }
        }
        if fi == 1 || fi == 0 {
            b.striped_awning(
                face,
                MaterialSlot::AwningSage,
                MaterialSlot::TrimCream,
                AwningSpec {
                    lat_u: 0.0,
                    width: 2.18,
                    y_top: 2.14,
                    drop: 0.26,
                    proj: 0.42,
                    stripes: 7,
                },
            );
            for lu in [-0.62, 0.62] {
                b.ellipsoid(
                    MaterialSlot::WindowLit,
                    Vec3::new(lu, 1.76, if fi == 0 { -1.56 } else { 1.30 }),
                    Vec3::new(0.06, 0.08, 0.06),
                    4,
                    6,
                );
            }
        }
    }

    b.rect_box(MaterialSlot::WoodOak, body.expand(-0.09, -0.09), 2.36, 2.40);
    add_matcha_rooftop_and_bench(&mut b, body);
    b.finish(1.0, 0.54)
}

fn add_matcha_rooftop_and_bench(b: &mut ForgeBuilder, body: PlanRect) {
    b.parapet(
        MaterialSlot::PlasterCream,
        MaterialSlot::WoodOak,
        body,
        2.36,
        0.26,
    );
    b.planter_box(
        PlanRect::at(0.0, 0.84, 1.10, 0.16),
        2.40,
        0.18,
        MaterialSlot::WoodOak,
    );
    b.planter_box(
        PlanRect::at(-1.08, -0.14, 0.16, 0.88),
        2.40,
        0.18,
        MaterialSlot::WoodOak,
    );
    b.mini_tree(0.92, -0.82, 2.40, 0.68);
    let pergola = PlanRect::at(-0.22, -0.22, 0.86, 0.68);
    for sx in [-1.0_f64, 1.0_f64] {
        for sz in [-1.0_f64, 1.0_f64] {
            b.rect_box(
                MaterialSlot::WoodOak,
                PlanRect::at(
                    sx.mul_add(pergola.hx, pergola.cx),
                    sz.mul_add(pergola.hz, pergola.cz),
                    0.04,
                    0.04,
                ),
                2.40,
                3.48,
            );
        }
    }
    for k in 0..5_u32 {
        let bx = (f64::from(k) / 4.0).mul_add(pergola.hx * 2.0, pergola.cx - pergola.hx);
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(bx, pergola.cz, 0.03, pergola.hz + 0.08),
            3.46,
            3.54,
        );
    }
    add_outdoor_bench(b, -0.18, 1.48, 0.04);
    b.planter_box(
        PlanRect::at(-0.98, 1.46, 0.18, 0.16),
        0.04,
        0.20,
        MaterialSlot::WoodOak,
    );
    storefront::add_matcha_sidewalk_craft(b, body, 0.04);
}

fn add_tall_arched_window(
    b: &mut ForgeBuilder,
    face: FacadePlane,
    lat_u: f64,
    y_bot: f64,
    height: f64,
    hw: f64,
    lit: bool,
) {
    let rect_h = height * 0.78;
    let glass = if lit {
        MaterialSlot::WindowLit
    } else {
        MaterialSlot::WindowDark
    };
    b.facade_box(
        MaterialSlot::WoodOak,
        face,
        Vec3::new(lat_u, y_bot + rect_h * 0.5, 0.025),
        Vec3::new(hw + 0.04, rect_h * 0.5, 0.03),
    );
    b.facade_box(
        glass,
        face,
        Vec3::new(lat_u, y_bot + rect_h * 0.5, 0.042),
        Vec3::new(hw - 0.02, rect_h * 0.46, 0.014),
    );
    let arch_y = y_bot + rect_h;
    b.facade_box(
        MaterialSlot::WoodOak,
        face,
        Vec3::new(lat_u, arch_y + 0.08, 0.025),
        Vec3::new(hw * 0.86, 0.09, 0.03),
    );
    b.facade_box(
        glass,
        face,
        Vec3::new(lat_u, arch_y + 0.08, 0.042),
        Vec3::new(hw * 0.72, 0.055, 0.014),
    );
    b.facade_box(
        MaterialSlot::WoodOak,
        face,
        Vec3::new(lat_u, arch_y + 0.20, 0.025),
        Vec3::new(hw * 0.52, 0.06, 0.03),
    );
    b.facade_box(
        MaterialSlot::MetalIron,
        face,
        Vec3::new(lat_u, y_bot + height * 0.44, 0.056),
        Vec3::new(0.012, height * 0.40, 0.010),
    );
    b.facade_box(
        MaterialSlot::MetalIron,
        face,
        Vec3::new(lat_u, y_bot + height * 0.56, 0.056),
        Vec3::new(hw - 0.02, 0.012, 0.010),
    );
}

fn add_outdoor_bench(b: &mut ForgeBuilder, cx: f64, cz: f64, y0: f64) {
    for sx in [-0.34, 0.34] {
        b.rect_box(
            MaterialSlot::MetalIron,
            PlanRect::at(cx + sx, cz, 0.03, 0.14),
            y0,
            y0 + 0.22,
        );
    }
    b.rect_box(
        MaterialSlot::WoodOak,
        PlanRect::at(cx, cz, 0.42, 0.15),
        y0 + 0.22,
        y0 + 0.27,
    );
    b.rect_box(
        MaterialSlot::WoodOak,
        PlanRect::at(cx, cz - 0.13, 0.42, 0.03),
        y0 + 0.27,
        y0 + 0.46,
    );
}

/// Builds `klangwerk_club`: monumental industrial brick power-plant techno club.
#[must_use]
pub fn build_klangwerk_club() -> BuiltMesh {
    let mut b = ForgeBuilder::new("klangwerk_club");
    let body = PlanRect::at(0.0, -0.08, 1.50, 1.34);

    b.stepped_plinth(MaterialSlot::StonePlinth, body, 0.54);
    b.rect_box(MaterialSlot::BrickDark, body, 0.54, 4.72);
    b.cornice_band(MaterialSlot::ConcretePanel, body, 4.72, 0.18, 0.10);

    for (idx, face) in rect_facades(body).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        add_klangwerk_facade(&mut b, face, fi, body);
    }

    b.rect_box(MaterialSlot::RoofTar, body.expand(-0.09, -0.09), 4.90, 4.95);
    b.parapet(
        MaterialSlot::ConcretePanel,
        MaterialSlot::MetalIron,
        body,
        4.90,
        0.26,
    );
    for sz in [-0.72, -0.08, 0.56] {
        let ridge = PlanRect::at(0.0, sz, 1.30, 0.26);
        b.rect_frustum(
            MaterialSlot::RoofSlate,
            ridge,
            PlanRect::at(0.0, sz - 0.12, 1.30, 0.06),
            4.95,
            5.72,
        );
        b.rect_box(
            MaterialSlot::WindowClub,
            PlanRect::at(0.0, sz - 0.20, 1.16, 0.02),
            5.06,
            5.56,
        );
    }
    b.cylinder(
        MaterialSlot::BrickDark,
        FrustumSpec {
            cx: 1.06,
            cz: -1.04,
            y0: 4.99,
            y1: 6.45,
            r_bot: 0.28,
            r_top: 0.22,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 1.06,
            cz: -1.04,
            y0: 6.32,
            y1: 6.50,
            r_bot: 0.25,
            r_top: 0.25,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.finish(1.2, 0.48)
}

fn add_klangwerk_facade(b: &mut ForgeBuilder, face: FacadePlane, fi: u32, body: PlanRect) {
    for pu in [-1.22_f64, -0.44, 0.44, 1.22] {
        if pu.abs() <= face.half_w - 0.12 {
            b.facade_box(
                MaterialSlot::ConcretePanel,
                face,
                Vec3::new(pu, 2.66, 0.09),
                Vec3::new(0.11, 2.12, 0.09),
            );
        }
    }
    for (bi, wu) in [-0.82_f64, 0.0, 0.82].into_iter().enumerate() {
        let glass = if (bi + usize::try_from(fi).unwrap_or(0)).is_multiple_of(2) {
            MaterialSlot::WindowClub
        } else {
            MaterialSlot::WindowLit
        };
        b.facade_box(
            MaterialSlot::MetalIron,
            face,
            Vec3::new(wu, 2.86, 0.04),
            Vec3::new(0.26, 1.42, 0.04),
        );
        b.facade_box(
            glass,
            face,
            Vec3::new(wu, 2.86, 0.068),
            Vec3::new(0.21, 1.34, 0.016),
        );
        for ry in [1.98, 2.64, 3.30, 3.92] {
            b.facade_box(
                MaterialSlot::MetalIron,
                face,
                Vec3::new(wu, ry, 0.082),
                Vec3::new(0.22, 0.016, 0.014),
            );
        }
        b.facade_box(
            MaterialSlot::MetalIron,
            face,
            Vec3::new(wu, 2.86, 0.082),
            Vec3::new(0.016, 1.34, 0.014),
        );
    }
    if fi == 1 {
        let rope_z = body.cz + body.hz + 0.34;
        b.facade_box(
            MaterialSlot::MetalIron,
            face,
            Vec3::new(0.0, 1.42, 0.20),
            Vec3::new(0.68, 0.07, 0.20),
        );
        b.facade_box(
            MaterialSlot::WindowClub,
            face,
            Vec3::new(0.0, 1.34, 0.20),
            Vec3::new(0.56, 0.02, 0.14),
        );
        for sx in [-0.56, -0.24, 0.24, 0.56] {
            b.cylinder(
                MaterialSlot::MetalBrass,
                FrustumSpec {
                    cx: sx,
                    cz: rope_z,
                    y0: 0.0,
                    y1: 0.42,
                    r_bot: 0.035,
                    r_top: 0.022,
                    segs: 6,
                    yaw_offset: 0.0,
                },
            );
        }
        b.tube(
            MaterialSlot::AwningRed,
            &[
                Vec3::new(-0.56, 0.34, rope_z),
                Vec3::new(-0.24, 0.28, rope_z),
            ],
            0.018,
            5,
        );
        b.tube(
            MaterialSlot::AwningRed,
            &[Vec3::new(0.24, 0.28, rope_z), Vec3::new(0.56, 0.34, rope_z)],
            0.018,
            5,
        );
    }
}

/// Builds `heizwerk`: brick boiler hall with twin `9.2 m` red-and-white striped chimneys & pipes.
#[must_use]
pub fn build_heizwerk() -> BuiltMesh {
    let mut b = ForgeBuilder::new("heizwerk");
    let hall = PlanRect::at(-0.22, 0.24, 1.32, 1.18);
    let style = FacadeStyle {
        wall: MaterialSlot::BrickRed,
        trim: MaterialSlot::StonePlinth,
        frame: MaterialSlot::MetalIron,
        win_lit: MaterialSlot::WindowLit,
        win_dark: MaterialSlot::WindowDark,
    };

    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        PlanRect::centered(1.78, 1.78),
        0.0,
        0.08,
        0.08,
    );
    b.stepped_plinth(MaterialSlot::StonePlinth, hall, 0.50);
    b.rect_box(
        MaterialSlot::WindowDark,
        hall.expand(-0.22, -0.22),
        0.54,
        3.58,
    );
    b.cornice_band(MaterialSlot::StonePlinth, hall, 3.62, 0.14, 0.08);

    for (idx, face) in rect_facades(hall).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        b.pierced_window_grid(
            face,
            style,
            WindowGridSpec {
                y_bot: 0.50,
                y_top: 3.62,
                cols: if fi < 2 { 3 } else { 2 },
                rows: 2,
                win_hw: 0.22,
                win_hh: 0.42,
                seed: 1201,
            },
            fi,
            diorama_window_cfg(),
        );
    }

    b.gable_roof(
        MaterialSlot::RoofSlate,
        MaterialSlot::MetalIron,
        hall,
        3.76,
        1.48,
        true,
    );
    b.rect_box(
        MaterialSlot::MetalIron,
        PlanRect::at(-0.22, 0.24, 0.92, 0.22),
        4.92,
        5.42,
    );

    let bunker = PlanRect::at(1.36, 0.68, 0.36, 0.64);
    b.chamfered_slab(MaterialSlot::ConcretePanel, bunker, 0.08, 1.98, 0.06);
    b.rect_frustum(
        MaterialSlot::MetalIron,
        bunker.expand(-0.04, -0.04),
        bunker.expand(-0.16, -0.16),
        1.98,
        2.28,
    );

    for pz in [-0.46, -0.14, 0.18] {
        b.tube(
            MaterialSlot::MetalCopper,
            &[
                Vec3::new(1.10, 1.25, pz),
                Vec3::new(1.52, 1.25, pz),
                Vec3::new(1.52, 2.85, pz),
                Vec3::new(1.08, 2.85, pz),
            ],
            0.055,
            6,
        );
    }
    b.tube(
        MaterialSlot::MetalCopper,
        &[Vec3::new(1.52, 2.05, -0.68), Vec3::new(1.52, 2.05, 0.38)],
        0.095,
        8,
    );

    for cx in [-0.96, 0.28] {
        add_striped_chimney(&mut b, cx, -1.24, 9.20);
    }
    b.finish(1.2, 0.50)
}

fn add_striped_chimney(b: &mut ForgeBuilder, cx: f64, cz: f64, top_y: f64) {
    let base = PlanRect::at(cx, cz, 0.40, 0.40);
    b.chamfered_slab(MaterialSlot::BrickDark, base, 0.08, 1.95, 0.08);
    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        base.expand(0.05, 0.05),
        1.95,
        2.12,
        0.08,
    );
    let bands: u32 = 8;
    let start_y = 2.12;
    let step = (top_y - start_y) / f64::from(bands);
    for i in 0..bands {
        let t0 = f64::from(i) / f64::from(bands);
        let t1 = f64::from(i + 1) / f64::from(bands);
        let y0 = start_y + f64::from(i) * step;
        let y1 = y0 + step;
        let r0 = 0.34 - t0 * 0.14;
        let r1 = 0.34 - t1 * 0.14;
        let mat = if i < 3 {
            MaterialSlot::BrickRed
        } else if i % 2 == 0 {
            MaterialSlot::PlasterWhite
        } else {
            MaterialSlot::AwningRed
        };
        b.cylinder(
            mat,
            FrustumSpec {
                cx,
                cz,
                y0,
                y1,
                r_bot: r0,
                r_top: r1,
                segs: 8,
                yaw_offset: 0.0,
            },
        );
    }
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx,
            cz,
            y0: top_y,
            y1: top_y + 0.14,
            r_bot: 0.24,
            r_top: 0.26,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
}

/// Builds `polizeiwache`: crisp limestone-and-navy civic precinct with beacon dome and flagpole.
#[must_use]
pub fn build_polizeiwache() -> BuiltMesh {
    let mut b = ForgeBuilder::new("polizeiwache");
    let body = PlanRect::centered(1.46, 1.34);
    let style = FacadeStyle {
        wall: MaterialSlot::PlasterLimestone,
        trim: MaterialSlot::TrimCream,
        frame: MaterialSlot::PoliceNavy,
        win_lit: MaterialSlot::WindowLit,
        win_dark: MaterialSlot::WindowDark,
    };

    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        PlanRect::centered(1.76, 1.76),
        0.0,
        0.06,
        0.08,
    );
    b.stepped_plinth(MaterialSlot::StonePlinth, body, 0.44);
    b.rect_box(
        MaterialSlot::WindowDark,
        body.expand(-0.22, -0.22),
        0.48,
        3.80,
    );
    b.cornice_band(MaterialSlot::PoliceNavy, body, 1.62, 0.16, 0.08);
    b.cornice_band(MaterialSlot::TrimCream, body, 3.84, 0.18, 0.10);

    for (idx, face) in rect_facades(body).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        add_police_ground_face(&mut b, face, fi);
        b.pierced_window_grid(
            face,
            style,
            WindowGridSpec {
                y_bot: 1.78,
                y_top: 3.84,
                cols: 3,
                rows: 2,
                win_hw: 0.21,
                win_hh: 0.28,
                seed: 1312,
            },
            fi,
            diorama_window_cfg(),
        );
    }

    b.hip_roof(
        MaterialSlot::RoofSlate,
        MaterialSlot::TrimCream,
        body,
        4.02,
        0.78,
    );
    b.cylinder(
        MaterialSlot::MetalBrass,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 4.74,
            y1: 5.00,
            r_bot: 0.24,
            r_top: 0.20,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.ellipsoid(
        MaterialSlot::WindowBeacon,
        Vec3::new(0.0, 5.14, 0.0),
        Vec3::new(0.18, 0.20, 0.18),
        5,
        8,
    );
    b.cylinder(
        MaterialSlot::MetalSteel,
        FrustumSpec {
            cx: -1.48,
            cz: 1.48,
            y0: 0.0,
            y1: 5.85,
            r_bot: 0.036,
            r_top: 0.018,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
    b.rect_box(
        MaterialSlot::PoliceNavy,
        PlanRect::at(-1.20, 1.48, 0.26, 0.018),
        5.44,
        5.76,
    );
    b.rect_box(
        MaterialSlot::TrimCream,
        PlanRect::at(-1.20, 1.48, 0.26, 0.022),
        5.56,
        5.64,
    );
    b.finish(1.0, 0.54)
}

fn add_police_ground_face(b: &mut ForgeBuilder, face: FacadePlane, fi: u32) {
    if fi == 1 {
        b.facade_box(
            MaterialSlot::PlasterLimestone,
            face,
            Vec3::new(0.0, 1.03, -0.04),
            Vec3::new(face.half_w, 0.59, 0.06),
        );
        b.facade_box(
            MaterialSlot::PoliceNavy,
            face,
            Vec3::new(0.0, 0.72, 0.02),
            Vec3::new(0.72, 0.66, 0.03),
        );
        b.facade_box(
            MaterialSlot::MetalIron,
            face,
            Vec3::new(0.0, 0.72, 0.04),
            Vec3::new(0.64, 0.58, 0.015),
        );
        for sy in [0.34, 0.62, 0.90, 1.16] {
            b.facade_box(
                MaterialSlot::MetalSteel,
                face,
                Vec3::new(0.0, sy, 0.052),
                Vec3::new(0.60, 0.02, 0.01),
            );
        }
        b.facade_box(
            MaterialSlot::TrimCream,
            face,
            Vec3::new(0.0, 1.44, 0.07),
            Vec3::new(0.78, 0.08, 0.07),
        );
        return;
    }
    let glass = if fi == 0 {
        MaterialSlot::WindowLit
    } else {
        MaterialSlot::WindowDark
    };
    b.ground_arcade(
        face,
        MaterialSlot::PlasterLimestone,
        glass,
        ArcadeSpec {
            y0: 0.44,
            height: 1.18,
            bays: 3,
        },
    );
    if fi == 0 {
        b.facade_box(
            MaterialSlot::PoliceNavy,
            face,
            Vec3::new(0.0, 1.50, 0.20),
            Vec3::new(0.58, 0.07, 0.20),
        );
    }
}
