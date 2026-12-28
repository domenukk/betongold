//! Deterministic pure-Rust `128×128` procedural RGBA8 alpha decal textures for radial contact AO,
//! additive warm/blue night light pools, soft V-chevron Spree barge foam wakes, circular protest
//! rings, rain puddle splash ripples, and crisp circular aura/beacon rings.

use bevy::{
    asset::{Assets, Handle, RenderAssetUsages},
    image::{Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::config::{smoothstep, u32_to_f32_clamped};

const DECAL_SIZE: u32 = 128;

/// Normalized ring peak radius in `[-1, 1]` UV space for [`ProceduralDecalTextures::aura_ring`].
pub const AURA_RING_PEAK_UV_RADIUS: f32 = 0.96;

/// Uploaded procedural alpha decal textures shared across buildings, crowds, lighting, and VFX.
#[derive(Debug, Clone)]
pub struct ProceduralDecalTextures {
    /// Soft radial dark contact-AO grounding halo (`alpha 0.44 -> 0.0`).
    pub contact_ao: Handle<Image>,
    /// Soft Gaussian radial additive glow disc (tinted amber or cobalt blue by `base_color`).
    pub light_pool: Handle<Image>,
    /// Soft V-chevron translucent white foam wake for drifting Spree barges (`-Z` bow, `+Z` aft).
    pub barge_wake: Handle<Image>,
    /// Crisp glowing circular annular ring for active protest rallies.
    pub protest_ring: Handle<Image>,
    /// Delicate thin circular ripple ring for rain puddle splashes.
    pub rain_splash: Handle<Image>,
    /// Crisp white annular ring with delicate inner glow (peak at `r = 0.96`, tinted by material).
    pub aura_ring: Handle<Image>,
}

impl ProceduralDecalTextures {
    /// Synthesizes and uploads all six decal textures into `Assets<Image>`.
    #[must_use]
    pub fn build(images: &mut Assets<Image>) -> Self {
        Self {
            contact_ao: images.add(build_contact_ao_image()),
            light_pool: images.add(build_light_pool_image()),
            barge_wake: images.add(build_barge_wake_image()),
            protest_ring: images.add(build_protest_ring_image()),
            rain_splash: images.add(build_rain_splash_image()),
            aura_ring: images.add(build_aura_ring_image()),
        }
    }
}

fn clamp_u8(v: f32) -> u8 {
    let scaled = (v.clamp(0.0, 1.0) * 255.0).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "scaled is clamped strictly to [0.0, 255.0]"
    )]
    {
        scaled as u8
    }
}

fn make_clamped_rgba8_image(pixels: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: DECAL_SIZE,
            height: DECAL_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 1,
        ..ImageSamplerDescriptor::default()
    });
    image
}

fn build_contact_ao_image() -> Image {
    let n = usize::try_from(DECAL_SIZE).unwrap_or(128);
    let mut px = Vec::with_capacity(n * n * 4);
    let inv = (u32_to_f32_clamped(DECAL_SIZE) - 1.0).recip();
    for y in 0..DECAL_SIZE {
        let v = u32_to_f32_clamped(y) * inv * 2.0 - 1.0;
        for x in 0..DECAL_SIZE {
            let u = u32_to_f32_clamped(x) * inv * 2.0 - 1.0;
            // Soft rounded-square + radial blend so rectangular building footprints ground evenly.
            let r_circle = u.hypot(v);
            let r_box = (u.abs().max(0.42) - 0.42).hypot(v.abs().max(0.42) - 0.42) / 0.58;
            let r = r_circle * 0.42 + r_box * 0.58;
            let falloff = (1.0 - smoothstep(0.16, 1.0, r)).powf(1.55);
            let alpha = falloff * 0.56;
            px.extend_from_slice(&[24, 22, 26, clamp_u8(alpha)]);
        }
    }
    make_clamped_rgba8_image(px)
}

fn build_light_pool_image() -> Image {
    let dim = usize::try_from(DECAL_SIZE).unwrap_or(128);
    let mut px = Vec::with_capacity(dim * dim * 4);
    let inv = (u32_to_f32_clamped(DECAL_SIZE) - 1.0).recip();
    for py in 0..DECAL_SIZE {
        let ny = u32_to_f32_clamped(py) * inv * 2.0 - 1.0;
        for px_i in 0..DECAL_SIZE {
            let nx = u32_to_f32_clamped(px_i) * inv * 2.0 - 1.0;
            let dist = nx.hypot(ny);
            // Smooth double-Gaussian falloff (bright inner hotspot + broad warm soft halo).
            let core = (-dist * dist * 7.5).exp() * 0.65;
            let halo = (-dist * dist * 2.6).exp() * 0.35;
            let edge_cut = 1.0 - smoothstep(0.78, 1.0, dist);
            let intensity = (core + halo) * edge_cut;
            let lum = clamp_u8(intensity);
            px.extend_from_slice(&[lum, lum, lum, lum]);
        }
    }
    make_clamped_rgba8_image(px)
}

fn build_barge_wake_image() -> Image {
    let n = usize::try_from(DECAL_SIZE).unwrap_or(128);
    let mut px = Vec::with_capacity(n * n * 4);
    let inv = (u32_to_f32_clamped(DECAL_SIZE) - 1.0).recip();
    for y in 0..DECAL_SIZE {
        // t = 0 at barge stern (-Z edge of quad), t = 1 far aft (+Z edge).
        let t = u32_to_f32_clamped(y) * inv;
        for x in 0..DECAL_SIZE {
            let u = (u32_to_f32_clamped(x) * inv - 0.5).abs() * 2.0;
            // Two diverging Kelvin V-chevron foam arms starting near stern width 0.24 -> 0.86.
            let arm_center = t.mul_add(0.62, 0.22);
            let arm_width = t.mul_add(0.18, 0.08);
            let arm_dist = (u - arm_center).abs() / arm_width;
            let arm = (-arm_dist * arm_dist * 2.6).exp();
            // Secondary subtle center propeller churn strip.
            let churn = (-(u / (0.12 + t * 0.20)).powi(2) * 2.4).exp() * 0.42;
            // Gentle wavy modulation along the trailing length.
            let wave = (t * 28.0 + u * 9.0).sin().mul_add(0.16, 0.84);
            let fade_stern = smoothstep(0.0, 0.18, t);
            let fade_tail = (1.0 - smoothstep(0.18, 1.0, t)).powf(1.75);
            let fade_side = 1.0 - smoothstep(0.68, 1.0, u);
            let alpha = (arm * 0.72 + churn) * wave * fade_stern * fade_tail * fade_side * 0.36;
            px.extend_from_slice(&[228, 236, 234, clamp_u8(alpha)]);
        }
    }
    make_clamped_rgba8_image(px)
}

fn build_protest_ring_image() -> Image {
    let n = usize::try_from(DECAL_SIZE).unwrap_or(128);
    let mut px = Vec::with_capacity(n * n * 4);
    let inv = (u32_to_f32_clamped(DECAL_SIZE) - 1.0).recip();
    for y in 0..DECAL_SIZE {
        let v = u32_to_f32_clamped(y) * inv * 2.0 - 1.0;
        for x in 0..DECAL_SIZE {
            let u = u32_to_f32_clamped(x) * inv * 2.0 - 1.0;
            let r = u.hypot(v);
            let ring_dist = (r - 0.82).abs();
            let ring = (-ring_dist * ring_dist * 190.0).exp() * 0.92;
            let inner_glow = (1.0 - smoothstep(0.55, 0.82, r)) * smoothstep(0.28, 0.82, r) * 0.18;
            let outer_cut = 1.0 - smoothstep(0.92, 1.0, r);
            let alpha = (ring + inner_glow) * outer_cut;
            px.extend_from_slice(&[246, 118, 78, clamp_u8(alpha * 0.82)]);
        }
    }
    make_clamped_rgba8_image(px)
}

fn build_rain_splash_image() -> Image {
    let n = usize::try_from(DECAL_SIZE).unwrap_or(128);
    let mut px = Vec::with_capacity(n * n * 4);
    let inv = (u32_to_f32_clamped(DECAL_SIZE) - 1.0).recip();
    for y in 0..DECAL_SIZE {
        let v = u32_to_f32_clamped(y) * inv * 2.0 - 1.0;
        for x in 0..DECAL_SIZE {
            let u = u32_to_f32_clamped(x) * inv * 2.0 - 1.0;
            let r = u.hypot(v);
            let ring_dist = (r - 0.78).abs();
            let alpha =
                (-ring_dist * ring_dist * 320.0).exp() * (1.0 - smoothstep(0.88, 1.0, r)) * 0.65;
            px.extend_from_slice(&[206, 224, 244, clamp_u8(alpha)]);
        }
    }
    make_clamped_rgba8_image(px)
}

fn build_aura_ring_image() -> Image {
    let n = usize::try_from(DECAL_SIZE).unwrap_or(128);
    let mut px = Vec::with_capacity(n * n * 4);
    let inv = (u32_to_f32_clamped(DECAL_SIZE) - 1.0).recip();
    for y in 0..DECAL_SIZE {
        let v = (u32_to_f32_clamped(y) * inv).mul_add(2.0, -1.0);
        for x in 0..DECAL_SIZE {
            let u = (u32_to_f32_clamped(x) * inv).mul_add(2.0, -1.0);
            let r = u.hypot(v);
            let ring_dist = (r - AURA_RING_PEAK_UV_RADIUS).abs();
            let ring_core = (-ring_dist * ring_dist * 1800.0).exp() * 0.92;
            let ring_halo = (-ring_dist * ring_dist * 240.0).exp() * 0.28;
            let inner_wash = if r < AURA_RING_PEAK_UV_RADIUS {
                smoothstep(0.15, AURA_RING_PEAK_UV_RADIUS, r) * 0.10 + 0.04
            } else {
                0.0
            };
            let outer_cut = 1.0 - smoothstep(0.985, 1.0, r);
            let alpha = ((ring_core + ring_halo + inner_wash) * outer_cut).clamp(0.0, 1.0);
            px.extend_from_slice(&[255, 255, 255, clamp_u8(alpha)]);
        }
    }
    make_clamped_rgba8_image(px)
}
