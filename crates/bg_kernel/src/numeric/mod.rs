//! Cast-free, panic-free numeric conversion and sanitization helpers.

use glam::{IVec2, UVec2, Vec2};

const F32_CLAMP_I32: f32 = 1_000_000_000.0;
const BPS_DENOM: i64 = 10_000;

/// Returns `value` when finite, or `fallback` otherwise.
#[inline]
#[must_use]
pub(crate) const fn sanitize_f32(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

/// Converts a `u32` into `f32` without raw `as` casts.
#[inline]
#[must_use]
pub(crate) fn u32_to_f32(value: u32) -> f32 {
    UVec2::new(value, 0).as_vec2().x
}

/// Converts an `i32` into `f32` without raw `as` casts.
#[inline]
#[must_use]
pub(crate) fn i32_to_f32(value: i32) -> f32 {
    IVec2::new(value, 0).as_vec2().x
}

/// Converts a `usize` into `u32`, saturating at `u32::MAX`.
#[inline]
#[must_use]
pub(crate) fn usize_to_u32_sat(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

/// Converts a `usize` into `u8`, saturating at `u8::MAX`.
#[inline]
#[must_use]
pub(crate) fn usize_to_u8_sat(value: usize) -> u8 {
    u8::try_from(value).unwrap_or(u8::MAX)
}

/// Converts a `usize` into `u16`, saturating at `u16::MAX`.
#[inline]
#[must_use]
pub(crate) fn usize_to_u16_sat(value: usize) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

/// Converts a `u32` into `usize`, saturating at `usize::MAX`.
#[inline]
#[must_use]
pub(crate) fn u32_to_usize_sat(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

/// Converts a `usize` into `f32`, saturating at `u32::MAX`.
#[inline]
#[must_use]
pub(crate) fn usize_to_f32(value: usize) -> f32 {
    u32_to_f32(usize_to_u32_sat(value))
}

/// Converts a `usize` into `i64`, saturating at `i64::MAX`.
#[inline]
#[must_use]
pub(crate) fn usize_to_i64_sat(value: usize) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// Rounds a finite `f32` to the nearest `i32`, clamped safely within `[-1e9, 1e9]`.
#[inline]
#[must_use]
pub(crate) fn f32_to_i32_round(value: f32) -> i32 {
    if !value.is_finite() {
        return 0;
    }
    let clamped = value.clamp(-F32_CLAMP_I32, F32_CLAMP_I32).round();
    Vec2::new(clamped, 0.0).as_ivec2().x
}

/// Rounds a finite `f32` into an `i64` (for currency amounts within `±1e9`).
#[inline]
#[must_use]
pub(crate) fn f32_to_i64_round(value: f32) -> i64 {
    i64::from(f32_to_i32_round(value))
}

/// Rounds and clamps a finite `f32` into `u8`.
#[inline]
#[must_use]
pub(crate) fn f32_to_u8_clamp(value: f32) -> u8 {
    let rounded = f32_to_i32_round(value.clamp(0.0, 255.0));
    u8::try_from(rounded).unwrap_or(0)
}

/// Converts an `i64` into `f32`, clamping to the `i32` range first.
#[inline]
#[must_use]
pub(crate) fn i64_to_f32_sat(value: i64) -> f32 {
    let clamped = value.clamp(i64::from(i32::MIN), i64::from(i32::MAX));
    i32_to_f32(i32::try_from(clamped).unwrap_or(0))
}

/// Scales an `i64` amount by basis points (`10_000 = 1.0x`) using integer rounding.
#[inline]
#[must_use]
pub(crate) const fn scale_bps(amount: i64, bps: i64) -> i64 {
    let product = amount.saturating_mul(bps);
    if product >= 0 {
        product.saturating_add(BPS_DENOM / 2) / BPS_DENOM
    } else {
        product.saturating_sub(BPS_DENOM / 2) / BPS_DENOM
    }
}

/// Canonicalizes an `f32` for deterministic hashing (`-0.0` -> `+0.0`, non-finite -> `0.0`).
#[inline]
#[must_use]
pub(crate) const fn canonical_f32_bits(value: f32) -> [u8; 4] {
    if !value.is_finite() || value == 0.0 {
        0.0_f32.to_bits().to_le_bytes()
    } else {
        value.to_bits().to_le_bytes()
    }
}
