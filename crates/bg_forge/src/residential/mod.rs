//! Residential Berlin diorama buildings: Altbauten, Plattenbauten, and merged superblocks.

pub mod superblocks;

pub use superblocks::{build_superblock_2x1, build_superblock_2x2};

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{
        ArcadeSpec, BalconySpec, BuiltMesh, ChimneySpec, DormerSpec, FacadePlane, FacadeStyle,
        ForgeBuilder, FrustumSpec, PenthouseSpec, PlanRect, WindowGridSpec,
        add_curtain_wall_penthouse, add_geranium_box, add_pergola, diorama_window_cfg,
        rect_facades, slim_window_cfg, symmetric_corners,
    },
    ids::MaterialSlot,
};

pub(super) const fn altbau_style(
    wall: MaterialSlot,
    trim: MaterialSlot,
    frame: MaterialSlot,
) -> FacadeStyle {
    FacadeStyle {
        wall,
        trim,
        frame,
        win_lit: MaterialSlot::WindowLit,
        win_dark: MaterialSlot::WindowDark,
    }
}

/// Builds `altbau_a`: warm ochre-sand 5-floor Gründerzeit tenement with terracotta mansard roof.
#[must_use]
pub fn build_altbau_a() -> BuiltMesh {
    let mut b = ForgeBuilder::new("altbau_a");
    let body = PlanRect::centered(1.62, 1.62);
    let style = altbau_style(
        MaterialSlot::PlasterOchre,
        MaterialSlot::TrimCream,
        MaterialSlot::TrimCream,
    );

    b.stepped_plinth(MaterialSlot::StonePlinth, body, 0.42);
    b.rect_box(
        MaterialSlot::WindowDark,
        body.expand(-0.22, -0.22),
        0.46,
        4.74,
    );
    b.cornice_band(MaterialSlot::TrimCream, body, 1.38, 0.14, 0.09);
    b.cornice_band(MaterialSlot::TrimCream, body, 3.10, 0.09, 0.06);
    b.cornice_band(MaterialSlot::TrimCream, body, 4.78, 0.20, 0.12);
    add_corner_pilasters(&mut b, body, 0.42, 4.78, MaterialSlot::TrimCream, 0.10);

    let faces = rect_facades(body);
    let grid = WindowGridSpec {
        y_bot: 1.52,
        y_top: 4.78,
        cols: 3,
        rows: 4,
        win_hw: 0.22,
        win_hh: 0.27,
        seed: 101,
    };
    for (idx, face) in faces.into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        let glass = if fi < 2 {
            MaterialSlot::WindowLit
        } else {
            MaterialSlot::WindowDark
        };
        b.ground_arcade(
            face,
            MaterialSlot::StonePlinth,
            glass,
            ArcadeSpec {
                y0: 0.42,
                height: 0.96,
                bays: 3,
            },
        );
        b.pierced_window_grid(face, style, grid, fi, diorama_window_cfg());
        add_altbau_a_face_trim(&mut b, face, fi);
    }

    b.mansard_roof(
        MaterialSlot::RoofClay,
        MaterialSlot::RoofSlate,
        body,
        4.98,
        1.18,
    );
    b.chimney(
        MaterialSlot::BrickRed,
        MaterialSlot::StonePlinth,
        ChimneySpec {
            cx: -0.58,
            cz: -0.32,
            y0: 5.80,
            y1: 6.38,
            half_w: 0.14,
        },
    );
    b.chimney(
        MaterialSlot::BrickRed,
        MaterialSlot::StonePlinth,
        ChimneySpec {
            cx: 0.58,
            cz: 0.34,
            y0: 5.80,
            y1: 6.34,
            half_w: 0.13,
        },
    );
    b.finish(1.2, 0.52)
}

fn add_altbau_a_face_trim(b: &mut ForgeBuilder, face: FacadePlane, fi: u32) {
    if fi < 2 {
        for y in [2.36, 3.98] {
            b.balcony(
                face,
                MaterialSlot::TrimCream,
                MaterialSlot::MetalIron,
                BalconySpec {
                    lat_u: 0.0,
                    y,
                    width: 0.88,
                    depth: 0.19,
                    balusters: 5,
                },
            );
            add_geranium_box(b, face, 0.0, y + 0.045, 0.54, 0.14);
        }
        for u in [-0.72, 0.72] {
            b.dormer(
                face,
                DormerSpec {
                    lat_u: u,
                    y_base: 5.10,
                    out_offset: -0.06,
                    width: 0.46,
                    height: 0.39,
                    depth: 0.56,
                    wall: MaterialSlot::TrimCream,
                    roof: MaterialSlot::RoofSlate,
                    trim: MaterialSlot::TrimCream,
                    lit: (fi == 0 && u < 0.0) || (fi == 1 && u > 0.0),
                },
            );
        }
    } else {
        b.dormer(
            face,
            DormerSpec {
                lat_u: 0.0,
                y_base: 5.10,
                out_offset: -0.06,
                width: 0.48,
                height: 0.39,
                depth: 0.56,
                wall: MaterialSlot::TrimCream,
                roof: MaterialSlot::RoofSlate,
                trim: MaterialSlot::TrimCream,
                lit: fi == 2,
            },
        );
    }
}

/// Builds `altbau_b`: dusty rose-terracotta 5-floor tenement with slate hip roof and bay *Erker*.
#[must_use]
pub fn build_altbau_b() -> BuiltMesh {
    let mut b = ForgeBuilder::new("altbau_b");
    let body = PlanRect::centered(1.56, 1.56);
    let style = altbau_style(
        MaterialSlot::PlasterRose,
        MaterialSlot::TrimCream,
        MaterialSlot::TrimCream,
    );

    b.stepped_plinth(MaterialSlot::StonePlinth, body, 0.46);
    b.rect_box(
        MaterialSlot::WindowDark,
        body.expand(-0.22, -0.22),
        0.50,
        5.06,
    );
    b.cornice_band(MaterialSlot::TrimCream, body, 1.44, 0.14, 0.09);
    b.cornice_band(MaterialSlot::TrimCream, body, 5.10, 0.20, 0.12);
    add_corner_pilasters(&mut b, body, 0.46, 5.10, MaterialSlot::TrimCream, 0.10);

    let faces = rect_facades(body);
    let grid = WindowGridSpec {
        y_bot: 1.58,
        y_top: 5.10,
        cols: 3,
        rows: 4,
        win_hw: 0.21,
        win_hh: 0.28,
        seed: 202,
    };
    for (idx, face) in faces.into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        b.ground_arcade(
            face,
            MaterialSlot::StonePlinth,
            if fi == 1 || fi == 3 {
                MaterialSlot::WindowLit
            } else {
                MaterialSlot::WindowDark
            },
            ArcadeSpec {
                y0: 0.46,
                height: 0.98,
                bays: 3,
            },
        );
        b.pierced_window_grid(face, style, grid, fi, diorama_window_cfg());
        if fi < 2 {
            add_erker_bay(&mut b, face, MaterialSlot::PlasterRose, fi == 0);
            add_geranium_box(&mut b, face, 0.0, 2.68, 0.56, 0.14);
        } else {
            b.dormer(
                face,
                DormerSpec {
                    lat_u: 0.0,
                    y_base: 5.42,
                    out_offset: -0.18,
                    width: 0.48,
                    height: 0.46,
                    depth: 0.58,
                    wall: MaterialSlot::TrimCream,
                    roof: MaterialSlot::RoofSlate,
                    trim: MaterialSlot::TrimCream,
                    lit: fi == 3,
                },
            );
        }
    }

    b.hip_roof(
        MaterialSlot::RoofSlate,
        MaterialSlot::TrimCream,
        body,
        5.30,
        1.24,
    );
    b.chimney(
        MaterialSlot::BrickRed,
        MaterialSlot::StonePlinth,
        ChimneySpec {
            cx: 0.52,
            cz: -0.30,
            y0: 5.95,
            y1: 6.72,
            half_w: 0.14,
        },
    );
    b.chimney(
        MaterialSlot::BrickRed,
        MaterialSlot::StonePlinth,
        ChimneySpec {
            cx: -0.52,
            cz: 0.30,
            y0: 5.95,
            y1: 6.66,
            half_w: 0.13,
        },
    );
    b.finish(1.2, 0.52)
}

fn add_erker_bay(b: &mut ForgeBuilder, face: FacadePlane, wall: MaterialSlot, lit_even: bool) {
    let hw = 0.44;
    let depth = 0.28;
    b.facade_box(
        MaterialSlot::TrimCream,
        face,
        Vec3::new(0.0, 1.62, depth * 0.45),
        Vec3::new(hw - 0.06, 0.12, depth * 0.45),
    );
    b.facade_box(
        wall,
        face,
        Vec3::new(0.0, 3.40, depth * 0.5),
        Vec3::new(hw, 1.65, depth * 0.5),
    );
    for floor in 0..4_u32 {
        let yc = f64::from(floor).mul_add(0.80, 2.12);
        let lit = (floor % 2 == 0) == lit_even;
        let win = if lit {
            MaterialSlot::WindowLit
        } else {
            MaterialSlot::WindowDark
        };
        for u in [-0.18, 0.18] {
            b.facade_box(
                win,
                face,
                Vec3::new(u, yc, depth + 0.008),
                Vec3::new(0.12, 0.24, 0.015),
            );
            b.facade_box(
                MaterialSlot::TrimCream,
                face,
                Vec3::new(u, yc - 0.26, depth + 0.025),
                Vec3::new(0.15, 0.025, 0.03),
            );
        }
    }
    b.facade_box(
        MaterialSlot::RoofSlate,
        face,
        Vec3::new(0.0, 5.10, depth * 0.52),
        Vec3::new(hw + 0.06, 0.05, depth * 0.58),
    );
    b.facade_box(
        MaterialSlot::RoofSlate,
        face,
        Vec3::new(0.0, 5.205, depth * 0.42),
        Vec3::new(hw * 0.62, 0.055, depth * 0.42),
    );
    b.facade_box(
        wall,
        face,
        Vec3::new(0.0, 5.61, -0.04),
        Vec3::new(hw * 0.92, 0.19, 0.10),
    );
    b.facade_box(
        MaterialSlot::TrimCream,
        face,
        Vec3::new(0.0, 5.84, -0.03),
        Vec3::new(hw * 0.64, 0.09, 0.12),
    );
}

/// Builds `altbau_c`: muted Berlin sage-mint 4-floor corner-chamfer tenement with arched entrance.
#[must_use]
pub fn build_altbau_c() -> BuiltMesh {
    let mut b = ForgeBuilder::new("altbau_c");
    let body = PlanRect::centered(1.60, 1.60);
    let style = altbau_style(
        MaterialSlot::PlasterMint,
        MaterialSlot::TrimCream,
        MaterialSlot::TrimCream,
    );

    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        body.expand(0.07, 0.07),
        0.0,
        0.42,
        0.22,
    );
    b.rect_box(
        MaterialSlot::WindowDark,
        body.expand(-0.22, -0.22),
        0.46,
        4.22,
    );
    b.cornice_band(MaterialSlot::TrimCream, body, 1.34, 0.14, 0.09);
    b.cornice_band(MaterialSlot::TrimCream, body, 4.26, 0.20, 0.12);
    add_corner_pilasters(
        &mut b,
        body.expand(-0.02, -0.02),
        0.42,
        4.26,
        MaterialSlot::TrimCream,
        0.14,
    );

    let faces = rect_facades(body);
    let grid = WindowGridSpec {
        y_bot: 1.48,
        y_top: 4.26,
        cols: 3,
        rows: 3,
        win_hw: 0.20,
        win_hh: 0.28,
        seed: 303,
    };
    for (idx, face) in faces.into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        b.pierced_window_grid(face, style, grid, fi, diorama_window_cfg());
        add_altbau_c_face_trim(&mut b, face, fi);
    }

    b.mansard_roof(
        MaterialSlot::RoofClay,
        MaterialSlot::TrimCream,
        body,
        4.46,
        1.12,
    );
    b.chimney(
        MaterialSlot::BrickRed,
        MaterialSlot::StonePlinth,
        ChimneySpec {
            cx: -0.46,
            cz: 0.36,
            y0: 5.24,
            y1: 5.78,
            half_w: 0.14,
        },
    );
    b.finish(1.2, 0.52)
}

fn add_altbau_c_face_trim(b: &mut ForgeBuilder, face: FacadePlane, fi: u32) {
    if fi < 2 {
        add_arched_entrance(b, face);
        b.dormer(
            face,
            DormerSpec {
                lat_u: 0.0,
                y_base: 4.56,
                out_offset: -0.08,
                width: 0.50,
                height: 0.44,
                depth: 0.56,
                wall: MaterialSlot::TrimCream,
                roof: MaterialSlot::RoofClay,
                trim: MaterialSlot::TrimCream,
                lit: fi == 1,
            },
        );
    } else {
        b.ground_arcade(
            face,
            MaterialSlot::StonePlinth,
            MaterialSlot::WindowLit,
            ArcadeSpec {
                y0: 0.42,
                height: 0.92,
                bays: 2,
            },
        );
        b.balcony(
            face,
            MaterialSlot::TrimCream,
            MaterialSlot::MetalIron,
            BalconySpec {
                lat_u: 0.0,
                y: 2.38,
                width: 0.92,
                depth: 0.24,
                balusters: 5,
            },
        );
    }
}

fn add_arched_entrance(b: &mut ForgeBuilder, face: FacadePlane) {
    b.facade_box(
        MaterialSlot::StonePlinth,
        face,
        Vec3::new(0.0, 0.88, -0.04),
        Vec3::new(face.half_w - 0.12, 0.46, 0.06),
    );
    for sgn in [-1.0_f64, 1.0_f64] {
        b.facade_box(
            MaterialSlot::TrimCream,
            face,
            Vec3::new(sgn * 0.40, 0.64, 0.08),
            Vec3::new(0.09, 0.60, 0.10),
        );
        b.facade_box(
            MaterialSlot::WindowDark,
            face,
            Vec3::new(sgn * 0.96, 0.88, 0.02),
            Vec3::new(0.22, 0.28, 0.02),
        );
    }
    b.facade_box(
        MaterialSlot::WoodOak,
        face,
        Vec3::new(0.0, 0.54, 0.01),
        Vec3::new(0.29, 0.50, 0.03),
    );
    b.facade_box(
        MaterialSlot::WindowLit,
        face,
        Vec3::new(0.0, 1.10, 0.02),
        Vec3::new(0.26, 0.14, 0.02),
    );
    b.facade_box(
        MaterialSlot::TrimCream,
        face,
        Vec3::new(0.0, 1.30, 0.09),
        Vec3::new(0.42, 0.07, 0.11),
    );
    b.facade_box(
        MaterialSlot::TrimCream,
        face,
        Vec3::new(0.0, 1.40, 0.09),
        Vec3::new(0.24, 0.06, 0.11),
    );
}

/// Builds `altbau_lux`: renovated alabaster-cream and brass tenement with glass penthouse setback.
#[must_use]
pub fn build_altbau_lux() -> BuiltMesh {
    let mut b = ForgeBuilder::new("altbau_lux");
    let body = PlanRect::centered(1.62, 1.62);
    let style = altbau_style(
        MaterialSlot::PlasterCream,
        MaterialSlot::TrimCream,
        MaterialSlot::MetalBrass,
    );

    b.stepped_plinth(MaterialSlot::StonePlinth, body, 0.44);
    b.cornice_band(MaterialSlot::MetalBrass, body, 0.44, 0.08, 0.08);
    b.rect_box(
        MaterialSlot::WindowDark,
        body.expand(-0.22, -0.22),
        0.56,
        5.00,
    );
    b.cornice_band(MaterialSlot::MetalBrass, body, 1.46, 0.12, 0.09);
    b.cornice_band(MaterialSlot::TrimCream, body, 5.04, 0.18, 0.12);
    b.cornice_band(MaterialSlot::StonePlinth, body, 5.22, 0.08, 0.14);
    add_corner_pilasters(&mut b, body, 0.52, 5.04, MaterialSlot::MetalBrass, 0.08);

    let faces = rect_facades(body);
    let grid = WindowGridSpec {
        y_bot: 1.58,
        y_top: 5.04,
        cols: 3,
        rows: 4,
        win_hw: 0.23,
        win_hh: 0.29,
        seed: 404,
    };
    for (idx, face) in faces.into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        b.ground_arcade(
            face,
            MaterialSlot::PlasterLimestone,
            MaterialSlot::WindowLit,
            ArcadeSpec {
                y0: 0.52,
                height: 0.94,
                bays: 3,
            },
        );
        b.pierced_window_grid(face, style, grid, fi, diorama_window_cfg());
        if fi < 2 {
            for y in [2.44, 4.18] {
                b.balcony(
                    face,
                    MaterialSlot::PlasterWhite,
                    MaterialSlot::MetalBrass,
                    BalconySpec {
                        lat_u: 0.0,
                        y,
                        width: 1.32,
                        depth: 0.19,
                        balusters: 6,
                    },
                );
                let z_pos = if fi == 0 {
                    -(body.hz + 0.14)
                } else {
                    body.hz + 0.14
                };
                b.planter_box(
                    PlanRect::at(0.0, z_pos, 0.36, 0.065),
                    y + 0.045,
                    0.12,
                    MaterialSlot::WoodOak,
                );
            }
        }
    }

    add_altbau_lux_penthouse(&mut b, body);
    b.finish(1.2, 0.54)
}

fn add_altbau_lux_penthouse(b: &mut ForgeBuilder, body: PlanRect) {
    b.rect_box(MaterialSlot::RoofTar, body.expand(-0.09, -0.09), 5.30, 5.35);
    b.parapet(
        MaterialSlot::PlasterWhite,
        MaterialSlot::StonePlinth,
        body,
        5.30,
        0.30,
    );
    for pt in symmetric_corners(1.34, 1.34) {
        b.planter_box(
            PlanRect::at(pt.x, pt.z, 0.18, 0.18),
            5.35,
            0.18,
            MaterialSlot::WoodOak,
        );
    }
    b.mini_tree(1.18, 1.18, 5.35, 0.56);
    add_pergola(b, PlanRect::at(-0.92, 1.24, 0.42, 0.22), 5.35, 0.68, 4);
    add_curtain_wall_penthouse(
        b,
        PenthouseSpec {
            rect: PlanRect::at(0.0, -0.08, 1.08, 1.02),
            y_bot: 5.35,
            y_top: 7.04,
            bays_x: 4,
            bays_z: 4,
            pier_mat: MaterialSlot::PlasterWhite,
            mullion_mat: MaterialSlot::MetalBrass,
            fascia_mat: MaterialSlot::PlasterWhite,
            seed: 443,
        },
    );
}

/// Builds `plattenbau`: iconic East Berlin 6-floor prefabricated concrete slab block.
#[must_use]
pub fn build_plattenbau() -> BuiltMesh {
    let mut b = ForgeBuilder::new("plattenbau");
    let body = PlanRect::centered(1.62, 1.46);
    let style = altbau_style(
        MaterialSlot::ConcretePanel,
        MaterialSlot::StonePlinth,
        MaterialSlot::MetalIron,
    );

    b.stepped_plinth(MaterialSlot::StonePlinth, body, 0.42);
    b.rect_box(
        MaterialSlot::WindowDark,
        body.expand(-0.22, -0.22),
        0.38,
        6.52,
    );

    let faces = rect_facades(body);
    for (idx, face) in faces.into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        let cols = if fi < 2 { 4 } else { 3 };
        b.pierced_window_grid(
            face,
            style,
            WindowGridSpec {
                y_bot: 0.42,
                y_top: 6.54,
                cols,
                rows: 6,
                win_hw: 0.22,
                win_hh: 0.24,
                seed: 505,
            },
            fi,
            slim_window_cfg(),
        );
        add_panel_seams(&mut b, face, 0.42, 6.54, cols, 6, MaterialSlot::StonePlinth);
        if fi < 2 {
            b.facade_box(
                MaterialSlot::ConcretePanel,
                face,
                Vec3::new(0.0, 0.96, 0.20),
                Vec3::new(0.48, 0.05, 0.22),
            );
            for row in 1..6_u32 {
                let y = f64::from(row).mul_add(1.02, 0.42);
                for u in [-0.92, 0.92] {
                    let accent = if (row + fi) % 3 == 0 {
                        MaterialSlot::AwningSage
                    } else {
                        MaterialSlot::ConcretePanel
                    };
                    add_loggia_box(&mut b, face, u, y, 0.56, 0.24, accent);
                }
            }
        }
    }

    b.rect_box(MaterialSlot::RoofTar, body, 6.48, 6.58);
    b.parapet(
        MaterialSlot::ConcretePanel,
        MaterialSlot::StonePlinth,
        body,
        6.58,
        0.24,
    );
    let lift = PlanRect::at(0.0, -0.18, 0.52, 0.44);
    b.chamfered_slab(MaterialSlot::ConcretePanel, lift, 6.58, 7.22, 0.05);
    b.rect_box(
        MaterialSlot::StonePlinth,
        lift.expand(0.04, 0.04),
        7.22,
        7.28,
    );
    for ax in [-0.88, 0.92] {
        b.cylinder(
            MaterialSlot::MetalIron,
            FrustumSpec {
                cx: ax,
                cz: 0.24,
                y0: 6.58,
                y1: 7.72,
                r_bot: 0.024,
                r_top: 0.014,
                segs: 5,
                yaw_offset: 0.0,
            },
        );
        b.rect_box(
            MaterialSlot::MetalSteel,
            PlanRect::at(ax, 0.24, 0.22, 0.016),
            7.48,
            7.51,
        );
    }
    b.finish(1.2, 0.50)
}

/// Builds `plattenbau_lux`: insulated modernist slab with timber-slat fins and green rooftop deck.
#[must_use]
pub fn build_plattenbau_lux() -> BuiltMesh {
    let mut b = ForgeBuilder::new("plattenbau_lux");
    let body = PlanRect::centered(1.62, 1.50);
    let style = altbau_style(
        MaterialSlot::PlasterWhite,
        MaterialSlot::PlasterMuted,
        MaterialSlot::MetalIron,
    );

    b.stepped_plinth(MaterialSlot::PlasterLimestone, body, 0.40);
    b.rect_box(
        MaterialSlot::WindowDark,
        body.expand(-0.22, -0.22),
        0.44,
        6.80,
    );
    b.cornice_band(MaterialSlot::PlasterMuted, body, 1.38, 0.12, 0.07);
    b.cornice_band(MaterialSlot::WoodOak, body, 6.84, 0.14, 0.09);

    let faces = rect_facades(body);
    for (idx, face) in faces.into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        let cols = if fi < 2 { 4 } else { 3 };
        b.ground_arcade(
            face,
            MaterialSlot::PlasterLimestone,
            MaterialSlot::WindowLit,
            ArcadeSpec {
                y0: 0.40,
                height: 0.98,
                bays: cols,
            },
        );
        b.pierced_window_grid(
            face,
            style,
            WindowGridSpec {
                y_bot: 1.50,
                y_top: 6.84,
                cols,
                rows: 5,
                win_hw: 0.23,
                win_hh: 0.27,
                seed: 606,
            },
            fi,
            slim_window_cfg(),
        );
        if fi < 2 {
            for u in [-1.18, -0.40, 0.40, 1.18] {
                b.facade_box(
                    MaterialSlot::WoodOak,
                    face,
                    Vec3::new(u, 4.18, 0.16),
                    Vec3::new(0.032, 2.66, 0.16),
                );
            }
            for row in 1..5_u32 {
                let y = f64::from(row).mul_add(1.06, 1.50);
                b.balcony(
                    face,
                    MaterialSlot::PlasterWhite,
                    MaterialSlot::MetalBrass,
                    BalconySpec {
                        lat_u: 0.0,
                        y,
                        width: 2.34,
                        depth: 0.19,
                        balusters: 8,
                    },
                );
            }
        }
    }

    add_plattenbau_lux_roof(&mut b, body);
    b.finish(1.2, 0.54)
}

fn add_plattenbau_lux_roof(b: &mut ForgeBuilder, body: PlanRect) {
    b.rect_box(
        MaterialSlot::FoliageDark,
        body.expand(-0.09, -0.09),
        6.98,
        7.03,
    );
    b.parapet(
        MaterialSlot::PlasterWhite,
        MaterialSlot::WoodOak,
        body,
        6.98,
        0.28,
    );
    for pt in symmetric_corners(1.24, 1.12) {
        b.planter_box(
            PlanRect::at(pt.x, pt.z, 0.22, 0.18),
            7.03,
            0.18,
            MaterialSlot::WoodOak,
        );
    }
    b.mini_tree(-1.12, 0.0, 7.03, 0.52);
    add_curtain_wall_penthouse(
        b,
        PenthouseSpec {
            rect: PlanRect::at(0.16, 0.0, 0.88, 0.76),
            y_bot: 7.03,
            y_top: 7.92,
            bays_x: 4,
            bays_z: 3,
            pier_mat: MaterialSlot::PlasterWhite,
            mullion_mat: MaterialSlot::MetalIron,
            fascia_mat: MaterialSlot::PlasterWhite,
            seed: 641,
        },
    );
    add_pergola(b, PlanRect::at(-1.08, 0.68, 0.34, 0.42), 7.03, 0.74, 4);
}

fn add_corner_pilasters(
    b: &mut ForgeBuilder,
    rect: PlanRect,
    y0: f64,
    y1: f64,
    mat: MaterialSlot,
    hw: f64,
) {
    for sx in [-1.0_f64, 1.0_f64] {
        for sz in [-1.0_f64, 1.0_f64] {
            b.rect_box(
                mat,
                PlanRect::at(
                    sx.mul_add(rect.hx - hw * 0.45, rect.cx),
                    sz.mul_add(rect.hz - hw * 0.45, rect.cz),
                    hw,
                    hw,
                ),
                y0 + 0.03,
                y1 - 0.03,
            );
        }
    }
}

fn add_panel_seams(
    b: &mut ForgeBuilder,
    face: FacadePlane,
    y_bot: f64,
    y_top: f64,
    cols: u32,
    rows: u32,
    mat: MaterialSlot,
) {
    let span_y = y_top - y_bot;
    let step_y = span_y / f64::from(rows.max(1));
    for r in 1..rows {
        let y = f64::from(r).mul_add(step_y, y_bot);
        b.facade_box(
            mat,
            face,
            Vec3::new(0.0, y, 0.012),
            Vec3::new(face.half_w, 0.018, 0.014),
        );
    }
    let span_w = face.half_w * 2.0;
    let step_u = span_w / f64::from(cols.max(1));
    for c in 1..cols {
        let u = f64::from(c).mul_add(step_u, -face.half_w);
        b.facade_box(
            mat,
            face,
            Vec3::new(u, y_bot + span_y * 0.5, 0.012),
            Vec3::new(0.016, span_y * 0.5, 0.014),
        );
    }
}

fn add_loggia_box(
    b: &mut ForgeBuilder,
    face: FacadePlane,
    lat_u: f64,
    y: f64,
    width: f64,
    depth: f64,
    panel: MaterialSlot,
) {
    let hw = width * 0.5;
    let hd = depth * 0.5;
    b.facade_box(
        MaterialSlot::ConcretePanel,
        face,
        Vec3::new(lat_u, y, hd),
        Vec3::new(hw, 0.05, hd),
    );
    b.facade_box(
        panel,
        face,
        Vec3::new(lat_u, y + 0.16, depth - 0.02),
        Vec3::new(hw, 0.12, 0.025),
    );
    b.facade_box(
        MaterialSlot::MetalIron,
        face,
        Vec3::new(lat_u, y + 0.29, depth - 0.02),
        Vec3::new(hw + 0.01, 0.016, 0.018),
    );
}
