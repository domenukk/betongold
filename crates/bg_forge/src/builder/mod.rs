//! Shared tactile architectural diorama geometry helpers built atop `glb_kit`.

pub mod facade;
pub mod foliage;
pub mod shapes;

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::glb_kit::{
    math::{UvRect, Vec3, wall_point},
    mesh::{NodeMeshBuilder, VertexAoSpec, add_axis_box, add_box, add_prism_loft, add_swept_tube},
    window::RecessedWindowConfig,
};

pub use facade::{
    PenthouseSpec, add_curtain_wall_penthouse, add_horizon_window_grid, add_pergola,
    add_roof_skylight_and_hvac,
};
pub use foliage::{
    CanopyColorAnchor, LeafCrownSpec, add_geranium_box, add_leaf_card, add_leaf_card_crown,
    add_linden_foliage_tree, add_mini_foliage_tree, add_planter_shrub_cards,
    apply_foliage_vertex_colors,
};
pub use shapes::{SmoothEllipsoidSpec, add_smooth_ellipsoid, add_wheel_x};

use crate::ids::MaterialSlot;

/// Full `[0, 1]` UV rectangle.
pub const FULL_UV: UvRect = UvRect::new(0.0, 0.0, 1.0, 1.0);

/// Facade cardinal yaw facing `-Z` (north / front).
pub const YAW_NORTH: f64 = 0.0;
/// Facade cardinal yaw facing `+Z` (south / back).
pub const YAW_SOUTH: f64 = PI;
/// Facade cardinal yaw facing `-X` (west / left).
pub const YAW_WEST: f64 = FRAC_PI_2;
/// Facade cardinal yaw facing `+X` (east / right).
pub const YAW_EAST: f64 = -FRAC_PI_2;

/// Horizontal 2D coordinate (`x`, `z`) in meters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    /// Horizontal X offset (`m`).
    pub x: f64,
    /// Horizontal Z offset (`m`).
    pub z: f64,
}

impl Point2 {
    /// Creates a new 2D horizontal point.
    #[must_use]
    pub const fn new(x: f64, z: f64) -> Self {
        Self { x, z }
    }
}

/// Returns the four symmetric corner points `(±x, ±z)`.
#[must_use]
pub const fn symmetric_corners(x: f64, z: f64) -> [Point2; 4] {
    [
        Point2::new(-x, -z),
        Point2::new(x, -z),
        Point2::new(-x, z),
        Point2::new(x, z),
    ]
}

/// Horizontal 2D offset used in footprints and placement specs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanRect {
    /// Center X (`m`).
    pub cx: f64,
    /// Center Z (`m`).
    pub cz: f64,
    /// Half-width along X (`m`).
    pub hx: f64,
    /// Half-depth along Z (`m`).
    pub hz: f64,
}

impl PlanRect {
    /// Creates a centered plan rectangle around `(0.0, 0.0)`.
    #[must_use]
    pub const fn centered(hx: f64, hz: f64) -> Self {
        Self {
            cx: 0.0,
            cz: 0.0,
            hx,
            hz,
        }
    }

    /// Creates a plan rectangle at `(cx, cz)`.
    #[must_use]
    pub const fn at(cx: f64, cz: f64, hx: f64, hz: f64) -> Self {
        Self { cx, cz, hx, hz }
    }

    /// Returns a copy expanded (or shrunk if negative) on both horizontal axes.
    #[must_use]
    pub const fn expand(self, dx: f64, dz: f64) -> Self {
        Self {
            cx: self.cx,
            cz: self.cz,
            hx: self.hx + dx,
            hz: self.hz + dz,
        }
    }
}

/// Facade plane specification used for pierced walls, balconies, awnings, and dormers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacadePlane {
    /// Origin on the exterior wall face (at `y = 0.0`).
    pub origin: Vec3,
    /// Outward yaw (`0.0` faces `-Z`).
    pub yaw: f64,
    /// Half-width of this facade along its tangent (`m`).
    pub half_w: f64,
}

/// Returns the four exterior facade planes of a [`PlanRect`].
#[must_use]
pub fn rect_facades(rect: PlanRect) -> [FacadePlane; 4] {
    [
        FacadePlane {
            origin: Vec3::new(rect.cx, 0.0, rect.cz - rect.hz),
            yaw: YAW_NORTH,
            half_w: rect.hx,
        },
        FacadePlane {
            origin: Vec3::new(rect.cx, 0.0, rect.cz + rect.hz),
            yaw: YAW_SOUTH,
            half_w: rect.hx,
        },
        FacadePlane {
            origin: Vec3::new(rect.cx - rect.hx, 0.0, rect.cz),
            yaw: YAW_WEST,
            half_w: rect.hz,
        },
        FacadePlane {
            origin: Vec3::new(rect.cx + rect.hx, 0.0, rect.cz),
            yaw: YAW_EAST,
            half_w: rect.hz,
        },
    ]
}

/// Styling bundle for pierced recessed facade walls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FacadeStyle {
    /// Exterior masonry/plaster material.
    pub wall: MaterialSlot,
    /// Sill, lintel, and jamb surround material.
    pub trim: MaterialSlot,
    /// Window sash and cross-mullion material.
    pub frame: MaterialSlot,
    /// Lit interior glazing material.
    pub win_lit: MaterialSlot,
    /// Dark unlit glazing material.
    pub win_dark: MaterialSlot,
}

/// Parameters for laying out a multi-floor grid of pierced recessed windows on a facade.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowGridSpec {
    /// Bottom elevation of the wall band (`m`).
    pub y_bot: f64,
    /// Top elevation of the wall band (`m`).
    pub y_top: f64,
    /// Number of horizontal window bays.
    pub cols: u32,
    /// Number of stacked stories in the band.
    pub rows: u32,
    /// Horizontal window half-width (`m`).
    pub win_hw: f64,
    /// Vertical window half-height (`m`).
    pub win_hh: f64,
    /// Deterministic seed controlling which windows are warmly lit.
    pub seed: u32,
}

/// Diorama-scale recessed window reveal dimensions tuned for `~1.0 m` story heights.
#[must_use]
pub const fn diorama_window_cfg() -> RecessedWindowConfig {
    RecessedWindowConfig {
        recess_depth_m: 0.18,
        cavity_extra_depth_m: 0.05,
        glass_inset_m: 0.145,
        mullion_inset_m: 0.095,
        sill_proj_m: 0.062,
        jamb_width_m: 0.040,
        frame_bar_m: 0.018,
        mullion_bar_m: 0.015,
        shutter_ratio: 0.0,
        sash_half_depth_m: 0.010,
        mullion_half_depth_m: 0.009,
    }
}

/// Slim recessed window config suited for narrow dormers, towers, and Plattenbau panels.
#[must_use]
pub const fn slim_window_cfg() -> RecessedWindowConfig {
    RecessedWindowConfig {
        recess_depth_m: 0.16,
        cavity_extra_depth_m: 0.04,
        glass_inset_m: 0.140,
        mullion_inset_m: 0.088,
        sill_proj_m: 0.048,
        jamb_width_m: 0.032,
        frame_bar_m: 0.014,
        mullion_bar_m: 0.012,
        shutter_ratio: 0.0,
        sash_half_depth_m: 0.008,
        mullion_half_depth_m: 0.008,
    }
}

/// Deterministic boolean hash controlling balanced warm/dark window illumination (`~34%` lit).
#[must_use]
pub const fn is_window_lit(seed: u32, face: u32, row: u32, col: u32) -> bool {
    let mut h = seed
        .wrapping_mul(0x9E37_79B9)
        .wrapping_add(face.wrapping_mul(0x85EB_CA6B))
        .wrapping_add(row.wrapping_mul(0xC2B2_AE35))
        .wrapping_add(col.wrapping_mul(0x27D4_EB2F));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h % 100) < 34
}

/// Finished procedural mesh bundle pairing its `glb_kit` builder and foliage crown anchors.
#[derive(Debug)]
pub struct BuiltMesh {
    /// Completed `glb_kit` node mesh builder with baked ground/crevice AO.
    pub builder: NodeMeshBuilder,
    /// Foliage crown anchors used to tint `FoliageCard` `COLOR_0` linear-RGB vertex colors.
    pub foliage_anchors: Vec<CanopyColorAnchor>,
}

/// Thin architectural wrapper over [`NodeMeshBuilder`].
#[derive(Debug)]
pub struct ForgeBuilder {
    inner: NodeMeshBuilder,
    foliage_anchors: Vec<CanopyColorAnchor>,
}

impl ForgeBuilder {
    /// Creates a new builder anchored at `(0, 0, 0)`.
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            inner: NodeMeshBuilder::new(name, Vec3::ZERO),
            foliage_anchors: Vec::new(),
        }
    }

    /// Registers a foliage crown anchor for `FoliageCard` `COLOR_0` gradient painting.
    pub fn push_foliage_anchor(&mut self, anchor: CanopyColorAnchor) {
        self.foliage_anchors.push(anchor);
    }

    /// Exposes the underlying [`NodeMeshBuilder`] for specialized `glb_kit` helpers.
    pub const fn inner_mut(&mut self) -> &mut NodeMeshBuilder {
        &mut self.inner
    }

    /// Lofts closed polygon rings with outward normals and optional end caps.
    pub fn prism_loft(
        &mut self,
        mat: MaterialSlot,
        rings: &[Vec<Vec3>],
        cap_bot: bool,
        cap_top: bool,
    ) {
        add_prism_loft(
            &mut self.inner,
            mat.as_str(),
            rings,
            FULL_UV,
            cap_bot,
            cap_top,
        );
    }

    /// Bakes ground-contact and underside vertex AO into `COLOR_0` and returns the [`BuiltMesh`].
    #[must_use]
    pub fn finish(self, contact_height: f64, min_ao: f64) -> BuiltMesh {
        self.finish_mesh(contact_height, min_ao)
    }

    /// Bakes ground-contact and underside vertex AO into `COLOR_0` and returns the [`BuiltMesh`].
    #[must_use]
    pub fn finish_mesh(mut self, contact_height: f64, min_ao: f64) -> BuiltMesh {
        self.inner.bake_contact_and_crevice_ao(VertexAoSpec {
            ground_y: 0.0,
            contact_height,
            min_ao,
            underside_strength: 0.30,
        });
        BuiltMesh {
            builder: self.inner,
            foliage_anchors: self.foliage_anchors,
        }
    }

    /// Appends an axis-aligned box spanning `[y0, y1]` over `rect`.
    pub fn rect_box(&mut self, mat: MaterialSlot, rect: PlanRect, y0: f64, y1: f64) {
        let hy = 0.5 * (y1 - y0);
        if rect.hx <= 1.0e-4 || rect.hz <= 1.0e-4 || hy <= 1.0e-4 {
            return;
        }
        add_axis_box(
            &mut self.inner,
            mat.as_str(),
            Vec3::new(rect.cx, y0 + hy, rect.cz),
            Vec3::new(rect.hx, hy, rect.hz),
            FULL_UV,
        );
    }

    /// Appends an oriented box in world space.
    pub fn yaw_box(&mut self, mat: MaterialSlot, center: Vec3, half_ext: Vec3, yaw: f64) {
        if half_ext.x <= 1.0e-4 || half_ext.y <= 1.0e-4 || half_ext.z <= 1.0e-4 {
            return;
        }
        add_box(
            &mut self.inner,
            mat.as_str(),
            center,
            half_ext,
            FULL_UV,
            yaw,
            true,
        );
    }

    /// Appends a box placed in facade-local `(lat_u, y_center, out_m)` coordinates.
    pub fn facade_box(
        &mut self,
        mat: MaterialSlot,
        face: FacadePlane,
        center_local: Vec3,
        half_ext: Vec3,
    ) {
        let world_c = wall_point(
            face.origin,
            face.yaw,
            center_local.x,
            center_local.y,
            center_local.z,
        );
        self.yaw_box(mat, world_c, half_ext, face.yaw);
    }

    /// Appends an 8-sided chamfered rectangular slab spanning `[y0, y1]`.
    pub fn chamfered_slab(
        &mut self,
        mat: MaterialSlot,
        rect: PlanRect,
        y0: f64,
        y1: f64,
        bevel: f64,
    ) {
        if y1 - y0 <= 1.0e-4 {
            return;
        }
        let b = bevel.clamp(0.0, rect.hx.min(rect.hz) * 0.45);
        if b <= 1.0e-4 {
            self.rect_box(mat, rect, y0, y1);
            return;
        }
        let rings = [chamfer_ring(rect, y0, b), chamfer_ring(rect, y1, b)];
        add_prism_loft(&mut self.inner, mat.as_str(), &rings, FULL_UV, true, true);
    }

    /// Appends a grounded 2-tier dressed stone plinth flush at `y = 0.0`.
    pub fn stepped_plinth(&mut self, mat: MaterialSlot, rect: PlanRect, height: f64) {
        self.stepped_plinth_from(mat, rect, 0.0, height);
    }

    /// Appends a 3-tier dressed stone plinth spanning `[y0, y0 + height]`.
    pub fn stepped_plinth_from(&mut self, mat: MaterialSlot, rect: PlanRect, y0: f64, height: f64) {
        let foot_h = (height * 0.24).clamp(0.06, 0.20);
        let cap_h = (height * 0.16).clamp(0.05, 0.14);
        let y_mid = y0 + foot_h;
        let y_cap = y0 + height - cap_h;
        self.chamfered_slab(mat, rect.expand(0.06, 0.06), y0, y_mid, 0.06);
        self.chamfered_slab(mat, rect.expand(0.03, 0.03), y_mid, y_cap, 0.04);
        self.chamfered_slab(mat, rect.expand(0.07, 0.07), y_cap, y0 + height, 0.06);
    }

    /// Appends a crisp 2-step overhanging cornice or belt-course band.
    pub fn cornice_band(
        &mut self,
        mat: MaterialSlot,
        rect: PlanRect,
        y_bot: f64,
        height: f64,
        overhang: f64,
    ) {
        let mid_y = 0.42_f64.mul_add(height, y_bot);
        self.chamfered_slab(
            mat,
            rect.expand(overhang * 0.55, overhang * 0.55),
            y_bot,
            mid_y,
            0.03,
        );
        self.chamfered_slab(
            mat,
            rect.expand(overhang, overhang),
            mid_y,
            y_bot + height,
            0.04,
        );
    }

    /// Appends a vertical flat-ended cylinder or tapered polygonal frustum.
    pub fn cylinder(&mut self, mat: MaterialSlot, spec: FrustumSpec) {
        if spec.y1 - spec.y0 <= 1.0e-4 || spec.segs < 3 {
            return;
        }
        let r_bot = spec.r_bot.max(0.004);
        let r_top = spec.r_top.max(0.004);
        let bot = circle_ring(spec.cx, spec.cz, spec.y0, r_bot, spec.segs, spec.yaw_offset);
        let top = circle_ring(spec.cx, spec.cz, spec.y1, r_top, spec.segs, spec.yaw_offset);
        add_prism_loft(
            &mut self.inner,
            mat.as_str(),
            &[bot, top],
            FULL_UV,
            true,
            true,
        );
    }

    /// Appends a swept cylindrical tube along `pts`.
    pub fn tube(&mut self, mat: MaterialSlot, pts: &[Vec3], radius: f64, segs: usize) {
        add_swept_tube(
            &mut self.inner,
            mat.as_str(),
            pts,
            radius,
            segs,
            FULL_UV,
            true,
        );
    }

    /// Appends a smooth analytical-normal ellipsoid (with optional upward foliage crown bias).
    pub fn smooth_ellipsoid(&mut self, mat: MaterialSlot, spec: SmoothEllipsoidSpec) {
        add_smooth_ellipsoid(self, mat, spec);
    }

    /// Appends a vehicle wheel oriented around the `X` axle with tire and metallic hubcap.
    pub fn wheel_x(&mut self, center: Vec3, radius: f64, half_width: f64, segs: u32) {
        add_wheel_x(self, center, radius, half_width, segs);
    }

    /// Appends a closed faceted ellipsoid lobe (ideal for domes and faceted steel spheres).
    pub fn ellipsoid(&mut self, mat: MaterialSlot, center: Vec3, radii: Vec3, lat: u32, lon: u32) {
        let lat_n = lat.max(3);
        let lon_n = lon.max(5);
        let mut rings = Vec::with_capacity(usize::try_from(lat_n + 1).unwrap_or(4));
        for i in 0..=lat_n {
            let t = f64::from(i) / f64::from(lat_n);
            let phi = t.mul_add(PI, -FRAC_PI_2);
            let cos_p = phi.cos().max(0.02);
            let y = radii.y.mul_add(phi.sin(), center.y);
            let mut ring = Vec::with_capacity(usize::try_from(lon_n).unwrap_or(6));
            for j in 0..lon_n {
                let theta = TAU * f64::from(j) / f64::from(lon_n);
                ring.push(Vec3::new(
                    (radii.x * cos_p).mul_add(theta.cos(), center.x),
                    y,
                    (radii.z * cos_p).mul_add(theta.sin(), center.z),
                ));
            }
            rings.push(ring);
        }
        add_prism_loft(&mut self.inner, mat.as_str(), &rings, FULL_UV, true, true);
    }

    /// Appends a lofted frustum between two rectangles (used for pitched roofs & spires).
    pub fn rect_frustum(
        &mut self,
        mat: MaterialSlot,
        bot_rect: PlanRect,
        top_rect: PlanRect,
        y_bot: f64,
        y_top: f64,
    ) {
        let r_bot = rect_ring(bot_rect, y_bot);
        let r_top = rect_ring(top_rect, y_top);
        add_prism_loft(
            &mut self.inner,
            mat.as_str(),
            &[r_bot, r_top],
            FULL_UV,
            true,
            true,
        );
    }

    /// Appends a pitched hip roof with overhanging eave trim and crisp ridge cap.
    pub fn hip_roof(
        &mut self,
        roof_mat: MaterialSlot,
        trim_mat: MaterialSlot,
        rect: PlanRect,
        y_eave: f64,
        height: f64,
    ) {
        let eave = rect.expand(0.11, 0.11);
        self.rect_box(trim_mat, eave, y_eave, y_eave + 0.08);
        let top = if eave.hx >= eave.hz {
            PlanRect::at(eave.cx, eave.cz, (eave.hx - eave.hz * 0.72).max(0.12), 0.10)
        } else {
            PlanRect::at(eave.cx, eave.cz, 0.10, (eave.hz - eave.hx * 0.72).max(0.12))
        };
        let y_base = y_eave + 0.08;
        let y_peak = y_base + height;
        self.rect_frustum(roof_mat, eave, top, y_base, y_peak);
        self.rect_box(trim_mat, top.expand(0.03, 0.03), y_peak, y_peak + 0.07);
    }

    /// Appends a classic two-slope Berlin Gründerzeit mansard roof with crisp curb molding.
    pub fn mansard_roof(
        &mut self,
        roof_mat: MaterialSlot,
        trim_mat: MaterialSlot,
        rect: PlanRect,
        y_eave: f64,
        total_h: f64,
    ) {
        let eave = rect.expand(0.10, 0.10);
        let h_lower = total_h * 0.62;
        let h_upper = total_h - h_lower;
        let mid_rect = rect.expand(-0.22, -0.22);
        let top_rect = if mid_rect.hx >= mid_rect.hz {
            PlanRect::at(
                mid_rect.cx,
                mid_rect.cz,
                (mid_rect.hx * 0.42).max(0.28),
                (mid_rect.hz * 0.28).max(0.20),
            )
        } else {
            PlanRect::at(
                mid_rect.cx,
                mid_rect.cz,
                (mid_rect.hx * 0.28).max(0.20),
                (mid_rect.hz * 0.42).max(0.28),
            )
        };
        let y_mid = y_eave + h_lower;
        let y_top = y_eave + total_h;
        self.rect_box(trim_mat, eave, y_eave, y_eave + 0.07);
        self.rect_frustum(roof_mat, eave, mid_rect, y_eave + 0.06, y_mid);
        self.rect_box(
            trim_mat,
            mid_rect.expand(0.04, 0.04),
            y_mid - 0.02,
            y_mid + 0.05,
        );
        self.rect_frustum(roof_mat, mid_rect, top_rect, y_mid + 0.04, y_top);
        self.rect_box(
            trim_mat,
            top_rect.expand(0.02, 0.02),
            y_top - 0.01,
            y_top + (h_upper * 0.12).clamp(0.04, 0.08),
        );
    }

    /// Appends a pitched gable roof running along `X` (`along_x = true`) or `Z`.
    pub fn gable_roof(
        &mut self,
        roof_mat: MaterialSlot,
        trim_mat: MaterialSlot,
        rect: PlanRect,
        y_eave: f64,
        height: f64,
        along_x: bool,
    ) {
        let eave = rect.expand(0.10, 0.10);
        let top = if along_x {
            PlanRect::at(eave.cx, eave.cz, eave.hx, 0.05)
        } else {
            PlanRect::at(eave.cx, eave.cz, 0.05, eave.hz)
        };
        self.rect_box(trim_mat, eave, y_eave, y_eave + 0.07);
        self.rect_frustum(roof_mat, eave, top, y_eave + 0.06, y_eave + height);
        self.rect_box(
            trim_mat,
            top.expand(0.03, 0.03),
            y_eave + height - 0.02,
            y_eave + height + 0.06,
        );
    }

    /// Appends a charming roof dormer centered along a facade plane.
    pub fn dormer(&mut self, face: FacadePlane, spec: DormerSpec) {
        let hw = spec.width * 0.5;
        let hh = spec.height * 0.5;
        let yc = spec.y_base + hh;
        let out_c = spec.out_offset;
        self.facade_box(
            spec.wall,
            face,
            Vec3::new(spec.lat_u, yc, out_c - spec.depth * 0.5),
            Vec3::new(hw, hh, spec.depth * 0.5),
        );
        self.facade_box(
            spec.trim,
            face,
            Vec3::new(spec.lat_u, spec.y_base + 0.02, out_c + 0.03),
            Vec3::new(hw + 0.04, 0.035, 0.05),
        );
        let win_mat = if spec.lit {
            MaterialSlot::WindowLit
        } else {
            MaterialSlot::WindowDark
        };
        self.facade_box(
            win_mat,
            face,
            Vec3::new(spec.lat_u, yc + 0.02, out_c + 0.006),
            Vec3::new(hw * 0.62, hh * 0.62, 0.014),
        );
        self.facade_box(
            spec.trim,
            face,
            Vec3::new(spec.lat_u, yc + 0.02, out_c + 0.018),
            Vec3::new(0.014, hh * 0.62, 0.010),
        );
        self.facade_box(
            spec.roof,
            face,
            Vec3::new(
                spec.lat_u,
                spec.y_base + spec.height + 0.05,
                out_c - spec.depth * 0.45,
            ),
            Vec3::new(hw + 0.06, 0.055, spec.depth * 0.58),
        );
        self.facade_box(
            spec.roof,
            face,
            Vec3::new(
                spec.lat_u,
                spec.y_base + spec.height + 0.13,
                out_c - spec.depth * 0.46,
            ),
            Vec3::new(hw * 0.60, 0.045, spec.depth * 0.56),
        );
    }

    /// Appends a capped brick chimney with a small terracotta/iron flue pot.
    pub fn chimney(&mut self, body: MaterialSlot, cap: MaterialSlot, spec: ChimneySpec) {
        let base = PlanRect::at(spec.cx, spec.cz, spec.half_w, spec.half_w);
        self.rect_box(body, base, spec.y0, spec.y1);
        self.rect_box(cap, base.expand(0.05, 0.05), spec.y1, spec.y1 + 0.07);
        self.cylinder(
            MaterialSlot::RoofClay,
            FrustumSpec {
                cx: spec.cx,
                cz: spec.cz,
                y0: spec.y1 + 0.07,
                y1: spec.y1 + 0.20,
                r_bot: spec.half_w * 0.48,
                r_top: spec.half_w * 0.36,
                segs: 6,
                yaw_offset: 0.0,
            },
        );
    }

    /// Appends a pierced masonry/plaster wall band with physically recessed framed windows.
    pub fn pierced_window_grid(
        &mut self,
        face: FacadePlane,
        style: FacadeStyle,
        grid: WindowGridSpec,
        face_index: u32,
        cfg: RecessedWindowConfig,
    ) {
        facade::add_pierced_window_grid(self, face, style, grid, face_index, cfg);
    }

    /// Appends a lightweight distant-silhouette window grid for horizon perimeter blocks.
    pub fn simple_window_grid(
        &mut self,
        face: FacadePlane,
        style: FacadeStyle,
        grid: WindowGridSpec,
        face_index: u32,
    ) {
        add_horizon_window_grid(self, face, style, grid, face_index);
    }

    /// Appends a projecting Juliet balcony with slab, corner posts, top rail, and balusters.
    pub fn balcony(
        &mut self,
        face: FacadePlane,
        slab: MaterialSlot,
        rail: MaterialSlot,
        spec: BalconySpec,
    ) {
        let hw = spec.width * 0.5;
        let hd = spec.depth * 0.5;
        let rail_h = 0.28;
        self.facade_box(
            slab,
            face,
            Vec3::new(spec.lat_u, spec.y, hd),
            Vec3::new(hw, 0.045, hd),
        );
        self.facade_box(
            rail,
            face,
            Vec3::new(spec.lat_u, spec.y + rail_h, spec.depth - 0.02),
            Vec3::new(hw, 0.02, 0.02),
        );
        for sgn in [-1.0_f64, 1.0_f64] {
            self.facade_box(
                rail,
                face,
                Vec3::new(sgn.mul_add(hw - 0.02, spec.lat_u), spec.y + rail_h, hd),
                Vec3::new(0.02, 0.02, hd),
            );
        }
        let posts = spec.balusters.max(2);
        for i in 0..=posts {
            let t = f64::from(i) / f64::from(posts);
            let pu = t.mul_add(spec.width - 0.04, spec.lat_u - hw + 0.02);
            self.facade_box(
                rail,
                face,
                Vec3::new(pu, spec.y + rail_h * 0.5, spec.depth - 0.02),
                Vec3::new(0.015, rail_h * 0.5, 0.015),
            );
        }
    }

    /// Appends a sloped alternating-stripe shopfront awning projecting from a facade.
    pub fn striped_awning(
        &mut self,
        face: FacadePlane,
        mat_a: MaterialSlot,
        mat_b: MaterialSlot,
        spec: AwningSpec,
    ) {
        let count = spec.stripes.max(2);
        let stripe_w = spec.width / f64::from(count);
        let steps: u32 = 4;
        for s in 0..count {
            let mat = if s % 2 == 0 { mat_a } else { mat_b };
            let su = (f64::from(s) + 0.5).mul_add(stripe_w, spec.lat_u - spec.width * 0.5);
            for k in 0..steps {
                let t0 = f64::from(k) / f64::from(steps);
                let t1 = f64::from(k + 1) / f64::from(steps);
                let tm = f64::midpoint(t0, t1);
                let y = spec.y_top - tm * spec.drop;
                let out = tm * spec.proj;
                let seg_d = (spec.proj / f64::from(steps)) * 0.62;
                self.facade_box(
                    mat,
                    face,
                    Vec3::new(su, y, out),
                    Vec3::new(stripe_w * 0.51, 0.032, seg_d),
                );
            }
            self.facade_box(
                mat,
                face,
                Vec3::new(su, spec.y_top - spec.drop - 0.055, spec.proj),
                Vec3::new(stripe_w * 0.44, 0.055, 0.02),
            );
            self.facade_box(
                mat,
                face,
                Vec3::new(su, spec.y_top - spec.drop - 0.105, spec.proj),
                Vec3::new(stripe_w * 0.28, 0.028, 0.018),
            );
        }
    }

    /// Appends a rectangular planter box topped with layered mini leaf-sprig cards.
    pub fn planter_box(&mut self, rect: PlanRect, y0: f64, height: f64, box_mat: MaterialSlot) {
        add_planter_shrub_cards(self, rect, y0, height, box_mat);
    }

    /// Appends a miniature courtyard/rooftop tree resting on `y0` with layered leaf-sprig cards.
    pub fn mini_tree(&mut self, cx: f64, cz: f64, y0: f64, scale: f64) {
        add_mini_foliage_tree(self, cx, cz, y0, scale);
    }

    /// Appends a ground-floor shopfront/arcade band along a facade with recessed warm/dark glazing.
    pub fn ground_arcade(
        &mut self,
        face: FacadePlane,
        pier_mat: MaterialSlot,
        glass_mat: MaterialSlot,
        spec: ArcadeSpec,
    ) {
        let bays = spec.bays.max(1);
        let span = face.half_w * 2.0;
        let step = span / f64::from(bays);
        let pier_hw = (step * 0.16).clamp(0.08, 0.18);
        let lintel_h = (spec.height * 0.20).clamp(0.14, 0.26);
        let open_h = (spec.height - lintel_h).max(0.25);
        self.facade_box(
            pier_mat,
            face,
            Vec3::new(0.0, spec.y0 + open_h + lintel_h * 0.5, -0.07),
            Vec3::new(face.half_w, lintel_h * 0.5, 0.08),
        );
        for i in 0..=bays {
            let pu = f64::from(i).mul_add(step, -face.half_w);
            let clamped_hw = if i == 0 || i == bays {
                pier_hw * 1.15
            } else {
                pier_hw
            };
            self.facade_box(
                pier_mat,
                face,
                Vec3::new(pu, spec.y0 + open_h * 0.5, -0.06),
                Vec3::new(clamped_hw, open_h * 0.5, 0.08),
            );
        }
        for b in 0..bays {
            let bu = (f64::from(b) + 0.5).mul_add(step, -face.half_w);
            let bay_hw = (step * 0.5 - pier_hw).max(0.10);
            self.facade_box(
                glass_mat,
                face,
                Vec3::new(bu, spec.y0 + open_h * 0.5, -0.14),
                Vec3::new(bay_hw, open_h * 0.46, 0.02),
            );
            self.facade_box(
                MaterialSlot::MetalIron,
                face,
                Vec3::new(bu, spec.y0 + open_h * 0.5, -0.12),
                Vec3::new(0.018, open_h * 0.46, 0.015),
            );
            self.facade_box(
                MaterialSlot::MetalIron,
                face,
                Vec3::new(bu, spec.y0 + open_h * 0.72, -0.12),
                Vec3::new(bay_hw, 0.016, 0.015),
            );
        }
    }

    /// Appends a flat-roof parapet rim around `rect` starting at `y_roof`.
    pub fn parapet(
        &mut self,
        mat: MaterialSlot,
        cap: MaterialSlot,
        rect: PlanRect,
        y_roof: f64,
        height: f64,
    ) {
        let t = 0.09;
        let y1 = y_roof + height;
        let north = PlanRect::at(rect.cx, rect.cz - rect.hz + t * 0.5, rect.hx, t * 0.5);
        let south = PlanRect::at(rect.cx, rect.cz + rect.hz - t * 0.5, rect.hx, t * 0.5);
        let west = PlanRect::at(rect.cx - rect.hx + t * 0.5, rect.cz, t * 0.5, rect.hz);
        let east = PlanRect::at(rect.cx + rect.hx - t * 0.5, rect.cz, t * 0.5, rect.hz);
        for strip in [north, south, west, east] {
            self.rect_box(mat, strip, y_roof, y1);
            self.rect_box(cap, strip.expand(0.025, 0.025), y1, y1 + 0.05);
        }
    }
}

/// Parameters for [`ForgeBuilder::cylinder`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrustumSpec {
    /// Center X (`m`).
    pub cx: f64,
    /// Center Z (`m`).
    pub cz: f64,
    /// Bottom elevation (`m`).
    pub y0: f64,
    /// Top elevation (`m`).
    pub y1: f64,
    /// Bottom radius (`m`).
    pub r_bot: f64,
    /// Top radius (`m`).
    pub r_top: f64,
    /// Radial segment count.
    pub segs: u32,
    /// Initial yaw rotation (`rad`).
    pub yaw_offset: f64,
}

/// Parameters for [`ForgeBuilder::dormer`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DormerSpec {
    /// Lateral offset along the facade (`m`).
    pub lat_u: f64,
    /// Base elevation of the dormer (`m`).
    pub y_base: f64,
    /// Outward position of the dormer front face (`m`).
    pub out_offset: f64,
    /// Width (`m`).
    pub width: f64,
    /// Wall height (`m`).
    pub height: f64,
    /// Projection depth (`m`).
    pub depth: f64,
    /// Dormer cheek/front wall material.
    pub wall: MaterialSlot,
    /// Dormer hood roof material.
    pub roof: MaterialSlot,
    /// Dormer sill/mullion trim material.
    pub trim: MaterialSlot,
    /// Whether the dormer window glows warmly.
    pub lit: bool,
}

/// Parameters for [`ForgeBuilder::chimney`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChimneySpec {
    /// Center X (`m`).
    pub cx: f64,
    /// Center Z (`m`).
    pub cz: f64,
    /// Base elevation embedded in roof (`m`).
    pub y0: f64,
    /// Top elevation (`m`).
    pub y1: f64,
    /// Half-width of the square shaft (`m`).
    pub half_w: f64,
}

/// Parameters for [`ForgeBuilder::balcony`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BalconySpec {
    /// Lateral center offset along the facade (`m`).
    pub lat_u: f64,
    /// Slab elevation (`m`).
    pub y: f64,
    /// Balcony width (`m`).
    pub width: f64,
    /// Outward projection depth (`m`).
    pub depth: f64,
    /// Number of vertical baluster intervals.
    pub balusters: u32,
}

/// Parameters for [`ForgeBuilder::striped_awning`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AwningSpec {
    /// Lateral center offset (`m`).
    pub lat_u: f64,
    /// Total width (`m`).
    pub width: f64,
    /// Top attachment elevation (`m`).
    pub y_top: f64,
    /// Vertical slope drop (`m`).
    pub drop: f64,
    /// Outward projection (`m`).
    pub proj: f64,
    /// Alternating stripe count.
    pub stripes: u32,
}

/// Parameters for [`ForgeBuilder::ground_arcade`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArcadeSpec {
    /// Base elevation (`m`).
    pub y0: f64,
    /// Total height including lintel (`m`).
    pub height: f64,
    /// Number of shopfront bays.
    pub bays: u32,
}

/// Builds a 4-vertex horizontal rectangle ring at `y`.
#[must_use]
pub fn rect_ring(rect: PlanRect, y: f64) -> Vec<Vec3> {
    vec![
        Vec3::new(rect.cx - rect.hx, y, rect.cz - rect.hz),
        Vec3::new(rect.cx + rect.hx, y, rect.cz - rect.hz),
        Vec3::new(rect.cx + rect.hx, y, rect.cz + rect.hz),
        Vec3::new(rect.cx - rect.hx, y, rect.cz + rect.hz),
    ]
}

fn chamfer_ring(rect: PlanRect, y: f64, b: f64) -> Vec<Vec3> {
    let x0 = rect.cx - rect.hx;
    let x1 = rect.cx + rect.hx;
    let z0 = rect.cz - rect.hz;
    let z1 = rect.cz + rect.hz;
    vec![
        Vec3::new(x0 + b, y, z0),
        Vec3::new(x1 - b, y, z0),
        Vec3::new(x1, y, z0 + b),
        Vec3::new(x1, y, z1 - b),
        Vec3::new(x1 - b, y, z1),
        Vec3::new(x0 + b, y, z1),
        Vec3::new(x0, y, z1 - b),
        Vec3::new(x0, y, z0 + b),
    ]
}

fn circle_ring(cx: f64, cz: f64, y: f64, r: f64, segs: u32, yaw_offset: f64) -> Vec<Vec3> {
    let mut ring = Vec::with_capacity(usize::try_from(segs).unwrap_or(8));
    for i in 0..segs {
        let a = yaw_offset + TAU * f64::from(i) / f64::from(segs);
        ring.push(Vec3::new(r.mul_add(a.cos(), cx), y, r.mul_add(a.sin(), cz)));
    }
    ring
}
