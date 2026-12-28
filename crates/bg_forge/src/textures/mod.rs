//! Deterministic pure-Rust procedural tileable `256x256` RGBA8 PBR texture synthesis.
//!
//! Generates refined, low-contrast, seamlessly tileable `albedo`, tangent-space `normal`, and
//! `roughness` maps for plaster, cobblestone, red brick, terracotta roof tiles, and precast
//! concrete panels so facades and streets show tactile diorama micro-relief without noisy 1px
//! checkerboard aliasing.

use std::f32::consts::TAU;

use crate::ids::ProceduralTextureKind;

/// Edge resolution (in pixels) of every synthesized tileable PBR texture.
pub const TEXTURE_SIZE: u32 = 256;

/// Raw tightly-packed `RGBA8` texture image (`width * height * 4` bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaTexture {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Row-major `RGBA8` pixel data.
    pub pixels: Vec<u8>,
}

/// Complete tileable PBR texture triad (`albedo`, tangent-space `normal`, `roughness`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProceduralTextureSet {
    /// Material surface family.
    pub kind: ProceduralTextureKind,
    /// Neutral-high low-contrast `sRGB` albedo variation map (multiplies a material base color).
    pub albedo: RgbaTexture,
    /// OpenGL-style tangent-space normal map (`+X` right, `+Y` up, `+Z` out).
    pub normal: RgbaTexture,
    /// Linear roughness map packed into the green channel (`R = 255` AO, `B = 0`, `A = 255`).
    pub roughness: RgbaTexture,
}

struct SurfaceSample {
    height: f32,
    albedo_tint: [f32; 3],
    roughness: f32,
}

/// Generates all five deterministic tileable procedural PBR texture triads.
#[must_use]
pub fn generate_all_textures() -> Vec<ProceduralTextureSet> {
    ProceduralTextureKind::ALL
        .into_iter()
        .map(generate_texture_set)
        .collect()
}

/// Generates one seamlessly tileable `256x256` procedural PBR texture triad for `kind`.
#[must_use]
pub fn generate_texture_set(kind: ProceduralTextureKind) -> ProceduralTextureSet {
    let size = usize::try_from(TEXTURE_SIZE).unwrap_or(256);
    let count = size.saturating_mul(size);
    let mut heights = vec![0.5_f32; count];
    let mut albedo_px = Vec::with_capacity(count.saturating_mul(4));
    let mut rough_px = Vec::with_capacity(count.saturating_mul(4));

    for py in 0..TEXTURE_SIZE {
        for px in 0..TEXTURE_SIZE {
            let sample = eval_surface(kind, px, py, TEXTURE_SIZE);
            let idx = pixel_index(px, py, TEXTURE_SIZE);
            if let Some(slot) = heights.get_mut(idx) {
                *slot = sample.height;
            }
            albedo_px.push(unit_to_u8(sample.albedo_tint[0]));
            albedo_px.push(unit_to_u8(sample.albedo_tint[1]));
            albedo_px.push(unit_to_u8(sample.albedo_tint[2]));
            albedo_px.push(255);
            let rv = unit_to_u8(sample.roughness);
            rough_px.extend_from_slice(&[255, rv, 0, 255]);
        }
    }

    let strength = normal_strength(kind);
    let normal_px = build_normal_map(&heights, TEXTURE_SIZE, strength);
    ProceduralTextureSet {
        kind,
        albedo: RgbaTexture {
            width: TEXTURE_SIZE,
            height: TEXTURE_SIZE,
            pixels: albedo_px,
        },
        normal: RgbaTexture {
            width: TEXTURE_SIZE,
            height: TEXTURE_SIZE,
            pixels: normal_px,
        },
        roughness: RgbaTexture {
            width: TEXTURE_SIZE,
            height: TEXTURE_SIZE,
            pixels: rough_px,
        },
    }
}

const fn normal_strength(kind: ProceduralTextureKind) -> f32 {
    match kind {
        ProceduralTextureKind::Plaster => 1.45,
        ProceduralTextureKind::Cobble => 2.45,
        ProceduralTextureKind::Brick => 2.95,
        ProceduralTextureKind::RoofTile => 2.65,
        ProceduralTextureKind::Concrete => 1.95,
    }
}

fn eval_surface(kind: ProceduralTextureKind, px: u32, py: u32, size: u32) -> SurfaceSample {
    match kind {
        ProceduralTextureKind::Plaster => sample_plaster(px, py, size),
        ProceduralTextureKind::Cobble => sample_cobble(px, py, size),
        ProceduralTextureKind::Brick => sample_brick(px, py, size),
        ProceduralTextureKind::RoofTile => sample_roof_tile(px, py, size),
        ProceduralTextureKind::Concrete => sample_concrete(px, py, size),
    }
}

fn tile_fbm(px: u32, py: u32, size: u32, seed: u32) -> f32 {
    let o1 = tile_value_noise(px, py, size, 4, seed);
    let o2 = tile_value_noise(px, py, size, 8, seed.wrapping_add(31));
    let o3 = tile_value_noise(px, py, size, 16, seed.wrapping_add(67));
    let o4 = tile_value_noise(px, py, size, 32, seed.wrapping_add(113));
    o1.mul_add(0.42, o2.mul_add(0.28, o3.mul_add(0.18, o4 * 0.12)))
}

fn sample_plaster(px: u32, py: u32, size: u32) -> SurfaceSample {
    let broad = tile_fbm(px, py, size, 17);
    let fine = tile_value_noise(px, py, size, 64, 97);
    let h = broad.mul_add(0.62, fine * 0.38);
    let shade = 0.895 + h * 0.102;
    let warm = (broad - 0.5) * 0.030;
    SurfaceSample {
        height: h,
        albedo_tint: [shade + warm, shade, shade - warm * 0.5],
        roughness: 0.80 + (1.0 - h) * 0.14,
    }
}

fn sample_cobble(px: u32, py: u32, size: u32) -> SurfaceSample {
    let rows = 16_u32;
    let cols = 16_u32;
    let cell_h = size / rows;
    let cell_w = size / cols;
    let row = py / cell_h;
    let shift = if row % 2 == 1 { cell_w / 2 } else { 0 };
    let sx = (px + shift) % size;
    let col = sx / cell_w;
    let fx = frac_coord(sx % cell_w, cell_w);
    let fy = frac_coord(py % cell_h, cell_h);
    let dx = (fx - 0.5).abs() * 2.0;
    let dy = (fy - 0.5).abs() * 2.0;
    let edge = 1.0 - dx.max(dy);
    let dome = smoothstep(0.06, 0.42, edge);
    let joint = smoothstep(0.05, 0.22, edge);
    let stone_var = hash_unit(col, row, 211);
    let micro = tile_value_noise(px, py, size, 64, 307);
    let h = joint * (0.42 + dome * 0.38 + stone_var * 0.12) + micro * 0.07 + 0.02;
    let base = 0.785 + joint * (0.115 + stone_var * 0.082) + (micro - 0.5) * 0.032;
    let tint = (stone_var - 0.5) * 0.034;
    SurfaceSample {
        height: h.clamp(0.0, 1.0),
        albedo_tint: [base + tint, base, base - tint * 0.4],
        roughness: 0.74 + (1.0 - joint) * 0.18 - stone_var * 0.07,
    }
}

fn sample_brick(px: u32, py: u32, size: u32) -> SurfaceSample {
    let rows = 16_u32;
    let cols = 8_u32;
    let cell_h = size / rows;
    let cell_w = size / cols;
    let row = py / cell_h;
    let shift = if row % 2 == 1 { cell_w / 2 } else { 0 };
    let sx = (px + shift) % size;
    let col = sx / cell_w;
    let fx = frac_coord(sx % cell_w, cell_w);
    let fy = frac_coord(py % cell_h, cell_h);
    let mx = smoothstep(0.02, 0.10, fx.min(1.0 - fx));
    let my = smoothstep(0.04, 0.18, fy.min(1.0 - fy));
    let brick_mask = mx * my;
    let brick_var = hash_unit(col, row, 409);
    let grain = tile_value_noise(px, py, size, 64, 521);
    let mortar_h = 0.18 + grain * 0.06;
    let brick_h = 0.70 + brick_var * 0.12 + grain * 0.14;
    let h = mortar_h + (brick_h - mortar_h) * brick_mask;
    let mortar_rgb = [0.755, 0.742, 0.718];
    let shade = 0.835 + brick_var * 0.135 + (grain - 0.5) * 0.048;
    let shift_r = (brick_var - 0.5) * 0.055;
    let brick_rgb = [shade + shift_r, shade * 0.98, shade * 0.96 - shift_r * 0.3];
    SurfaceSample {
        height: h.clamp(0.0, 1.0),
        albedo_tint: [
            lerp(mortar_rgb[0], brick_rgb[0], brick_mask),
            lerp(mortar_rgb[1], brick_rgb[1], brick_mask),
            lerp(mortar_rgb[2], brick_rgb[2], brick_mask),
        ],
        roughness: lerp(0.93, 0.84 + (1.0 - brick_var) * 0.07, brick_mask),
    }
}

fn sample_roof_tile(px: u32, py: u32, size: u32) -> SurfaceSample {
    let u = frac_coord(px, size);
    let v = frac_coord(py, size);
    let courses = 10.0_f32;
    let cols = 14.0_f32;
    let row_f = (v * courses).fract();
    let row_i = small_floor_u32(v * courses);
    let wave = (u * cols * TAU).sin().mul_add(0.5, 0.5);
    let col_i = small_floor_u32(u * cols);
    let col_f = (u * cols).fract() - 0.5;
    let scallop = (1.0 - col_f * col_f * 3.2).clamp(0.0, 1.0);
    let tile_var = hash_unit(col_i, row_i, 613);
    let grain = tile_value_noise(px, py, size, 32, 653);
    let lip = smoothstep(0.0, 0.28, (row_f + scallop * 0.12).fract());
    let h = lip * (0.42 + wave * 0.34 + scallop * 0.14 + tile_var * 0.08) + grain * 0.06;
    let shade =
        0.790 + lip * (0.112 + wave * 0.056) + (tile_var - 0.5) * 0.068 + (grain - 0.5) * 0.030;
    SurfaceSample {
        height: h.clamp(0.0, 1.0),
        albedo_tint: [shade + 0.014, shade, shade - 0.014],
        roughness: 0.72 + (1.0 - wave) * 0.12 + (1.0 - lip) * 0.10,
    }
}

fn sample_concrete(px: u32, py: u32, size: u32) -> SurfaceSample {
    let panel_sz = 64_u32;
    let lx = frac_coord(px % panel_sz, panel_sz);
    let ly = frac_coord(py % panel_sz, panel_sz);
    let seam_x = smoothstep(0.008, 0.042, lx.min(1.0 - lx));
    let seam_y = smoothstep(0.008, 0.042, ly.min(1.0 - ly));
    let panel_mask = seam_x * seam_y;
    let panel_var = hash_unit(px / panel_sz, py / panel_sz, 701);
    let broad = tile_fbm(px, py, size, 757);
    let speckle = tile_value_noise(px, py, size, 64, 811);
    let dx = (lx - 0.5).abs();
    let dy = (ly - 0.5).abs();
    let dimple_d = (dx - 0.32).hypot(dy - 0.32);
    let dimple = 1.0 - (1.0 - smoothstep(0.012, 0.028, dimple_d)) * 0.35;
    let base_h = broad.mul_add(0.24, speckle.mul_add(0.10, 0.58 + panel_var * 0.06));
    let h = lerp(0.18, base_h * dimple, panel_mask);
    let panel_shade = (0.870 + panel_var * 0.068 + (broad - 0.5) * 0.058 + (speckle - 0.5) * 0.024)
        * (0.94 + 0.06 * dimple);
    let shade = lerp(0.790, panel_shade, panel_mask);
    SurfaceSample {
        height: h.clamp(0.0, 1.0),
        albedo_tint: [shade, shade, shade * 0.995],
        roughness: lerp(0.93, 0.84 + (1.0 - broad) * 0.07, panel_mask),
    }
}

fn build_normal_map(heights: &[f32], size: u32, strength: f32) -> Vec<u8> {
    let count = usize::try_from(size.saturating_mul(size)).unwrap_or(65_536);
    let mut out = Vec::with_capacity(count.saturating_mul(4));
    for py in 0..size {
        let ym = (py + size - 1) % size;
        let yp = (py + 1) % size;
        for px in 0..size {
            let xm = (px + size - 1) % size;
            let xp = (px + 1) % size;
            let hl = heights
                .get(pixel_index(xm, py, size))
                .copied()
                .unwrap_or(0.5);
            let hr = heights
                .get(pixel_index(xp, py, size))
                .copied()
                .unwrap_or(0.5);
            let hd = heights
                .get(pixel_index(px, ym, size))
                .copied()
                .unwrap_or(0.5);
            let hu = heights
                .get(pixel_index(px, yp, size))
                .copied()
                .unwrap_or(0.5);
            let dx = (hl - hr) * strength;
            let dy = (hd - hu) * strength;
            let dz = 1.0_f32;
            let inv_len = 1.0 / dx.mul_add(dx, dy.mul_add(dy, dz * dz)).sqrt();
            out.push(unit_to_u8((dx * inv_len).mul_add(0.5, 0.5)));
            out.push(unit_to_u8((dy * inv_len).mul_add(0.5, 0.5)));
            out.push(unit_to_u8((dz * inv_len).mul_add(0.5, 0.5)));
            out.push(255);
        }
    }
    out
}

fn tile_value_noise(px: u32, py: u32, size: u32, period: u32, seed: u32) -> f32 {
    let cell = (size / period).max(1);
    let gx = (px / cell) % period;
    let gy = (py / cell) % period;
    let gx1 = (gx + 1) % period;
    let gy1 = (gy + 1) % period;
    let fx = smoothstep(0.0, 1.0, frac_coord(px % cell, cell));
    let fy = smoothstep(0.0, 1.0, frac_coord(py % cell, cell));
    let n00 = hash_unit(gx, gy, seed);
    let n10 = hash_unit(gx1, gy, seed);
    let n01 = hash_unit(gx, gy1, seed);
    let n11 = hash_unit(gx1, gy1, seed);
    let nx0 = lerp(n00, n10, fx);
    let nx1 = lerp(n01, n11, fx);
    lerp(nx0, nx1, fy)
}

fn hash_unit(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    let low = u16::try_from(h & 0xFFFF).unwrap_or(0);
    f32::from(low) / 65_535.0
}

fn frac_coord(p: u32, denom: u32) -> f32 {
    let a = f32::from(u16::try_from(p).unwrap_or(0));
    let b = f32::from(u16::try_from(denom.max(1)).unwrap_or(1));
    a / b
}

fn small_floor_u32(val: f32) -> u32 {
    let mut acc = 0_u32;
    let mut bit = 64_u32;
    while bit > 0 {
        let cand = acc | bit;
        if f32::from(u16::try_from(cand).unwrap_or(0)) <= val {
            acc = cand;
        }
        bit >>= 1;
    }
    acc
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    (b - a).mul_add(t, a)
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1.0e-5)).clamp(0.0, 1.0);
    t * t * 2.0_f32.mul_add(-t, 3.0)
}

fn pixel_index(px: u32, py: u32, size: u32) -> usize {
    usize::try_from(py.saturating_mul(size).saturating_add(px)).unwrap_or(0)
}

fn unit_to_u8(val: f32) -> u8 {
    let scaled = val.clamp(0.0, 1.0).mul_add(255.0, 0.5);
    let mut acc = 0_u8;
    let mut bit = 128_u8;
    while bit > 0 {
        let cand = acc | bit;
        if f32::from(cand) <= scaled {
            acc = cand;
        }
        bit >>= 1;
    }
    acc
}
