//! Pierced architectural facade shells with physically recessed window reveals.

use super::{
    math::{UvRect, Vec3, facade_basis, wall_point},
    mesh::NodeMeshBuilder,
};

/// Recessed window reveal and frame proportions (`m`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecessedWindowConfig {
    /// Depth of the masonry opening reveal (`m`).
    pub recess_depth_m: f64,
    /// Extra cavity depth behind the glazing plane (`m`).
    pub cavity_extra_depth_m: f64,
    /// Distance the glass pane sits recessed behind the exterior wall face (`m`).
    pub glass_inset_m: f64,
    /// Distance mullions sit recessed behind the exterior wall face (`m`).
    pub mullion_inset_m: f64,
    /// Outward sill projection past the wall face (`m`).
    pub sill_proj_m: f64,
    /// Width of surround jambs/lintel (`m`).
    pub jamb_width_m: f64,
    /// Outer sash frame bar thickness (`m`).
    pub frame_bar_m: f64,
    /// Inner cross-mullion thickness (`m`).
    pub mullion_bar_m: f64,
    /// Shutter width ratio (`0.0` disables shutters).
    pub shutter_ratio: f64,
    /// Half-depth of sash bars (`m`).
    pub sash_half_depth_m: f64,
    /// Half-depth of mullion bars (`m`).
    pub mullion_half_depth_m: f64,
}

/// Rectangular 2D window opening in facade-local `(u, y)` coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Opening2D {
    /// Lateral center along facade tangent (`m`).
    pub u_center: f64,
    /// Vertical center elevation (`m`).
    pub y_center: f64,
    /// Opening half-width (`m`).
    pub half_w: f64,
    /// Opening half-height (`m`).
    pub half_h: f64,
    /// Whether this window glows warm amber.
    pub warm_room: bool,
    /// Optional exterior shutter flag.
    pub has_shutters: bool,
}

/// Pierced exterior wall panel description.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PiercedWallSpec<'a> {
    /// Origin on the exterior wall plane at `y = 0.0`.
    pub origin: Vec3,
    /// Outward yaw (`0.0` faces `-Z`).
    pub yaw_rad: f64,
    /// Half-width of the wall band (`m`).
    pub half_width: f64,
    /// Bottom elevation (`m`).
    pub y_bot: f64,
    /// Top elevation (`m`).
    pub y_top: f64,
    /// Physical reveal recess depth (`m`).
    pub shell_depth_m: f64,
    /// Material slot name for the exterior masonry and reveal cheeks.
    pub wall_mat: &'a str,
    /// UV rectangle for wall quads.
    pub wall_uv: UvRect,
}

/// Appends a non-overlapping pierced exterior wall face plus recessed window reveal cheeks
/// and back-cavity closures around `openings`.
pub fn append_pierced_wall_shell(
    b: &mut NodeMeshBuilder,
    wall: &PiercedWallSpec<'_>,
    openings: &[Opening2D],
) {
    let hw = wall.half_width;
    let span_w = (2.0 * hw).max(1.0e-4);
    let span_h = (wall.y_top - wall.y_bot).max(1.0e-4);
    let depth = wall.shell_depth_m.max(0.02);
    let (right, outward) = facade_basis(wall.yaw_rad);

    let mut us = Vec::with_capacity(openings.len() * 2 + 2);
    let mut ys = Vec::with_capacity(openings.len() * 2 + 2);
    us.push(-hw);
    us.push(hw);
    ys.push(wall.y_bot);
    ys.push(wall.y_top);

    for op in openings {
        let u0 = (op.u_center - op.half_w).clamp(-hw, hw);
        let u1 = (op.u_center + op.half_w).clamp(-hw, hw);
        let y0 = (op.y_center - op.half_h).clamp(wall.y_bot, wall.y_top);
        let y1 = (op.y_center + op.half_h).clamp(wall.y_bot, wall.y_top);
        if u1 > u0 + 1.0e-4 && y1 > y0 + 1.0e-4 {
            us.push(u0);
            us.push(u1);
            ys.push(y0);
            ys.push(y1);
        }
    }
    sort_dedup(&mut us);
    sort_dedup(&mut ys);

    for ui in 0..(us.len().saturating_sub(1)) {
        let u0 = us[ui];
        let u1 = us[ui + 1];
        let u_mid = f64::midpoint(u0, u1);
        for yi in 0..(ys.len().saturating_sub(1)) {
            let y0 = ys[yi];
            let y1 = ys[yi + 1];
            let y_mid = f64::midpoint(y0, y1);
            let inside_opening = openings.iter().any(|op| {
                u_mid > op.u_center - op.half_w
                    && u_mid < op.u_center + op.half_w
                    && y_mid > op.y_center - op.half_h
                    && y_mid < op.y_center + op.half_h
            });
            if inside_opening {
                continue;
            }
            let p00 = wall_point(wall.origin, wall.yaw_rad, u0, y0, 0.0);
            let p10 = wall_point(wall.origin, wall.yaw_rad, u1, y0, 0.0);
            let p11 = wall_point(wall.origin, wall.yaw_rad, u1, y1, 0.0);
            let p01 = wall_point(wall.origin, wall.yaw_rad, u0, y1, 0.0);
            let cell_uv = UvRect::new(
                wall.wall_uv.u0 + (wall.wall_uv.u1 - wall.wall_uv.u0) * ((u0 + hw) / span_w),
                wall.wall_uv.v0
                    + (wall.wall_uv.v1 - wall.wall_uv.v0) * ((y0 - wall.y_bot) / span_h),
                wall.wall_uv.u0 + (wall.wall_uv.u1 - wall.wall_uv.u0) * ((u1 + hw) / span_w),
                wall.wall_uv.v0
                    + (wall.wall_uv.v1 - wall.wall_uv.v0) * ((y1 - wall.y_bot) / span_h),
            );
            b.add_oriented_quad(wall.wall_mat, [p00, p10, p11, p01], outward, cell_uv);
        }
    }

    for op in openings {
        append_opening_reveal(b, wall, *op, right, outward, -depth);
    }
}

fn append_opening_reveal(
    b: &mut NodeMeshBuilder,
    wall: &PiercedWallSpec<'_>,
    op: Opening2D,
    right: Vec3,
    outward: Vec3,
    d: f64,
) {
    let hw = wall.half_width;
    let u0 = (op.u_center - op.half_w).clamp(-hw, hw);
    let u1 = (op.u_center + op.half_w).clamp(-hw, hw);
    let y0 = (op.y_center - op.half_h).clamp(wall.y_bot, wall.y_top);
    let y1 = (op.y_center + op.half_h).clamp(wall.y_bot, wall.y_top);
    if u1 <= u0 + 1.0e-4 || y1 <= y0 + 1.0e-4 {
        return;
    }
    b.add_oriented_quad(
        wall.wall_mat,
        [
            wall_point(wall.origin, wall.yaw_rad, u0, y0, d),
            wall_point(wall.origin, wall.yaw_rad, u0, y0, 0.0),
            wall_point(wall.origin, wall.yaw_rad, u0, y1, 0.0),
            wall_point(wall.origin, wall.yaw_rad, u0, y1, d),
        ],
        right,
        wall.wall_uv,
    );
    b.add_oriented_quad(
        wall.wall_mat,
        [
            wall_point(wall.origin, wall.yaw_rad, u1, y0, 0.0),
            wall_point(wall.origin, wall.yaw_rad, u1, y0, d),
            wall_point(wall.origin, wall.yaw_rad, u1, y1, d),
            wall_point(wall.origin, wall.yaw_rad, u1, y1, 0.0),
        ],
        right.scale(-1.0),
        wall.wall_uv,
    );
    b.add_oriented_quad(
        wall.wall_mat,
        [
            wall_point(wall.origin, wall.yaw_rad, u0, y0, 0.0),
            wall_point(wall.origin, wall.yaw_rad, u1, y0, 0.0),
            wall_point(wall.origin, wall.yaw_rad, u1, y0, d),
            wall_point(wall.origin, wall.yaw_rad, u0, y0, d),
        ],
        Vec3::UP,
        wall.wall_uv,
    );
    b.add_oriented_quad(
        wall.wall_mat,
        [
            wall_point(wall.origin, wall.yaw_rad, u0, y1, d),
            wall_point(wall.origin, wall.yaw_rad, u1, y1, d),
            wall_point(wall.origin, wall.yaw_rad, u1, y1, 0.0),
            wall_point(wall.origin, wall.yaw_rad, u0, y1, 0.0),
        ],
        Vec3::UP.scale(-1.0),
        wall.wall_uv,
    );
    b.add_oriented_quad(
        wall.wall_mat,
        [
            wall_point(wall.origin, wall.yaw_rad, u0, y0, d),
            wall_point(wall.origin, wall.yaw_rad, u1, y0, d),
            wall_point(wall.origin, wall.yaw_rad, u1, y1, d),
            wall_point(wall.origin, wall.yaw_rad, u0, y1, d),
        ],
        outward,
        wall.wall_uv,
    );
}

fn sort_dedup(vals: &mut Vec<f64>) {
    vals.sort_by(f64::total_cmp);
    let mut out = Vec::with_capacity(vals.len());
    for &v in vals.iter() {
        if out
            .last()
            .is_none_or(|&prev: &f64| (v - prev).abs() > 1.0e-5)
        {
            out.push(v);
        }
    }
    *vals = out;
}
