//! Smooth analytical-normal ellipsoids (for painterly foliage & figurines) and horizontal wheels.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::glb_kit::{math::Vec3, mesh::add_prism_loft};

use crate::ids::MaterialSlot;

use super::{FULL_UV, ForgeBuilder};

/// Parameters for [`add_smooth_ellipsoid`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmoothEllipsoidSpec {
    /// Center position (`m`).
    pub center: Vec3,
    /// Semi-axes `(rx, ry, rz)` (`m`).
    pub radii: Vec3,
    /// Latitude ring count (`>= 4`).
    pub lat: u32,
    /// Longitude segment count (`>= 6`).
    pub lon: u32,
    /// Upward crown normal blend factor (`0.0` = pure ellipsoid normal, `0.35` = painterly foliage).
    pub up_bias: f64,
}

/// Appends a closed shared-vertex ellipsoid with smooth analytical vertex normals.
pub fn add_smooth_ellipsoid(b: &mut ForgeBuilder, mat: MaterialSlot, spec: SmoothEllipsoidSpec) {
    let lat_n = spec.lat.max(4);
    let lon_n = spec.lon.max(6);
    let cols = lon_n + 1;
    let v_count = usize::try_from((lat_n + 1).saturating_mul(cols)).unwrap_or(64);
    let mut pos = Vec::with_capacity(v_count);
    let mut nrm = Vec::with_capacity(v_count);
    let mut uvs = Vec::with_capacity(v_count);
    let rx = spec.radii.x.max(1.0e-4);
    let ry = spec.radii.y.max(1.0e-4);
    let rz = spec.radii.z.max(1.0e-4);
    let bias = spec.up_bias.clamp(0.0, 0.85);
    let inv_bias = 1.0 - bias;

    for i in 0..=lat_n {
        let v = f64::from(i) / f64::from(lat_n);
        let phi = v.mul_add(PI, -FRAC_PI_2);
        let sin_p = phi.sin();
        let cos_p = phi.cos().max(0.002);
        let py = ry.mul_add(sin_p, spec.center.y);
        for j in 0..=lon_n {
            let u = f64::from(j) / f64::from(lon_n);
            let theta = TAU * u;
            let ct = theta.cos();
            let st = theta.sin();
            pos.push(Vec3::new(
                (rx * cos_p).mul_add(ct, spec.center.x),
                py,
                (rz * cos_p).mul_add(st, spec.center.z),
            ));
            let raw_n = Vec3::new(cos_p * ct / rx, sin_p / ry, cos_p * st / rz).normalize_or_up();
            let blended = Vec3::new(
                raw_n.x * inv_bias,
                raw_n.y.mul_add(inv_bias, bias),
                raw_n.z * inv_bias,
            )
            .normalize_or_up();
            nrm.push(blended);
            uvs.push([u, v]);
        }
    }

    let mut tris =
        Vec::with_capacity(usize::try_from(lat_n.saturating_mul(lon_n) * 2).unwrap_or(64));
    for i in 0..lat_n {
        let r0 = i * cols;
        let r1 = (i + 1) * cols;
        for j in 0..lon_n {
            let i00 = r0 + j;
            let i01 = r0 + j + 1;
            let i11 = r1 + j + 1;
            let i10 = r1 + j;
            tris.push([i00, i11, i01]);
            tris.push([i00, i10, i11]);
        }
    }
    b.inner_mut()
        .add_mesh(mat.as_str(), &pos, &nrm, &uvs, &tris);
}

/// Appends a vehicle wheel oriented around the `X` axle with a dark tire and alloy hubcap.
pub fn add_wheel_x(b: &mut ForgeBuilder, center: Vec3, radius: f64, half_width: f64, segs: u32) {
    let n = segs.max(8);
    let r = radius.max(0.02);
    let hw = half_width.max(0.01);
    let left_ring = yz_ring(center.x - hw, center.y, center.z, r, n);
    let right_ring = yz_ring(center.x + hw, center.y, center.z, r, n);
    add_prism_loft(
        b.inner_mut(),
        MaterialSlot::MetalIron.as_str(),
        &[left_ring, right_ring],
        FULL_UV,
        true,
        true,
    );
    let hub_r = r * 0.56;
    let hub_hw = hw + 0.008;
    let hub_l = yz_ring(center.x - hub_hw, center.y, center.z, hub_r, n);
    let hub_r_ring = yz_ring(center.x + hub_hw, center.y, center.z, hub_r, n);
    add_prism_loft(
        b.inner_mut(),
        MaterialSlot::MetalSteel.as_str(),
        &[hub_l, hub_r_ring],
        FULL_UV,
        true,
        true,
    );
}

fn yz_ring(x: f64, cy: f64, cz: f64, radius: f64, segs: u32) -> Vec<Vec3> {
    let mut ring = Vec::with_capacity(usize::try_from(segs).unwrap_or(10));
    for i in 0..segs {
        let a = TAU * f64::from(i) / f64::from(segs);
        ring.push(Vec3::new(
            x,
            radius.mul_add(a.sin(), cy),
            radius.mul_add(a.cos(), cz),
        ));
    }
    ring
}
