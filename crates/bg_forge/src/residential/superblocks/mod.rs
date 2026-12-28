//! Merged luxury Berlin `2x1` and `2x2` *Luxus-Quartier* superblocks.

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{
        ArcadeSpec, BalconySpec, BuiltMesh, ForgeBuilder, PenthouseSpec, PlanRect, WindowGridSpec,
        add_curtain_wall_penthouse, add_pergola, diorama_window_cfg, rect_facades, slim_window_cfg,
        symmetric_corners,
    },
    ids::MaterialSlot,
};

use super::altbau_style;

/// Builds `superblock_2x1`: merged twin-wing luxury limestone and warm-brick courtyard block.
#[must_use]
pub fn build_superblock_2x1() -> BuiltMesh {
    let mut b = ForgeBuilder::new("superblock_2x1");
    let full = PlanRect::centered(3.52, 1.54);
    let west = PlanRect::at(-2.04, 0.0, 1.48, 1.54);
    let east = PlanRect::at(2.04, 0.0, 1.48, 1.54);

    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        full.expand(0.14, 0.14),
        0.0,
        0.12,
        0.10,
    );
    add_superblock_2x1_wing(&mut b, west, 701);
    add_superblock_2x1_wing(&mut b, east, 733);

    let link = PlanRect::centered(0.56, 1.12);
    b.rect_box(
        MaterialSlot::StonePlinth,
        PlanRect::centered(0.49, 1.04),
        0.12,
        0.16,
    );
    b.rect_box(
        MaterialSlot::GlassCrown,
        link.expand(-0.02, -0.08),
        0.16,
        6.55,
    );
    for (idx, face) in rect_facades(link).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        if fi >= 2 {
            continue;
        }
        for u in [-0.40, 0.0, 0.40] {
            b.facade_box(
                MaterialSlot::MetalBrass,
                face,
                Vec3::new(u, 3.33, -0.02),
                Vec3::new(0.026, 3.16, 0.05),
            );
        }
        for floor in 1..6_u32 {
            let fy = f64::from(floor).mul_add(0.98, 0.42);
            b.facade_box(
                MaterialSlot::PlasterLimestone,
                face,
                Vec3::new(0.0, fy, -0.02),
                Vec3::new(0.54, 0.06, 0.05),
            );
            if (floor + fi).is_multiple_of(3) {
                b.facade_box(
                    MaterialSlot::WindowLit,
                    face,
                    Vec3::new(0.20, fy + 0.46, -0.07),
                    Vec3::new(0.16, 0.28, 0.012),
                );
            }
        }
    }
    for sz in [-1.36, 1.36] {
        b.chamfered_slab(
            MaterialSlot::MetalBrass,
            PlanRect::at(0.0, sz, 0.52, 0.28),
            1.40,
            1.50,
            0.05,
        );
        b.mini_tree(0.0, sz * 1.06, 0.12, 0.56);
    }

    add_curtain_wall_penthouse(
        &mut b,
        PenthouseSpec {
            rect: PlanRect::centered(2.42, 0.96),
            y_bot: 6.55,
            y_top: 8.20,
            bays_x: 6,
            bays_z: 3,
            pier_mat: MaterialSlot::PlasterLimestone,
            mullion_mat: MaterialSlot::MetalBrass,
            fascia_mat: MaterialSlot::PlasterWhite,
            seed: 751,
        },
    );
    for tx in [-3.08, 3.08] {
        b.mini_tree(tx, 0.0, 6.55, 0.72);
        add_pergola(&mut b, PlanRect::at(tx, 0.86, 0.36, 0.28), 6.55, 0.68, 4);
    }
    b.finish(1.4, 0.52)
}

fn add_superblock_2x1_wing(b: &mut ForgeBuilder, wing: PlanRect, seed_base: u32) {
    b.stepped_plinth_from(MaterialSlot::PlasterLimestone, wing, 0.12, 0.32);
    b.rect_box(
        MaterialSlot::WindowDark,
        wing.expand(-0.22, -0.22),
        0.48,
        6.26,
    );
    b.cornice_band(MaterialSlot::PlasterLimestone, wing, 1.52, 0.14, 0.09);
    b.cornice_band(MaterialSlot::MetalBrass, wing, 4.68, 0.10, 0.08);
    b.cornice_band(MaterialSlot::PlasterLimestone, wing, 6.32, 0.18, 0.12);
    let style_low = altbau_style(
        MaterialSlot::BrickRed,
        MaterialSlot::PlasterLimestone,
        MaterialSlot::MetalIron,
    );
    let style_hi = altbau_style(
        MaterialSlot::PlasterLimestone,
        MaterialSlot::TrimCream,
        MaterialSlot::MetalBrass,
    );
    for (idx, face) in rect_facades(wing).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        b.ground_arcade(
            face,
            MaterialSlot::PlasterLimestone,
            MaterialSlot::WindowLit,
            ArcadeSpec {
                y0: 0.44,
                height: 1.08,
                bays: 3,
            },
        );
        b.pierced_window_grid(
            face,
            style_low,
            WindowGridSpec {
                y_bot: 1.66,
                y_top: 4.68,
                cols: 3,
                rows: 3,
                win_hw: 0.22,
                win_hh: 0.28,
                seed: seed_base,
            },
            fi,
            diorama_window_cfg(),
        );
        b.pierced_window_grid(
            face,
            style_hi,
            WindowGridSpec {
                y_bot: 4.78,
                y_top: 6.32,
                cols: 3,
                rows: 2,
                win_hw: 0.22,
                win_hh: 0.24,
                seed: seed_base + 19,
            },
            fi,
            slim_window_cfg(),
        );
        if fi < 2 {
            b.balcony(
                face,
                MaterialSlot::PlasterCream,
                MaterialSlot::MetalBrass,
                BalconySpec {
                    lat_u: 0.0,
                    y: 3.68,
                    width: 1.44,
                    depth: 0.24,
                    balusters: 6,
                },
            );
        }
    }
    b.rect_box(MaterialSlot::RoofTar, wing.expand(-0.09, -0.09), 6.50, 6.55);
    b.parapet(
        MaterialSlot::PlasterLimestone,
        MaterialSlot::StonePlinth,
        wing,
        6.50,
        0.28,
    );
}

/// Builds `superblock_2x2`: flagship grand perimeter block with sunken green courtyard & crowns.
#[must_use]
pub fn build_superblock_2x2() -> BuiltMesh {
    let mut b = ForgeBuilder::new("superblock_2x2");
    let outer = PlanRect::centered(3.52, 3.52);

    b.chamfered_slab(
        MaterialSlot::StonePlinth,
        outer.expand(0.14, 0.14),
        0.0,
        0.10,
        0.12,
    );
    let north = PlanRect::at(0.0, -2.54, 3.50, 0.96);
    let south = PlanRect::at(0.0, 2.54, 3.50, 0.96);
    let west = PlanRect::at(-2.54, 0.0, 0.96, 1.48);
    let east = PlanRect::at(2.54, 0.0, 0.96, 1.48);

    for (wi, wing) in [north, south, west, east].into_iter().enumerate() {
        let is_ns = wi < 2;
        let seed_base = 800 + u32::try_from(wi).unwrap_or(0) * 31;
        add_superblock_wing(&mut b, wing, is_ns, seed_base);
    }

    for pt in symmetric_corners(2.62, 2.62) {
        let corner = PlanRect::at(pt.x, pt.z, 0.92, 0.92);
        b.cornice_band(MaterialSlot::StonePlinth, corner, 7.03, 0.16, 0.10);
    }

    add_superblock_courtyard(&mut b);
    add_superblock_crowns(&mut b);
    b.finish(1.4, 0.52)
}

fn add_superblock_wing(b: &mut ForgeBuilder, wing: PlanRect, is_ns: bool, seed_base: u32) {
    b.stepped_plinth_from(MaterialSlot::PlasterLimestone, wing, 0.10, 0.32);
    b.rect_box(
        MaterialSlot::WindowDark,
        wing.expand(-0.22, -0.22),
        0.46,
        6.52,
    );
    b.cornice_band(MaterialSlot::PlasterLimestone, wing, 1.60, 0.14, 0.08);
    b.cornice_band(MaterialSlot::MetalBrass, wing, 4.92, 0.10, 0.07);
    b.cornice_band(MaterialSlot::PlasterLimestone, wing, 6.56, 0.18, 0.10);

    let style_mid = altbau_style(
        MaterialSlot::PlasterCream,
        MaterialSlot::PlasterLimestone,
        MaterialSlot::MetalIron,
    );
    let style_top = altbau_style(
        MaterialSlot::PlasterLimestone,
        MaterialSlot::TrimCream,
        MaterialSlot::MetalBrass,
    );
    for (idx, face) in rect_facades(wing).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        if !is_ns && fi < 2 {
            continue;
        }
        let cols: u32 = if is_ns && fi < 2 {
            6
        } else if is_ns {
            2
        } else {
            3
        };
        b.ground_arcade(
            face,
            MaterialSlot::PlasterLimestone,
            MaterialSlot::WindowLit,
            ArcadeSpec {
                y0: 0.42,
                height: 1.18,
                bays: cols,
            },
        );
        b.pierced_window_grid(
            face,
            style_mid,
            WindowGridSpec {
                y_bot: 1.74,
                y_top: 4.92,
                cols,
                rows: 3,
                win_hw: 0.28,
                win_hh: 0.36,
                seed: seed_base,
            },
            fi,
            slim_window_cfg(),
        );
        b.pierced_window_grid(
            face,
            style_top,
            WindowGridSpec {
                y_bot: 5.02,
                y_top: 6.56,
                cols,
                rows: 2,
                win_hw: 0.28,
                win_hh: 0.28,
                seed: seed_base + 11,
            },
            fi,
            slim_window_cfg(),
        );
        if is_ns && fi < 2 {
            for fx in [-2.2, -1.1, 0.0, 1.1, 2.2] {
                b.facade_box(
                    MaterialSlot::MetalBrass,
                    face,
                    Vec3::new(fx, 4.18, 0.09),
                    Vec3::new(0.03, 2.40, 0.09),
                );
            }
        }
    }
    b.rect_box(MaterialSlot::RoofTar, wing.expand(-0.09, -0.09), 6.74, 6.79);
    b.parapet(
        MaterialSlot::PlasterLimestone,
        MaterialSlot::StonePlinth,
        wing,
        6.74,
        0.24,
    );
}

fn add_superblock_courtyard(b: &mut ForgeBuilder) {
    let lawn = PlanRect::centered(1.50, 1.50);
    b.rect_box(MaterialSlot::FoliageDark, lawn, 0.10, 0.16);
    b.rect_box(
        MaterialSlot::TrimCream,
        PlanRect::centered(1.50, 0.24),
        0.16,
        0.20,
    );
    b.rect_box(
        MaterialSlot::TrimCream,
        PlanRect::centered(0.24, 1.50),
        0.16,
        0.20,
    );
    for pt in symmetric_corners(0.92, 0.92) {
        b.mini_tree(pt.x, pt.z, 0.16, 1.04);
    }
    b.mini_tree(0.0, 0.0, 0.20, 0.92);
    for pt in symmetric_corners(0.46, 0.46) {
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(pt.x, pt.z, 0.04, 0.04),
            0.20,
            0.98,
        );
    }
    for bx in [-0.46, -0.23, 0.0, 0.23, 0.46] {
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(bx, 0.0, 0.03, 0.54),
            0.96,
            1.02,
        );
    }
    for sz in [-3.62, 3.62] {
        b.chamfered_slab(
            MaterialSlot::MetalBrass,
            PlanRect::at(0.0, sz, 0.84, 0.20),
            1.44,
            1.56,
            0.05,
        );
    }
}

fn add_superblock_crowns(b: &mut ForgeBuilder) {
    add_curtain_wall_penthouse(
        b,
        PenthouseSpec {
            rect: PlanRect::at(0.0, -2.54, 2.75, 0.68),
            y_bot: 6.79,
            y_top: 8.18,
            bays_x: 7,
            bays_z: 2,
            pier_mat: MaterialSlot::PlasterLimestone,
            mullion_mat: MaterialSlot::MetalIron,
            fascia_mat: MaterialSlot::PlasterWhite,
            seed: 861,
        },
    );
    add_curtain_wall_penthouse(
        b,
        PenthouseSpec {
            rect: PlanRect::at(0.0, 2.54, 2.15, 0.64),
            y_bot: 6.79,
            y_top: 8.10,
            bays_x: 5,
            bays_z: 2,
            pier_mat: MaterialSlot::PlasterLimestone,
            mullion_mat: MaterialSlot::MetalIron,
            fascia_mat: MaterialSlot::PlasterWhite,
            seed: 877,
        },
    );
    for (ci, cx) in [-2.36_f64, 2.36].into_iter().enumerate() {
        add_curtain_wall_penthouse(
            b,
            PenthouseSpec {
                rect: PlanRect::at(cx, -2.48, 0.68, 0.64),
                y_bot: 8.35,
                y_top: 9.38,
                bays_x: 3,
                bays_z: 2,
                pier_mat: MaterialSlot::PlasterLimestone,
                mullion_mat: MaterialSlot::MetalBrass,
                fascia_mat: MaterialSlot::PlasterLimestone,
                seed: 883 + u32::try_from(ci).unwrap_or(0) * 17,
            },
        );
    }
    for pt in symmetric_corners(2.54, 0.86) {
        b.mini_tree(pt.x, pt.z, 6.79, 0.92);
    }
    for sx in [-3.12_f64, 3.12] {
        b.mini_tree(sx, 2.54, 6.79, 0.82);
    }
    for sx in [-2.54, 2.54] {
        add_pergola(b, PlanRect::at(sx, 0.0, 0.44, 0.42), 6.79, 0.72, 5);
        for pz in [-1.22, 1.22] {
            b.planter_box(
                PlanRect::at(sx, pz, 0.36, 0.16),
                6.79,
                0.18,
                MaterialSlot::WoodOak,
            );
        }
    }
}
