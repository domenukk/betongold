//! High-depth curtain-wall penthouse, recessed window, and rooftop detail helpers.

use crate::glb_kit::{
    math::Vec3,
    window::{Opening2D, PiercedWallSpec, RecessedWindowConfig, append_pierced_wall_shell},
};

use crate::ids::MaterialSlot;

use super::{
    FULL_UV, FacadePlane, FacadeStyle, ForgeBuilder, PlanRect, WindowGridSpec, is_window_lit,
    rect_facades, symmetric_corners,
};

/// Parameters for [`add_curtain_wall_penthouse`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PenthouseSpec {
    /// Horizontal footprint of the recessed penthouse volume (`m`).
    pub rect: PlanRect,
    /// Bottom elevation resting on the roof slab (`m`).
    pub y_bot: f64,
    /// Top elevation beneath the cantilevered roof cornice (`m`).
    pub y_top: f64,
    /// Number of curtain-wall bays along `X` (`±Z` faces).
    pub bays_x: u32,
    /// Number of curtain-wall bays along `Z` (`±X` faces).
    pub bays_z: u32,
    /// Structural corner pier and parapet material.
    pub pier_mat: MaterialSlot,
    /// Slim vertical/horizontal curtain-wall mullion material.
    pub mullion_mat: MaterialSlot,
    /// Roof fascia overhang material.
    pub fascia_mat: MaterialSlot,
    /// Deterministic seed controlling which individual panes glow warm amber.
    pub seed: u32,
}

/// Appends a pierced wall with deep physically recessed dark/lit windows, jambs, sills & mullions.
pub fn add_pierced_window_grid(
    b: &mut ForgeBuilder,
    face: FacadePlane,
    style: FacadeStyle,
    grid: WindowGridSpec,
    face_index: u32,
    cfg: RecessedWindowConfig,
) {
    if grid.cols == 0 || grid.rows == 0 || grid.y_top <= grid.y_bot + 0.05 {
        return;
    }
    let span_w = face.half_w * 2.0;
    let span_h = grid.y_top - grid.y_bot;
    let margin_x = (span_w * 0.10).clamp(0.18, 0.42);
    let usable_w = (span_w - 2.0 * margin_x).max(0.2);
    let step_u = usable_w / f64::from(grid.cols);
    let step_y = span_h / f64::from(grid.rows);
    let cap = usize::try_from(grid.cols.saturating_mul(grid.rows)).unwrap_or(16);
    let mut openings = Vec::with_capacity(cap);
    for row in 0..grid.rows {
        let yc = (f64::from(row) + 0.52).mul_add(step_y, grid.y_bot);
        for col in 0..grid.cols {
            let uc = (f64::from(col) + 0.5).mul_add(step_u, -0.5 * usable_w);
            openings.push(Opening2D {
                u_center: uc,
                y_center: yc,
                half_w: grid.win_hw.min(step_u * 0.39),
                half_h: grid.win_hh.min(step_y * 0.35),
                warm_room: is_window_lit(grid.seed, face_index, row, col),
                has_shutters: false,
            });
        }
    }
    let wall = PiercedWallSpec {
        origin: face.origin,
        yaw_rad: face.yaw,
        half_width: face.half_w,
        y_bot: grid.y_bot,
        y_top: grid.y_top,
        shell_depth_m: cfg.recess_depth_m,
        wall_mat: style.wall.as_str(),
        wall_uv: FULL_UV,
    };
    append_pierced_wall_shell(b.inner_mut(), &wall, &openings);
    for op in openings {
        append_framed_window(b, face, style, op, cfg);
    }
}

fn append_framed_window(
    b: &mut ForgeBuilder,
    face: FacadePlane,
    style: FacadeStyle,
    op: Opening2D,
    cfg: RecessedWindowConfig,
) {
    let glass = if op.warm_room {
        style.win_lit
    } else {
        style.win_dark
    };
    let glass_out = -cfg.glass_inset_m;
    let mull_out = -cfg.mullion_inset_m;
    let sill_hd = (cfg.sill_proj_m * 0.54).max(0.022);
    let lintel_hd = (cfg.sill_proj_m * 0.44).max(0.018);
    let jamb_depth = (cfg.sill_proj_m * 0.28).max(0.012);
    let jamb_width = (cfg.jamb_width_m * 0.48).max(0.012);

    b.facade_box(
        glass,
        face,
        Vec3::new(op.u_center, op.y_center, glass_out),
        Vec3::new(op.half_w + 0.008, op.half_h + 0.008, 0.012),
    );
    b.facade_box(
        style.trim,
        face,
        Vec3::new(op.u_center, op.y_center - op.half_h - 0.024, sill_hd),
        Vec3::new(op.half_w + cfg.jamb_width_m + 0.026, 0.026, sill_hd),
    );
    b.facade_box(
        style.trim,
        face,
        Vec3::new(op.u_center, op.y_center + op.half_h + 0.026, lintel_hd),
        Vec3::new(op.half_w + cfg.jamb_width_m + 0.030, 0.028, lintel_hd),
    );
    for sgn in [-1.0_f64, 1.0_f64] {
        b.facade_box(
            style.trim,
            face,
            Vec3::new(
                sgn.mul_add(op.half_w + jamb_width, op.u_center),
                op.y_center,
                jamb_depth,
            ),
            Vec3::new(jamb_width, op.half_h + 0.004, jamb_depth),
        );
    }
    b.facade_box(
        style.frame,
        face,
        Vec3::new(op.u_center, op.y_center, mull_out),
        Vec3::new(cfg.mullion_bar_m, op.half_h, cfg.mullion_half_depth_m),
    );
    b.facade_box(
        style.frame,
        face,
        Vec3::new(
            op.u_center,
            0.20_f64.mul_add(op.half_h, op.y_center),
            mull_out,
        ),
        Vec3::new(op.half_w, cfg.mullion_bar_m, cfg.mullion_half_depth_m),
    );
}

/// Appends a sleek recessed glass-and-mullion curtain-wall penthouse with framed rooftop details.
pub fn add_curtain_wall_penthouse(b: &mut ForgeBuilder, spec: PenthouseSpec) {
    let rect = spec.rect;
    let h = spec.y_top - spec.y_bot;
    if h <= 0.25 {
        return;
    }
    let glass_core = rect.expand(-0.18, -0.18);
    b.rect_box(
        MaterialSlot::StonePlinth,
        glass_core,
        spec.y_bot + 0.04,
        spec.y_top - 0.04,
    );

    let pier_hw = (rect.hx.min(rect.hz) * 0.14).clamp(0.08, 0.16);
    for pt in symmetric_corners(rect.hx - pier_hw * 0.65, rect.hz - pier_hw * 0.65) {
        b.rect_box(
            spec.pier_mat,
            PlanRect::at(rect.cx + pt.x, rect.cz + pt.z, pier_hw, pier_hw),
            spec.y_bot,
            spec.y_top,
        );
    }

    for (idx, face) in rect_facades(rect).into_iter().enumerate() {
        let fi = u32::try_from(idx).unwrap_or(0);
        let bays = if fi < 2 { spec.bays_x } else { spec.bays_z }.max(2);
        let usable = ((face.half_w - pier_hw) * 2.0).max(0.25);
        let step = usable / f64::from(bays);
        b.facade_box(
            spec.pier_mat,
            face,
            Vec3::new(0.0, spec.y_bot + 0.08, -0.02),
            Vec3::new(face.half_w, 0.08, 0.05),
        );
        b.facade_box(
            spec.mullion_mat,
            face,
            Vec3::new(0.0, spec.y_bot + h * 0.68, -0.02),
            Vec3::new(usable * 0.5, 0.022, 0.045),
        );
        let mull_y0 = spec.y_bot + 0.16;
        let mull_y1 = spec.y_top - 0.04;
        let mull_mid = f64::midpoint(mull_y0, mull_y1);
        let mull_hh = ((mull_y1 - mull_y0) * 0.5).max(0.05);
        for i in 0..=bays {
            let u = f64::from(i).mul_add(step, -usable * 0.5);
            b.facade_box(
                spec.mullion_mat,
                face,
                Vec3::new(u, mull_mid, -0.015),
                Vec3::new(0.024, mull_hh, 0.055),
            );
        }
        let pane_y0 = spec.y_bot + 0.18;
        let pane_y1 = spec.y_top - 0.06;
        let pane_mid = f64::midpoint(pane_y0, pane_y1);
        let pane_hh = ((pane_y1 - pane_y0) * 0.5).max(0.08);
        for bay in 0..bays {
            let u = (f64::from(bay) + 0.5).mul_add(step, -usable * 0.5);
            let glass_half_w = (step * 0.46).max(0.06);
            let pane_mat = if is_window_lit(spec.seed, fi, 0, bay) {
                MaterialSlot::WindowLit
            } else {
                MaterialSlot::GlassCrown
            };
            b.facade_box(
                pane_mat,
                face,
                Vec3::new(u, pane_mid, -0.095),
                Vec3::new(glass_half_w, pane_hh, 0.012),
            );
        }
    }

    let eave = rect.expand(0.18, 0.18);
    b.chamfered_slab(spec.fascia_mat, eave, spec.y_top, spec.y_top + 0.12, 0.06);
    b.parapet(
        spec.fascia_mat,
        MaterialSlot::StonePlinth,
        eave,
        spec.y_top + 0.12,
        0.10,
    );
    b.rect_box(
        MaterialSlot::RoofTar,
        eave.expand(-0.09, -0.09),
        spec.y_top + 0.12,
        spec.y_top + 0.17,
    );
    add_roof_skylight_and_hvac(b, eave, spec.y_top + 0.17, MaterialSlot::MetalIron);
}

/// Appends a framed glazed skylight with muntin bars and a compact louvered HVAC unit.
pub fn add_roof_skylight_and_hvac(
    b: &mut ForgeBuilder,
    roof_rect: PlanRect,
    y_roof: f64,
    frame_mat: MaterialSlot,
) {
    let sky_half_w = (roof_rect.hx * 0.36).clamp(0.18, 0.68);
    let sky_half_d = (roof_rect.hz * 0.34).clamp(0.16, 0.46);
    let sky = PlanRect::at(
        roof_rect.cx - roof_rect.hx * 0.16,
        roof_rect.cz,
        sky_half_w,
        sky_half_d,
    );
    b.rect_box(frame_mat, sky.expand(0.04, 0.04), y_roof, y_roof + 0.09);
    b.rect_box(MaterialSlot::WindowDark, sky, y_roof + 0.09, y_roof + 0.13);
    for t in [-0.35_f64, 0.35] {
        b.rect_box(
            frame_mat,
            PlanRect::at(t.mul_add(sky_half_w, sky.cx), sky.cz, 0.018, sky_half_d),
            y_roof + 0.13,
            y_roof + 0.17,
        );
    }
    b.rect_box(
        frame_mat,
        PlanRect::at(sky.cx, sky.cz, sky_half_w, 0.018),
        y_roof + 0.13,
        y_roof + 0.17,
    );

    if roof_rect.hx >= 0.68 {
        let hvac = PlanRect::at(
            roof_rect.cx + roof_rect.hx * 0.44,
            roof_rect.cz - roof_rect.hz * 0.12,
            (roof_rect.hx * 0.16).clamp(0.12, 0.24),
            (roof_rect.hz * 0.22).clamp(0.12, 0.22),
        );
        b.rect_box(MaterialSlot::PlasterMuted, hvac, y_roof, y_roof + 0.16);
        b.rect_box(
            MaterialSlot::MetalIron,
            hvac.expand(-0.04, -0.04),
            y_roof + 0.16,
            y_roof + 0.20,
        );
    }
}

/// Appends a wooden rooftop or courtyard pergola at `y_base` over `rect`.
pub fn add_pergola(b: &mut ForgeBuilder, rect: PlanRect, y_base: f64, height: f64, slats: u32) {
    let y_top = y_base + height;
    for pt in symmetric_corners(rect.hx, rect.hz) {
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(rect.cx + pt.x, rect.cz + pt.z, 0.036, 0.036),
            y_base,
            y_top,
        );
    }
    for sz in [-rect.hz, rect.hz] {
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(rect.cx, rect.cz + sz, rect.hx + 0.06, 0.038),
            y_top - 0.02,
            y_top + 0.04,
        );
    }
    let count = slats.max(3);
    for k in 0..count {
        let t = f64::from(k) / f64::from(count - 1);
        let bx = t.mul_add(rect.hx * 2.0, rect.cx - rect.hx);
        b.rect_box(
            MaterialSlot::WoodOak,
            PlanRect::at(bx, rect.cz, 0.024, rect.hz + 0.08),
            y_top + 0.03,
            y_top + 0.08,
        );
    }
}

/// Appends a compact distant-silhouette window grid (dark recessed glass + crisp cream sill).
pub fn add_horizon_window_grid(
    b: &mut ForgeBuilder,
    face: FacadePlane,
    style: FacadeStyle,
    grid: WindowGridSpec,
    face_index: u32,
) {
    if grid.cols == 0 || grid.rows == 0 || grid.y_top <= grid.y_bot + 0.05 {
        return;
    }
    let span_w = face.half_w * 2.0;
    let span_h = grid.y_top - grid.y_bot;
    let margin_x = (span_w * 0.12).clamp(0.20, 0.40);
    let usable_w = (span_w - 2.0 * margin_x).max(0.2);
    let step_u = usable_w / f64::from(grid.cols);
    let step_y = span_h / f64::from(grid.rows);
    for row in 0..grid.rows {
        let yc = (f64::from(row) + 0.5).mul_add(step_y, grid.y_bot);
        for col in 0..grid.cols {
            let uc = (f64::from(col) + 0.5).mul_add(step_u, -0.5 * usable_w);
            let glass = if is_window_lit(grid.seed, face_index, row, col) {
                style.win_lit
            } else {
                style.win_dark
            };
            b.facade_box(
                glass,
                face,
                Vec3::new(uc, yc, 0.012),
                Vec3::new(grid.win_hw, grid.win_hh, 0.014),
            );
            b.facade_box(
                style.trim,
                face,
                Vec3::new(uc, yc - grid.win_hh - 0.022, 0.022),
                Vec3::new(grid.win_hw + 0.03, 0.024, 0.022),
            );
        }
    }
}
