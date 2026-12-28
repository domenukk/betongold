//! Iconic Berlin street-life micro-props: café set, bike rack, Litfaßsäule, and Ampel.

use std::f64::consts::{FRAC_PI_2, TAU};

use crate::glb_kit::math::Vec3;

use crate::{
    builder::{BuiltMesh, ForgeBuilder, FrustumSpec, PlanRect},
    ids::MaterialSlot,
};

/// Builds `cafe_set`: sidewalk café round table with striped angled umbrella and 2 chairs.
#[must_use]
pub fn build_cafe_set() -> BuiltMesh {
    let mut b = ForgeBuilder::new("cafe_set");
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.0,
            y1: 0.035,
            r_bot: 0.17,
            r_top: 0.11,
            segs: 10,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.03,
            y1: 0.48,
            r_bot: 0.024,
            r_top: 0.020,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::TrimCream,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.47,
            y1: 0.51,
            r_bot: 0.31,
            r_top: 0.31,
            segs: 12,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalBrass,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.44,
            y1: 0.47,
            r_bot: 0.30,
            r_top: 0.325,
            segs: 12,
            yaw_offset: 0.0,
        },
    );
    add_striped_umbrella(&mut b, 0.0, 0.0, 0.50);
    add_bistro_chair(&mut b, -0.44, 0.08, -0.22);
    add_bistro_chair(&mut b, 0.44, -0.06, std::f64::consts::PI - 0.18);
    b.finish_mesh(0.5, 0.58)
}

fn add_striped_umbrella(b: &mut ForgeBuilder, cx: f64, cz: f64, y_start: f64) {
    let top = Vec3::new(cx + 0.09, 1.38, cz - 0.04);
    b.tube(
        MaterialSlot::WoodOak,
        &[
            Vec3::new(cx, y_start, cz),
            Vec3::new(cx + 0.02, 0.98, cz),
            top,
        ],
        0.020,
        7,
    );
    let gores: u32 = 8;
    let r: f64 = 0.62;
    let eave_y = 1.14;
    for i in 0..gores {
        let a0 = TAU * f64::from(i) / f64::from(gores);
        let a1 = TAU * f64::from(i + 1) / f64::from(gores);
        let p0 = Vec3::new(
            r.mul_add(a0.cos(), top.x),
            eave_y + a0.cos() * 0.06,
            r.mul_add(a0.sin(), top.z),
        );
        let p1 = Vec3::new(
            r.mul_add(a1.cos(), top.x),
            eave_y + a1.cos() * 0.06,
            r.mul_add(a1.sin(), top.z),
        );
        let apex = Vec3::new(top.x, top.y, top.z);
        let v0 = Vec3::new(p0.x, p0.y - 0.08, p0.z);
        let v1 = Vec3::new(p1.x, p1.y - 0.08, p1.z);
        let raw_n = p1.minus(apex).cross(p0.minus(apex)).normalize_or_up();
        let n_up = if raw_n.y < 0.0 {
            raw_n.negated()
        } else {
            raw_n
        };
        let n_dn = n_up.negated();
        let n_out =
            Vec3::new(p0.x + p1.x - 2.0 * top.x, -0.1, p0.z + p1.z - 2.0 * top.z).normalize_or_up();
        let n_inner = n_out.negated();
        let mat = if i.is_multiple_of(2) {
            MaterialSlot::AwningRed
        } else {
            MaterialSlot::TrimCream
        };
        let uvs = [[0.5, 1.0], [0.0, 0.0], [1.0, 0.0], [0.0, 0.0], [1.0, 0.0]];
        b.inner_mut().add_mesh(
            mat.as_str(),
            &[apex, p1, p0, v1, v0],
            &[n_up, n_up, n_up, n_out, n_out],
            &uvs,
            &[[0, 1, 2], [1, 3, 4], [1, 4, 2]],
        );
        b.inner_mut().add_mesh(
            mat.as_str(),
            &[apex, p0, p1, v0, v1],
            &[n_dn, n_dn, n_dn, n_inner, n_inner],
            &uvs,
            &[[0, 1, 2], [1, 3, 4], [1, 4, 2]],
        );
    }
    b.cylinder(
        MaterialSlot::MetalBrass,
        FrustumSpec {
            cx: top.x,
            cz: top.z,
            y0: top.y - 0.01,
            y1: top.y + 0.05,
            r_bot: 0.03,
            r_top: 0.01,
            segs: 6,
            yaw_offset: 0.0,
        },
    );
}

fn add_bistro_chair(b: &mut ForgeBuilder, cx: f64, cz: f64, yaw: f64) {
    let seat_y = 0.30;
    let cy = yaw.cos();
    let sy = yaw.sin();
    let to_w = |lx: f64, y: f64, lz: f64| -> Vec3 {
        Vec3::new(
            lx.mul_add(cy, cx) - lz * sy,
            y,
            lx.mul_add(sy, cz) + lz * cy,
        )
    };
    for sx in [-0.10_f64, 0.10] {
        for sz in [-0.10_f64, 0.10] {
            b.tube(
                MaterialSlot::MetalIron,
                &[to_w(sx * 1.18, 0.0, sz * 1.18), to_w(sx, seat_y, sz)],
                0.011,
                5,
            );
        }
    }
    b.cylinder(
        MaterialSlot::WoodOak,
        FrustumSpec {
            cx,
            cz,
            y0: seat_y - 0.01,
            y1: seat_y + 0.025,
            r_bot: 0.125,
            r_top: 0.125,
            segs: 10,
            yaw_offset: 0.0,
        },
    );
    b.tube(
        MaterialSlot::MetalIron,
        &[
            to_w(-0.11, seat_y + 0.01, -0.09),
            to_w(-0.12, 0.56, -0.10),
            to_w(0.0, 0.62, -0.11),
            to_w(0.12, 0.56, -0.10),
            to_w(0.11, seat_y + 0.01, -0.09),
        ],
        0.012,
        5,
    );
}

/// Builds `bike_rack`: tubular steel U-rack with 3 colorful tiny stylized Berlin bicycles.
#[must_use]
pub fn build_bike_rack() -> BuiltMesh {
    let mut b = ForgeBuilder::new("bike_rack");
    b.rect_box(
        MaterialSlot::MetalIron,
        PlanRect::centered(0.82, 0.06),
        0.0,
        0.026,
    );
    for hx in [-0.70, -0.24, 0.24, 0.70] {
        b.tube(
            MaterialSlot::MetalSteel,
            &[
                Vec3::new(hx, 0.02, -0.24),
                Vec3::new(hx, 0.44, -0.24),
                Vec3::new(hx, 0.50, -0.16),
                Vec3::new(hx, 0.50, 0.16),
                Vec3::new(hx, 0.44, 0.24),
                Vec3::new(hx, 0.02, 0.24),
            ],
            0.020,
            6,
        );
    }
    add_parked_bike(&mut b, -0.47, 0.03, 0.10, MaterialSlot::TramYellow);
    add_parked_bike(&mut b, 0.0, -0.04, -0.08, MaterialSlot::AwningRed);
    add_parked_bike(&mut b, 0.47, 0.05, 0.12, MaterialSlot::BannerTeal);
    b.finish_mesh(0.4, 0.60)
}

fn add_parked_bike(b: &mut ForgeBuilder, cx: f64, cz: f64, lean: f64, frame: MaterialSlot) {
    let r = 0.175;
    for wz in [-0.27_f64, 0.27] {
        b.wheel_x(Vec3::new(cx, r, cz + wz), r, 0.026, 12);
    }
    let rear = Vec3::new(cx, r, cz + 0.27);
    let front = Vec3::new(cx, r, cz - 0.27);
    let crank = Vec3::new(cx + lean * 0.06, r + 0.015, cz + 0.02);
    let seat = Vec3::new(cx + lean * 0.14, 0.45, cz + 0.10);
    let stem = Vec3::new(cx + lean * 0.14, 0.48, cz - 0.18);
    b.tube(frame, &[rear, crank, stem, seat, rear], 0.019, 6);
    b.tube(frame, &[crank, seat], 0.018, 6);
    b.tube(frame, &[front, stem], 0.019, 6);
    b.tube(
        MaterialSlot::MetalSteel,
        &[
            Vec3::new(stem.x - 0.12, stem.y + 0.04, stem.z - 0.02),
            Vec3::new(stem.x, stem.y + 0.05, stem.z),
            Vec3::new(stem.x + 0.12, stem.y + 0.04, stem.z - 0.02),
        ],
        0.011,
        4,
    );
    b.yaw_box(
        MaterialSlot::HairDark,
        Vec3::new(seat.x, seat.y + 0.03, seat.z),
        Vec3::new(0.036, 0.016, 0.072),
        0.0,
    );
}

/// Builds `litfass`: iconic Berlin cylindrical Litfaßsäule pillar with Bauhaus poster bands.
#[must_use]
pub fn build_litfass() -> BuiltMesh {
    let mut b = ForgeBuilder::new("litfass");
    b.cylinder(
        MaterialSlot::StonePlinth,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.0,
            y1: 0.24,
            r_bot: 0.44,
            r_top: 0.41,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.24,
            y1: 0.34,
            r_bot: 0.42,
            r_top: 0.38,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::TrimCream,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.34,
            y1: 1.92,
            r_bot: 0.36,
            r_top: 0.36,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    add_litfass_posters_and_cap(&mut b);
    b.finish_mesh(0.7, 0.56)
}

const LITFASS_POSTERS: [PosterBand; 9] = [
    PosterBand {
        y0: 0.42,
        y1: 0.88,
        a0: 0.1,
        a1: 1.8,
        mat: MaterialSlot::BannerCoral,
    },
    PosterBand {
        y0: 0.42,
        y1: 0.92,
        a0: 2.0,
        a1: 3.9,
        mat: MaterialSlot::PoliceNavy,
    },
    PosterBand {
        y0: 0.42,
        y1: 0.86,
        a0: 4.1,
        a1: 6.1,
        mat: MaterialSlot::TramYellow,
    },
    PosterBand {
        y0: 0.96,
        y1: 1.44,
        a0: 0.6,
        a1: 2.5,
        mat: MaterialSlot::BannerTeal,
    },
    PosterBand {
        y0: 0.98,
        y1: 1.42,
        a0: 2.7,
        a1: 4.6,
        mat: MaterialSlot::AwningRed,
    },
    PosterBand {
        y0: 0.94,
        y1: 1.44,
        a0: 4.8,
        a1: 6.7,
        mat: MaterialSlot::BannerAmber,
    },
    PosterBand {
        y0: 1.50,
        y1: 1.84,
        a0: 0.2,
        a1: 2.2,
        mat: MaterialSlot::TramYellow,
    },
    PosterBand {
        y0: 1.50,
        y1: 1.84,
        a0: 2.4,
        a1: 4.3,
        mat: MaterialSlot::BannerCoral,
    },
    PosterBand {
        y0: 1.50,
        y1: 1.84,
        a0: 4.5,
        a1: 6.3,
        mat: MaterialSlot::BannerTeal,
    },
];

fn add_litfass_posters_and_cap(b: &mut ForgeBuilder) {
    for band in LITFASS_POSTERS {
        add_poster_arc(b, band);
    }
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 1.90,
            y1: 2.04,
            r_bot: 0.39,
            r_top: 0.46,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::CopperPatina,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 2.04,
            y1: 2.24,
            r_bot: 0.43,
            r_top: 0.16,
            segs: 16,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalBrass,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 2.24,
            y1: 2.38,
            r_bot: 0.055,
            r_top: 0.016,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
}

#[derive(Clone, Copy)]
struct PosterBand {
    y0: f64,
    y1: f64,
    a0: f64,
    a1: f64,
    mat: MaterialSlot,
}

fn add_poster_arc(b: &mut ForgeBuilder, band: PosterBand) {
    let segs: u32 = 5;
    let radius: f64 = 0.369;
    let mut pos = Vec::with_capacity(12);
    let mut nrm = Vec::with_capacity(12);
    let mut uvs = Vec::with_capacity(12);
    let mut tris = Vec::with_capacity(10);
    for i in 0..=segs {
        let frac = f64::from(i) / f64::from(segs);
        let angle = (band.a1 - band.a0).mul_add(frac, band.a0);
        let nx = angle.cos();
        let nz = angle.sin();
        pos.push(Vec3::new(radius * nx, band.y0, radius * nz));
        pos.push(Vec3::new(radius * nx, band.y1, radius * nz));
        nrm.push(Vec3::new(nx, 0.0, nz));
        nrm.push(Vec3::new(nx, 0.0, nz));
        uvs.push([frac, 0.0]);
        uvs.push([frac, 1.0]);
        if i < segs {
            let base = i * 2;
            tris.push([base, base + 2, base + 3]);
            tris.push([base, base + 3, base + 1]);
        }
    }
    b.inner_mut()
        .add_mesh(band.mat.as_str(), &pos, &nrm, &uvs, &tris);
}

/// Builds `ampel`: sleek German dark-gray traffic-light pole with signal box and red/green lenses.
#[must_use]
pub fn build_ampel() -> BuiltMesh {
    let mut b = ForgeBuilder::new("ampel");
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.0,
            y1: 0.14,
            r_bot: 0.11,
            r_top: 0.075,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalSteel,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.14,
            y1: 0.92,
            r_bot: 0.052,
            r_top: 0.048,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::AwningRed,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 0.92,
            y1: 1.08,
            r_bot: 0.054,
            r_top: 0.054,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::PlasterWhite,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 1.08,
            y1: 1.24,
            r_bot: 0.054,
            r_top: 0.054,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalSteel,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 1.24,
            y1: 2.68,
            r_bot: 0.048,
            r_top: 0.040,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    b.cylinder(
        MaterialSlot::MetalIron,
        FrustumSpec {
            cx: 0.0,
            cz: 0.0,
            y0: 2.66,
            y1: 2.74,
            r_bot: 0.048,
            r_top: 0.044,
            segs: 8,
            yaw_offset: 0.0,
        },
    );
    add_ampel_heads(&mut b);
    b.finish_mesh(0.6, 0.58)
}

fn add_ampel_heads(b: &mut ForgeBuilder) {
    b.rect_box(
        MaterialSlot::MetalIron,
        PlanRect::at(0.0, -0.14, 0.085, 0.10),
        1.98,
        2.58,
    );
    let lenses = [
        SignalLens {
            y: 2.44,
            mat: MaterialSlot::AwningRed,
        },
        SignalLens {
            y: 2.28,
            mat: MaterialSlot::WindowDark,
        },
        SignalLens {
            y: 2.12,
            mat: MaterialSlot::FoliageLight,
        },
    ];
    for lens in lenses {
        b.yaw_box(
            lens.mat,
            Vec3::new(0.0, lens.y, -0.242),
            Vec3::new(0.048, 0.048, 0.012),
            0.0,
        );
        b.yaw_box(
            MaterialSlot::MetalIron,
            Vec3::new(0.0, lens.y + 0.055, -0.268),
            Vec3::new(0.062, 0.012, 0.032),
            0.0,
        );
    }
    b.yaw_box(
        MaterialSlot::MetalIron,
        Vec3::new(0.10, 1.62, 0.0),
        Vec3::new(0.065, 0.18, 0.075),
        FRAC_PI_2,
    );
    b.yaw_box(
        MaterialSlot::FoliageLight,
        Vec3::new(0.175, 1.54, 0.0),
        Vec3::new(0.038, 0.042, 0.012),
        FRAC_PI_2,
    );
}

#[derive(Clone, Copy)]
struct SignalLens {
    y: f64,
    mat: MaterialSlot,
}
