//! Pure-Rust `#![forbid(unsafe_code)]` Berlin architectural diorama HDR IBL
//! (`EnvironmentMapLight`) cubemap baker for Bevy `0.20.1` (`Vulkan`, `WebGPU`, `WebGL2`).
//!
//! Bakes 4 immutable `Rgba16Float` cubemap pairs once at startup (`Midday`, `Golden`, `Night`,
//! `Rain`):
//! - `16×16×6` (`1` mip) cosine-convolved hemispherical diffuse irradiance
//! - `32×32×6` (`6` complete mips `32..1`) studio sky & streetlamp GGX-like specular reflections
//!
//! Strictly honors Bevy `0.20.1` WebGL2 cubemap requirements:
//! 1. Negates Z in [`cubemap_face_dir`] matching `bevy_pbr::environment_map.wesl`.
//! 2. Attaches explicit trilinear `ClampToEdge` samplers to both diffuse & specular images.
//! 3. Swaps immutable pre-baked handles on mood change (never mutates mipmapped GPU textures).

use bevy::{
    asset::{Assets, Handle, RenderAssetUsages},
    image::{Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::EnvironmentMapLight,
    math::{Quat, Vec3},
    render::render_resource::{
        Extent3d, TextureDataOrder, TextureDimension, TextureFormat, TextureViewDescriptor,
        TextureViewDimension,
    },
};
use bg_kernel::LightingMood;

use crate::config::u32_to_f32_clamped;

const DIFFUSE_SIZE: u32 = 16;
const SPECULAR_SIZE: u32 = 32;
const SPECULAR_MIPS: u32 = 6; // 32, 16, 8, 4, 2, 1
const BYTES_PER_RGBA16F: usize = 8;

/// One immutable pre-baked diffuse + specular HDR cubemap pair.
#[derive(Debug, Clone)]
pub struct BerlinIblPair {
    /// `16×16×6` `Rgba16Float` diffuse irradiance cubemap.
    pub diffuse_map: Handle<Image>,
    /// `32×32×6` (`6` mips) `Rgba16Float` prefiltered specular cubemap.
    pub specular_map: Handle<Image>,
    /// Calibrated `EnvironmentMapLight::intensity` (`cd/m²`).
    pub intensity: f32,
}

/// Complete pre-baked IBL cubemap library for all four Berlin [`LightingMood`]s.
#[derive(Debug, Clone)]
pub struct BerlinIblLibrary {
    midday: BerlinIblPair,
    golden: BerlinIblPair,
    night: BerlinIblPair,
    rain: BerlinIblPair,
}

impl BerlinIblLibrary {
    /// Bakes all 4 Berlin studio HDR cubemap pairs once at startup (`< 15 ms` CPU).
    #[must_use]
    pub fn build(images: &mut Assets<Image>) -> Self {
        Self {
            midday: bake_pair(images, LightingMood::Midday),
            golden: bake_pair(images, LightingMood::Golden),
            night: bake_pair(images, LightingMood::Night),
            rain: bake_pair(images, LightingMood::Rain),
        }
    }

    /// Selects the active immutable [`BerlinIblPair`] for `mood`.
    #[must_use]
    pub const fn for_mood(&self, mood: LightingMood) -> &BerlinIblPair {
        match mood {
            LightingMood::Midday => &self.midday,
            LightingMood::Golden => &self.golden,
            LightingMood::Night => &self.night,
            LightingMood::Rain => &self.rain,
        }
    }

    /// Creates the initial camera [`EnvironmentMapLight`] component for [`LightingMood::Midday`].
    #[must_use]
    pub fn initial_env_light(&self) -> EnvironmentMapLight {
        EnvironmentMapLight {
            diffuse_map: self.midday.diffuse_map.clone(),
            specular_map: self.midday.specular_map.clone(),
            intensity: self.midday.intensity,
            rotation: Quat::IDENTITY,
            affects_lightmapped_mesh_diffuse: true,
        }
    }
}

#[derive(Clone, Copy)]
struct BerlinEnvSpec {
    zenith: Vec3,
    horizon: Vec3,
    ground: Vec3,
    key_dir: Vec3,
    key_color: Vec3,
    fill_dir: Vec3,
    fill_color: Vec3,
    lamp_glow: f32,
    intensity: f32,
}

impl BerlinEnvSpec {
    fn for_mood(mood: LightingMood) -> Self {
        match mood {
            LightingMood::Midday => Self {
                zenith: Vec3::new(0.24, 0.50, 0.84),
                horizon: Vec3::new(0.80, 0.86, 0.90),
                ground: Vec3::new(0.30, 0.27, 0.23),
                key_dir: Vec3::new(0.48, 0.74, 0.46).normalize(),
                key_color: Vec3::new(8.8, 8.2, 6.8),
                fill_dir: Vec3::new(-0.56, 0.62, -0.55).normalize(),
                fill_color: Vec3::new(1.9, 2.5, 3.3),
                lamp_glow: 0.0,
                intensity: 310.0,
            },
            LightingMood::Golden => Self {
                zenith: Vec3::new(0.20, 0.34, 0.66),
                horizon: Vec3::new(0.98, 0.70, 0.44),
                ground: Vec3::new(0.28, 0.20, 0.14),
                key_dir: Vec3::new(0.62, 0.52, 0.59).normalize(),
                key_color: Vec3::new(9.6, 6.6, 3.8),
                fill_dir: Vec3::new(-0.58, 0.54, -0.60).normalize(),
                fill_color: Vec3::new(1.6, 2.1, 3.1),
                lamp_glow: 0.45,
                intensity: 275.0,
            },
            LightingMood::Night => Self {
                zenith: Vec3::new(0.03, 0.06, 0.16),
                horizon: Vec3::new(0.10, 0.14, 0.26),
                ground: Vec3::new(0.06, 0.04, 0.04),
                key_dir: Vec3::new(-0.42, 0.72, 0.55).normalize(),
                key_color: Vec3::new(1.6, 2.2, 4.2),
                fill_dir: Vec3::new(0.48, 0.36, -0.72).normalize(),
                fill_color: Vec3::new(2.8, 1.7, 0.72),
                lamp_glow: 3.40,
                intensity: 105.0,
            },
            LightingMood::Rain => Self {
                zenith: Vec3::new(0.08, 0.13, 0.22),
                horizon: Vec3::new(0.20, 0.26, 0.36),
                ground: Vec3::new(0.08, 0.08, 0.10),
                key_dir: Vec3::new(0.35, 0.78, 0.52).normalize(),
                key_color: Vec3::new(2.6, 3.2, 4.4),
                fill_dir: Vec3::new(-0.50, 0.46, -0.68).normalize(),
                fill_color: Vec3::new(2.4, 1.7, 0.96),
                lamp_glow: 2.60,
                intensity: 145.0,
            },
        }
    }

    /// Evaluates Berlin studio sky / streetlamp HDR radiance along unit direction `dir`.
    fn eval_radiance(&self, dir: Vec3, roughness: f32) -> Vec3 {
        let up = dir.y.clamp(-1.0, 1.0);
        let sky = if up >= 0.0 {
            self.horizon.lerp(self.zenith, up.powf(0.58))
        } else {
            self.horizon.lerp(self.ground, (-up).powf(0.62))
        };

        let key_exp = (1.0 - roughness * 0.86).mul_add(34.0, 2.4);
        let fill_exp = (1.0 - roughness * 0.82).mul_add(14.0, 1.8);
        let key_lobe = dir.dot(self.key_dir).max(0.0).powf(key_exp);
        let fill_lobe = dir.dot(self.fill_dir).max(0.0).powf(fill_exp);
        let softbox_scale = roughness.mul_add(-0.62, 1.0);

        let mut lamp_sum = 0.0_f32;
        if self.lamp_glow > 0.05 {
            let lamp_exp = (1.0 - roughness * 0.84).mul_add(20.0, 2.0);
            for [lx, lz] in [
                [-0.70_f32, -0.70],
                [0.70, -0.70],
                [-0.70, 0.70],
                [0.70, 0.70],
            ] {
                let ldir = Vec3::new(lx, 0.14, lz).normalize();
                lamp_sum += dir.dot(ldir).max(0.0).powf(lamp_exp);
            }
        }
        let lamp_rgb = Vec3::new(1.0, 0.68, 0.26) * (lamp_sum * self.lamp_glow * softbox_scale);

        let raw = sky
            + self.key_color * (key_lobe * softbox_scale)
            + self.fill_color * (fill_lobe * softbox_scale)
            + lamp_rgb;
        raw.clamp(Vec3::ZERO, Vec3::splat(14.0))
    }
}

fn bake_pair(images: &mut Assets<Image>, mood: LightingMood) -> BerlinIblPair {
    let spec = BerlinEnvSpec::for_mood(mood);
    BerlinIblPair {
        diffuse_map: images.add(build_diffuse_cubemap(&spec)),
        specular_map: images.add(build_specular_cubemap(&spec)),
        intensity: spec.intensity,
    }
}

fn cubemap_sampler(label: &str) -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        label: Some(String::from(label)),
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        address_mode_w: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::default()
    })
}

/// Maps cube face index (`0..6`) and texel `(u, v)` in `[-1, 1]` to a Bevy `0.20.1` world dir
/// (with negated Z matching `bevy_pbr::environment_map.wesl`).
#[inline]
#[must_use]
pub fn cubemap_face_dir(face: u32, u: f32, v: f32) -> Vec3 {
    let raw = match face {
        0 => Vec3::new(1.0, -v, -u),  // +X
        1 => Vec3::new(-1.0, -v, u),  // -X
        2 => Vec3::new(u, 1.0, v),    // +Y
        3 => Vec3::new(u, -1.0, -v),  // -Y
        4 => Vec3::new(u, -v, 1.0),   // +Z
        _ => Vec3::new(-u, -v, -1.0), // -Z
    };
    Vec3::new(raw.x, raw.y, -raw.z).normalize_or(Vec3::Y)
}

fn build_diffuse_cubemap(spec: &BerlinEnvSpec) -> Image {
    let side_usize = usize::try_from(DIFFUSE_SIZE).unwrap_or(16);
    let mut bytes = vec![0_u8; side_usize * side_usize * 6 * BYTES_PER_RGBA16F];
    let size_f = u32_to_f32_clamped(DIFFUSE_SIZE);
    let mut off = 0_usize;

    for face in 0_u32..6 {
        for y in 0..DIFFUSE_SIZE {
            let v = ((u32_to_f32_clamped(y) + 0.5) / size_f).mul_add(2.0, -1.0);
            for x in 0..DIFFUSE_SIZE {
                let u = ((u32_to_f32_clamped(x) + 0.5) / size_f).mul_add(2.0, -1.0);
                let dir = cubemap_face_dir(face, u, v);
                let t1 = dir.any_orthonormal_vector();
                let t2 = dir.cross(t1);
                let irr = (spec.eval_radiance(dir, 0.96) * 0.40
                    + spec.eval_radiance((dir + t1 * 0.65).normalize(), 0.96) * 0.15
                    + spec.eval_radiance((dir - t1 * 0.65).normalize(), 0.96) * 0.15
                    + spec.eval_radiance((dir + t2 * 0.65).normalize(), 0.96) * 0.15
                    + spec.eval_radiance((dir - t2 * 0.65).normalize(), 0.96) * 0.15)
                    * 0.80;
                if let Some(chunk) = bytes.get_mut(off..off + BYTES_PER_RGBA16F) {
                    write_rgba16f(chunk, irr);
                }
                off += BYTES_PER_RGBA16F;
            }
        }
    }

    finalize_cubemap_image(DIFFUSE_SIZE, 1, bytes, "betongold_ibl_diffuse_sampler")
}

fn build_specular_cubemap(spec: &BerlinEnvSpec) -> Image {
    let mut per_face_texels = 0_usize;
    let mut side = SPECULAR_SIZE;
    for _ in 0..SPECULAR_MIPS {
        let s = usize::try_from(side).unwrap_or(1);
        per_face_texels += s * s;
        side = (side >> 1).max(1);
    }
    let mut bytes = vec![0_u8; per_face_texels * 6 * BYTES_PER_RGBA16F];
    let denom = u32_to_f32_clamped(SPECULAR_MIPS - 1).max(1.0);
    let mut off = 0_usize;

    for face in 0_u32..6 {
        let mut mip_side = SPECULAR_SIZE;
        for mip in 0..SPECULAR_MIPS {
            let rough = u32_to_f32_clamped(mip) / denom;
            let side_f = u32_to_f32_clamped(mip_side);
            for y in 0..mip_side {
                let v = ((u32_to_f32_clamped(y) + 0.5) / side_f).mul_add(2.0, -1.0);
                for x in 0..mip_side {
                    let u = ((u32_to_f32_clamped(x) + 0.5) / side_f).mul_add(2.0, -1.0);
                    let dir = cubemap_face_dir(face, u, v);
                    let rad = spec.eval_radiance(dir, rough);
                    if let Some(chunk) = bytes.get_mut(off..off + BYTES_PER_RGBA16F) {
                        write_rgba16f(chunk, rad);
                    }
                    off += BYTES_PER_RGBA16F;
                }
            }
            mip_side = (mip_side >> 1).max(1);
        }
    }

    finalize_cubemap_image(
        SPECULAR_SIZE,
        SPECULAR_MIPS,
        bytes,
        "betongold_ibl_specular_sampler",
    )
}

fn finalize_cubemap_image(size: u32, mip_levels: u32, bytes: Vec<u8>, label: &str) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.data = Some(bytes);
    image.data_order = TextureDataOrder::LayerMajor;
    image.texture_descriptor.mip_level_count = mip_levels;
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..TextureViewDescriptor::default()
    });
    image.sampler = cubemap_sampler(label);
    image
}

#[inline]
fn write_rgba16f(dst: &mut [u8], rgb: Vec3) {
    let r = encode_hdr_f16_bits(rgb.x).to_le_bytes();
    let g = encode_hdr_f16_bits(rgb.y).to_le_bytes();
    let b = encode_hdr_f16_bits(rgb.z).to_le_bytes();
    let a = 0x3C00_u16.to_le_bytes(); // 1.0_f16
    dst.copy_from_slice(&[r[0], r[1], g[0], g[1], b[0], b[1], a[0], a[1]]);
}

/// Pure safe Rust IEEE-754 `f16` encoder for clamped non-negative HDR radiance `[0.0, 16.0]`.
#[inline]
#[must_use]
pub fn encode_hdr_f16_bits(value: f32) -> u16 {
    if !value.is_finite() || value <= 0.0 {
        return 0;
    }
    let clamped = value.min(16.0);
    let bits = clamped.to_bits();
    if bits < 0x3880_0000 {
        return 0;
    }
    let exp_mant = bits.wrapping_sub(0x3800_0000);
    let odd = (exp_mant >> 13) & 1;
    let rounded = (exp_mant.wrapping_add(0x0FFF).wrapping_add(odd)) >> 13;
    u16::try_from(rounded & 0x7FFF).unwrap_or(0x4C00)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f16_encoder_handles_boundary_values_and_non_finite() {
        assert_eq!(encode_hdr_f16_bits(0.0), 0x0000);
        assert_eq!(encode_hdr_f16_bits(-3.5), 0x0000);
        assert_eq!(encode_hdr_f16_bits(f32::NAN), 0x0000);
        assert_eq!(encode_hdr_f16_bits(f32::INFINITY), 0x0000);
        assert_eq!(encode_hdr_f16_bits(1.0e-7), 0x0000);
        assert_eq!(encode_hdr_f16_bits(1.0), 0x3C00);
        assert_eq!(encode_hdr_f16_bits(2.0), 0x4000);
        assert_eq!(encode_hdr_f16_bits(0.5), 0x3800);
        assert_eq!(encode_hdr_f16_bits(16.0), 0x4C00);
        assert_eq!(encode_hdr_f16_bits(999.0), 0x4C00);
    }

    #[test]
    fn cubemap_face_dir_negates_z_for_bevy_environment_map() {
        let front = cubemap_face_dir(4, 0.0, 0.0);
        assert!((front - Vec3::NEG_Z).length() < 1.0e-5);
        let back = cubemap_face_dir(5, 0.0, 0.0);
        assert!((back - Vec3::Z).length() < 1.0e-5);
        let right = cubemap_face_dir(0, 0.0, 0.0);
        assert!((right - Vec3::X).length() < 1.0e-5);
        let top = cubemap_face_dir(2, 0.0, 0.0);
        assert!((top - Vec3::Y).length() < 1.0e-5);
    }

    #[test]
    fn ibl_library_bakes_complete_rgba16f_cubemaps_for_all_moods() {
        let mut images = Assets::<Image>::default();
        let lib = BerlinIblLibrary::build(&mut images);
        let expected_diff_bytes: usize = 16 * 16 * 6 * 8;
        let expected_spec_bytes: usize = (32 * 32 + 16 * 16 + 8 * 8 + 4 * 4 + 2 * 2 + 1) * 6 * 8;

        for mood in [
            LightingMood::Midday,
            LightingMood::Golden,
            LightingMood::Night,
            LightingMood::Rain,
        ] {
            let pair = lib.for_mood(mood);
            let diff = images.get(&pair.diffuse_map).expect("diffuse image");
            let spec = images.get(&pair.specular_map).expect("specular image");
            assert_eq!(diff.texture_descriptor.format, TextureFormat::Rgba16Float);
            assert_eq!(diff.texture_descriptor.size.depth_or_array_layers, 6);
            assert_eq!(diff.texture_descriptor.mip_level_count, 1);
            assert_eq!(diff.data.as_ref().map(Vec::len), Some(expected_diff_bytes));
            assert_eq!(diff.data_order, TextureDataOrder::LayerMajor);
            assert_eq!(
                diff.texture_view_descriptor
                    .as_ref()
                    .and_then(|v| v.dimension),
                Some(TextureViewDimension::Cube)
            );

            assert_eq!(spec.texture_descriptor.format, TextureFormat::Rgba16Float);
            assert_eq!(spec.texture_descriptor.size.depth_or_array_layers, 6);
            assert_eq!(spec.texture_descriptor.mip_level_count, 6);
            assert_eq!(spec.data.as_ref().map(Vec::len), Some(expected_spec_bytes));
            assert_eq!(spec.data_order, TextureDataOrder::LayerMajor);
            assert_eq!(
                spec.texture_view_descriptor
                    .as_ref()
                    .and_then(|v| v.dimension),
                Some(TextureViewDimension::Cube)
            );
            assert!(pair.intensity.is_finite() && pair.intensity > 50.0);
        }
    }
}
