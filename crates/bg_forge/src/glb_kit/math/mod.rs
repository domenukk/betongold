//! Double-precision 3D math, bounding-box, UV, and facade-frame helpers for `bg_forge`.

use glam::DVec3;

/// Double-precision right-handed 3D vector (`+Y` up, `-Z` forward, meters).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
    /// Horizontal X coordinate (`m`).
    pub x: f64,
    /// Vertical Y coordinate (`m`).
    pub y: f64,
    /// Horizontal Z coordinate (`m`).
    pub z: f64,
}

impl Vec3 {
    /// Zero vector `(0, 0, 0)`.
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    /// Unit upward vector `(0, 1, 0)`.
    pub const UP: Self = Self {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };

    /// Constructs a new 3D vector.
    #[must_use]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Vector addition.
    #[must_use]
    pub const fn plus(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }

    /// Vector subtraction (`self - rhs`).
    #[must_use]
    pub const fn minus(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }

    /// Scalar multiplication.
    #[must_use]
    pub const fn scale(self, s: f64) -> Self {
        Self {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }

    /// Component-wise negation (`-self`).
    #[must_use]
    pub const fn negated(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }

    /// Dot product.
    #[must_use]
    pub fn dot(self, rhs: Self) -> f64 {
        self.x.mul_add(rhs.x, self.y.mul_add(rhs.y, self.z * rhs.z))
    }

    /// Right-handed cross product.
    #[must_use]
    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y.mul_add(rhs.z, -(self.z * rhs.y)),
            y: self.z.mul_add(rhs.x, -(self.x * rhs.z)),
            z: self.x.mul_add(rhs.y, -(self.y * rhs.x)),
        }
    }

    /// Euclidean length.
    #[must_use]
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }

    /// Returns unit length vector, or [`Vec3::UP`] if degenerate.
    #[must_use]
    pub fn normalize_or_up(self) -> Self {
        let l = self.len();
        if !l.is_finite() || l <= 1.0e-12 {
            Self::UP
        } else {
            self.scale(1.0 / l)
        }
    }

    /// Converts to single-precision `[f32; 3]`.
    #[must_use]
    pub fn to_f32_array(self) -> [f32; 3] {
        DVec3::new(self.x, self.y, self.z).as_vec3().to_array()
    }
}

/// Converts a single `f64` to `f32` without raw `as` casts.
#[must_use]
pub fn f64_to_f32(v: f64) -> f32 {
    DVec3::new(v, 0.0, 0.0).as_vec3().x
}

/// Axis-aligned 3D bounding box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb3 {
    /// Minimum corner (`m`).
    pub min: Vec3,
    /// Maximum corner (`m`).
    pub max: Vec3,
}

impl Aabb3 {
    /// Inverted empty bounding box.
    pub const EMPTY: Self = Self {
        min: Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
        max: Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
    };

    /// Expands this bounding box to include `pt`.
    pub fn expand_point(&mut self, pt: Vec3) {
        self.min.x = self.min.x.min(pt.x);
        self.min.y = self.min.y.min(pt.y);
        self.min.z = self.min.z.min(pt.z);
        self.max.x = self.max.x.max(pt.x);
        self.max.y = self.max.y.max(pt.y);
        self.max.z = self.max.z.max(pt.z);
    }

    /// Returns `true` when at least one finite point has been expanded into this box.
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        self.min.x <= self.max.x && self.min.y <= self.max.y && self.min.z <= self.max.z
    }
}

/// Normalized `[u0, u1] × [v0, v1]` UV rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvRect {
    /// Left U coordinate.
    pub u0: f64,
    /// Bottom V coordinate.
    pub v0: f64,
    /// Right U coordinate.
    pub u1: f64,
    /// Top V coordinate.
    pub v1: f64,
}

impl UvRect {
    /// Creates a new UV rectangle.
    #[must_use]
    pub const fn new(u0: f64, v0: f64, u1: f64, v1: f64) -> Self {
        Self { u0, v0, u1, v1 }
    }
}

/// Computes the right-handed tangent and outward unit vectors for a facade at `yaw` radians
/// (`0.0` faces `-Z` with tangent `+X`).
#[must_use]
pub fn facade_basis(yaw: f64) -> (Vec3, Vec3) {
    let c = yaw.cos();
    let s = yaw.sin();
    let right = Vec3::new(c, 0.0, -s);
    let outward = Vec3::new(-s, 0.0, -c);
    (right, outward)
}

/// Transforms facade-local `(lat_u, y, out_m)` coordinates into world space.
#[must_use]
pub fn wall_point(origin: Vec3, yaw: f64, lat_u: f64, y: f64, out_m: f64) -> Vec3 {
    let (right, outward) = facade_basis(yaw);
    Vec3::new(
        outward.x.mul_add(out_m, right.x.mul_add(lat_u, origin.x)),
        origin.y + y,
        outward.z.mul_add(out_m, right.z.mul_add(lat_u, origin.z)),
    )
}
