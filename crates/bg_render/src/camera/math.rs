//! Pure-math spherical diorama camera helpers and exact-pose overrides.

use bevy::{
    math::{Vec2, Vec3},
    transform::components::Transform,
};

/// Minimum zoom distance (`m`) from camera target.
pub const MIN_CAMERA_DISTANCE_M: f32 = 12.0;

/// Maximum zoom distance (`m`) from camera target.
pub const MAX_CAMERA_DISTANCE_M: f32 = 135.0;

/// Minimum pitch elevation above horizon (`rad`, ~`19°`).
pub const MIN_CAMERA_PITCH_RAD: f32 = 0.33;

/// Maximum pitch elevation above horizon (`rad`, ~`72°`).
pub const MAX_CAMERA_PITCH_RAD: f32 = 1.26;

/// Minimum allowed camera target X/Z coordinate (`m`).
pub const CAMERA_TARGET_MIN_XZ_M: f32 = -6.0;

/// Maximum allowed camera target X/Z coordinate (`m`).
pub const CAMERA_TARGET_MAX_XZ_M: f32 = bg_kernel::WORLD_SIZE_M + 6.0;

/// Default vertical FOV (`deg`).
pub const DEFAULT_CAMERA_FOV_DEG: f32 = 42.0;

/// Minimum pointer drag distance (`px`) before left/middle/right drag engages camera pan/orbit.
pub const DRAG_THRESHOLD_PX: f32 = 6.0;

/// Named camera pose pair (avoids anonymous tuples).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPose {
    /// Camera world transform.
    pub transform: Transform,
    /// Clamped vertical field of view (`rad`).
    pub fov_rad: f32,
}

/// Exact camera pose override used by `betongold_capture` for canonical `views.json` shots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactCameraPose {
    /// Camera world position (`m`).
    pub position: Vec3,
    /// Camera world look-at target (`m`).
    pub target: Vec3,
    /// Vertical field of view (`deg`).
    pub fov_deg: f32,
}

impl ExactCameraPose {
    /// Constructs an [`ExactCameraPose`].
    #[must_use]
    pub const fn new(position: Vec3, target: Vec3, fov_deg: f32) -> Self {
        Self {
            position,
            target,
            fov_deg,
        }
    }

    /// Converts this override into a validated [`CameraPose`].
    #[must_use]
    pub fn to_pose(self) -> CameraPose {
        let dir = self.target - self.position;
        let up = if dir.length_squared() > 1.0e-5 && dir.normalize().y.abs() > 0.985 {
            Vec3::NEG_Z
        } else {
            Vec3::Y
        };
        let transform = if dir.length_squared() > 1.0e-6 {
            Transform::from_translation(self.position).looking_at(self.target, up)
        } else {
            Transform::from_translation(self.position)
        };
        let fov_deg = if self.fov_deg.is_finite() {
            self.fov_deg.clamp(22.0, 95.0)
        } else {
            DEFAULT_CAMERA_FOV_DEG
        };
        CameraPose {
            transform,
            fov_rad: fov_deg.to_radians(),
        }
    }
}

/// Spherical preset coordinates for a `CameraMode`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraModePreset {
    /// Orbit yaw angle around `+Y` (`rad`).
    pub yaw_rad: f32,
    /// Elevation pitch angle above horizontal (`rad`).
    pub pitch_rad: f32,
    /// Distance from target (`m`).
    pub distance_m: f32,
    /// Vertical field of view (`deg`).
    pub fov_deg: f32,
    /// Target ground elevation bias (`m`).
    pub target_y_m: f32,
}

/// Clamps a camera target into the playable Berlin diorama neighborhood bounds.
#[must_use]
pub fn clamp_camera_target(target: Vec3) -> Vec3 {
    let x = if target.x.is_finite() {
        target
            .x
            .clamp(CAMERA_TARGET_MIN_XZ_M, CAMERA_TARGET_MAX_XZ_M)
    } else {
        32.0
    };
    let y = if target.y.is_finite() {
        target.y.clamp(0.0, 14.0)
    } else {
        3.5
    };
    let z = if target.z.is_finite() {
        target
            .z
            .clamp(CAMERA_TARGET_MIN_XZ_M, CAMERA_TARGET_MAX_XZ_M)
    } else {
        32.0
    };
    Vec3::new(x, y, z)
}

/// Computes a world camera [`Transform`] from spherical coordinates anchored on `target`.
#[must_use]
pub fn transform_from_spherical(
    target: Vec3,
    yaw_rad: f32,
    pitch_rad: f32,
    distance_m: f32,
    shake_offset: Vec3,
) -> Transform {
    let pitch = pitch_rad.clamp(MIN_CAMERA_PITCH_RAD, MAX_CAMERA_PITCH_RAD);
    let dist = distance_m.clamp(MIN_CAMERA_DISTANCE_M, MAX_CAMERA_DISTANCE_M);
    let cos_p = pitch.cos();
    let offset = Vec3::new(
        dist * cos_p * yaw_rad.sin(),
        dist * pitch.sin(),
        dist * cos_p * yaw_rad.cos(),
    );
    let eye = target + offset + shake_offset;
    Transform::from_translation(eye).looking_at(target + shake_offset * 0.35, Vec3::Y)
}

/// Converts a camera-local horizontal pan vector `(right, forward)` into world-space `(dx, dz)`
/// relative to `yaw_rad`.
#[must_use]
pub fn yaw_relative_pan_xz(yaw_rad: f32, right_input: f32, forward_input: f32) -> Vec2 {
    let sin_y = yaw_rad.sin();
    let cos_y = yaw_rad.cos();
    // Forward points from eye toward target: (-sin_y, -cos_y).
    let fwd_x = -sin_y;
    let fwd_z = -cos_y;
    let right_x = cos_y;
    let right_z = -sin_y;
    Vec2::new(
        right_x.mul_add(right_input, fwd_x * forward_input),
        right_z.mul_add(right_input, fwd_z * forward_input),
    )
}

/// Computes the shortest signed angle delta `target - current` in `[-PI, PI]`.
#[must_use]
pub fn shortest_angle_delta(current: f32, target: f32) -> f32 {
    let mut diff = (target - current) % core::f32::consts::TAU;
    if diff > core::f32::consts::PI {
        diff -= core::f32::consts::TAU;
    } else if diff < -core::f32::consts::PI {
        diff += core::f32::consts::TAU;
    }
    diff
}
