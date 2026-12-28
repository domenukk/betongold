//! Embedded `512×512` seamless Berlin PBR texture plate decoder, wrap-around Sobel/Scharr
//! tangent-space normal & roughness/AO map generator, and alpha-coverage-preserving mipmap builder.

use bevy::{
    asset::{Assets, Handle, RenderAssetUsages},
    image::{Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use bg_forge::RgbaTexture;

use crate::materials::upload::{MipFilterKind, UploadedTextureTriad, rgba_texture_to_bevy_image};

const TEX_STUCCO: &[u8] = include_bytes!("../../../../assets/textures/tex_stucco.jpg");
const TEX_BRICK: &[u8] = include_bytes!("../../../../assets/textures/tex_brick.jpg");
const TEX_ROOF_CLAY: &[u8] = include_bytes!("../../../../assets/textures/tex_roof_clay.jpg");
const TEX_ROOF_SLATE: &[u8] = include_bytes!("../../../../assets/textures/tex_roof_slate.jpg");
const TEX_COBBLE: &[u8] = include_bytes!("../../../../assets/textures/tex_cobble.jpg");
const TEX_ASPHALT: &[u8] = include_bytes!("../../../../assets/textures/tex_asphalt.jpg");
const TEX_GRASS: &[u8] = include_bytes!("../../../../assets/textures/tex_grass.jpg");
const TEX_CONCRETE: &[u8] = include_bytes!("../../../../assets/textures/tex_concrete.jpg");
const TEX_LINDEN_LEAF: &[u8] =
    include_bytes!("../../../../assets/textures/tex_linden_leaf_sprig.png");

/// Uploaded `512×512` hybrid PBR texture bank decoded from embedded `assets/textures/tex_*` plates.
#[derive(Debug, Clone)]
pub struct HybridPbrBank {
    /// Neutral warm lime-plaster (`stucco`, tinted gently by each Altbau's pastel color).
    pub stucco: UploadedTextureTriad,
    /// Berlin red running-bond kiln brick + mortar.
    pub brick: UploadedTextureTriad,
    /// Overlapping rounded *Biberschwanz* terracotta clay roof tiles.
    pub roof_clay: UploadedTextureTriad,
    /// Overlapping charcoal-blue slate roof shingles.
    pub roof_slate: UploadedTextureTriad,
    /// Warm Berlin *Kleinsteinpflaster* granite cobblestones.
    pub cobble: UploadedTextureTriad,
    /// Weathered charcoal asphalt + aggregate + hairline tar cracks.
    pub asphalt: UploadedTextureTriad,
    /// Lush organic park turf + clover/moss patches.
    pub grass: UploadedTextureTriad,
    /// East Berlin *Plattenbau* precast concrete slabs.
    pub concrete: UploadedTextureTriad,
    /// Desaturated (`0.88` gray-lifted) clay roof albedo for serene neutral maquette neighbors.
    pub roof_clay_neutral_albedo: Handle<Image>,
    /// Desaturated (`0.88` gray-lifted) slate roof albedo for serene neutral maquette neighbors.
    pub roof_slate_neutral_albedo: Handle<Image>,
    /// Desaturated (`0.88` gray-lifted) brick albedo for neutral maquette brick facades.
    pub brick_neutral_albedo: Handle<Image>,
    /// True `sRGBA8` Berlin linden leaf sprig cutout with alpha-coverage-preserving mipmaps.
    pub linden_leaf: Handle<Image>,
}

struct PlateSpec {
    name: &'static str,
    bytes: &'static [u8],
    normal_strength: f32,
    rough_min: f32,
    rough_max: f32,
    invert_rough: bool,
}

impl HybridPbrBank {
    /// Decodes all 9 embedded `512×512` textures, derives Scharr normal & ORM maps, generates full
    /// mipmap chains, and uploads them into Bevy's `Assets<Image>`.
    #[must_use]
    pub fn build(images: &mut Assets<Image>, anisotropy: u16) -> Self {
        let cook =
            |imgs: &mut Assets<Image>, spec: PlateSpec| cook_pbr_plate(imgs, &spec, anisotropy);
        let brick_cooked = cook_pbr_plate_with_neutral(
            images,
            &PlateSpec::new("brick", TEX_BRICK, 4.2, 0.74, 0.95, true),
            anisotropy,
            NEUTRAL_BRICK_SPEC,
        );
        let roof_clay_cooked = cook_pbr_plate_with_neutral(
            images,
            &PlateSpec::new("roof_clay", TEX_ROOF_CLAY, 3.9, 0.70, 0.92, true),
            anisotropy,
            NEUTRAL_ROOF_CLAY_SPEC,
        );
        let roof_slate_cooked = cook_pbr_plate_with_neutral(
            images,
            &PlateSpec::new("roof_slate", TEX_ROOF_SLATE, 3.6, 0.58, 0.86, true),
            anisotropy,
            NEUTRAL_ROOF_SLATE_SPEC,
        );
        Self {
            stucco: cook(
                images,
                PlateSpec::new("stucco", TEX_STUCCO, 2.3, 0.78, 0.94, true),
            ),
            brick: brick_cooked.triad,
            roof_clay: roof_clay_cooked.triad,
            roof_slate: roof_slate_cooked.triad,
            cobble: cook(
                images,
                PlateSpec::new("cobble", TEX_COBBLE, 3.8, 0.68, 0.92, true),
            ),
            asphalt: cook(
                images,
                PlateSpec::new("asphalt", TEX_ASPHALT, 2.9, 0.72, 0.94, false),
            ),
            grass: cook(
                images,
                PlateSpec::new("grass", TEX_GRASS, 2.6, 0.84, 0.96, true),
            ),
            concrete: cook(
                images,
                PlateSpec::new("concrete", TEX_CONCRETE, 3.1, 0.76, 0.94, true),
            ),
            roof_clay_neutral_albedo: roof_clay_cooked.neutral_albedo,
            roof_slate_neutral_albedo: roof_slate_cooked.neutral_albedo,
            brick_neutral_albedo: brick_cooked.neutral_albedo,
            linden_leaf: images.add(cook_leaf_cutout(TEX_LINDEN_LEAF)),
        }
    }
}

fn decode_rgba8(name: &str, bytes: &[u8]) -> RgbaTexture {
    match image::load_from_memory(bytes) {
        Ok(dyn_img) => {
            let rgba = dyn_img.to_rgba8();
            RgbaTexture {
                width: rgba.width().max(1),
                height: rgba.height().max(1),
                pixels: rgba.into_raw(),
            }
        }
        Err(err) => {
            tracing::error!(plate = name, error = %err, "failed to decode embedded PBR plate");
            RgbaTexture {
                width: 2,
                height: 2,
                pixels: vec![
                    196, 196, 196, 255, 184, 184, 184, 255, 184, 184, 184, 255, 196, 196, 196, 255,
                ],
            }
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

impl PlateSpec {
    const fn new(
        name: &'static str,
        bytes: &'static [u8],
        normal_strength: f32,
        rough_min: f32,
        rough_max: f32,
        invert_rough: bool,
    ) -> Self {
        Self {
            name,
            bytes,
            normal_strength,
            rough_min,
            rough_max,
            invert_rough,
        }
    }
}

const NEUTRAL_BRICK_SPEC: NeutralAlbedoSpec = NeutralAlbedoSpec {
    desaturate: 0.88,
    luma_scale: 0.76,
    luma_lift: 0.24,
    tint: [0.98, 0.97, 0.96],
};

const NEUTRAL_ROOF_CLAY_SPEC: NeutralAlbedoSpec = NeutralAlbedoSpec {
    desaturate: 0.88,
    luma_scale: 0.76,
    luma_lift: 0.24,
    tint: [0.99, 0.97, 0.95],
};

const NEUTRAL_ROOF_SLATE_SPEC: NeutralAlbedoSpec = NeutralAlbedoSpec {
    desaturate: 0.88,
    luma_scale: 0.78,
    luma_lift: 0.22,
    tint: [0.96, 0.97, 0.99],
};

#[derive(Clone, Copy)]
struct NeutralAlbedoSpec {
    desaturate: f32,
    luma_scale: f32,
    luma_lift: f32,
    tint: [f32; 3],
}

struct CookedPlateWithNeutral {
    triad: UploadedTextureTriad,
    neutral_albedo: Handle<Image>,
}

fn build_desaturated_albedo(src: &RgbaTexture, spec: NeutralAlbedoSpec) -> RgbaTexture {
    let mut pixels = Vec::with_capacity(src.pixels.len());
    let d = spec.desaturate.clamp(0.0, 1.0);
    for chunk in src.pixels.as_chunks::<4>().0 {
        let r = f32::from(chunk[0]) / 255.0;
        let g = f32::from(chunk[1]) / 255.0;
        let b = f32::from(chunk[2]) / 255.0;
        let luma = 0.299_f32.mul_add(r, 0.587_f32.mul_add(g, 0.114 * b));
        let gray = luma
            .mul_add(spec.luma_scale, spec.luma_lift)
            .clamp(0.0, 1.0);
        let out_r = r + (gray * spec.tint[0] - r) * d;
        let out_g = g + (gray * spec.tint[1] - g) * d;
        let out_b = b + (gray * spec.tint[2] - b) * d;
        pixels.extend_from_slice(&[clamp_u8(out_r), clamp_u8(out_g), clamp_u8(out_b), chunk[3]]);
    }
    RgbaTexture {
        width: src.width,
        height: src.height,
        pixels,
    }
}

fn cook_pbr_plate_with_neutral(
    images: &mut Assets<Image>,
    spec: &PlateSpec,
    anisotropy: u16,
    neutral_spec: NeutralAlbedoSpec,
) -> CookedPlateWithNeutral {
    let albedo = decode_rgba8(spec.name, spec.bytes);
    let neutral_tex = build_desaturated_albedo(&albedo, neutral_spec);
    let triad = cook_pbr_plate_from_albedo(images, &albedo, spec, anisotropy);
    let neutral_albedo = images.add(rgba_texture_to_bevy_image(
        &neutral_tex,
        MipFilterKind::SrgbAlbedo,
        anisotropy,
    ));
    CookedPlateWithNeutral {
        triad,
        neutral_albedo,
    }
}

fn cook_pbr_plate(
    images: &mut Assets<Image>,
    spec: &PlateSpec,
    anisotropy: u16,
) -> UploadedTextureTriad {
    let albedo = decode_rgba8(spec.name, spec.bytes);
    cook_pbr_plate_from_albedo(images, &albedo, spec, anisotropy)
}

fn cook_pbr_plate_from_albedo(
    images: &mut Assets<Image>,
    albedo: &RgbaTexture,
    spec: &PlateSpec,
    anisotropy: u16,
) -> UploadedTextureTriad {
    let w = usize::try_from(albedo.width).unwrap_or(1);
    let h = usize::try_from(albedo.height).unwrap_or(1);
    let count = w * h;

    // Extract normalized perceived luminance heightfield.
    let mut lum = Vec::with_capacity(count);
    let mut min_l = 1.0_f32;
    let mut max_l = 0.0_f32;
    for chunk in albedo.pixels.as_chunks::<4>().0 {
        let cr = f32::from(chunk[0]) / 255.0;
        let cg = f32::from(chunk[1]) / 255.0;
        let cb = f32::from(chunk[2]) / 255.0;
        let luma = 0.299_f32.mul_add(cr, 0.587_f32.mul_add(cg, 0.114 * cb));
        min_l = min_l.min(luma);
        max_l = max_l.max(luma);
        lum.push(luma);
    }
    let inv_span = (max_l - min_l).max(0.08).recip();

    let sample_h = |ix: isize, iy: isize| -> f32 {
        let wx = usize::try_from(ix.rem_euclid(isize::try_from(w).unwrap_or(1))).unwrap_or(0);
        let wy = usize::try_from(iy.rem_euclid(isize::try_from(h).unwrap_or(1))).unwrap_or(0);
        let raw = lum.get(wy * w + wx).copied().unwrap_or(0.5);
        ((raw - min_l) * inv_span).clamp(0.0, 1.0)
    };

    let mut normal_px = Vec::with_capacity(count * 4);
    let mut orm_px = Vec::with_capacity(count * 4);
    let wi = isize::try_from(w).unwrap_or(1);
    let hi = isize::try_from(h).unwrap_or(1);
    let s = spec.normal_strength * 0.125;

    for y in 0..hi {
        for x in 0..wi {
            let tl = sample_h(x - 1, y - 1);
            let tc = sample_h(x, y - 1);
            let tr = sample_h(x + 1, y - 1);
            let ml = sample_h(x - 1, y);
            let mc = sample_h(x, y);
            let mr = sample_h(x + 1, y);
            let bl = sample_h(x - 1, y + 1);
            let bc = sample_h(x, y + 1);
            let br = sample_h(x + 1, y + 1);

            // Scharr 3x3 wrap-around gradient (isotropically crisp, OpenGL +Y tangent space).
            let dx = (3.0 * (tr - tl) + 10.0 * (mr - ml) + 3.0 * (br - bl)) * s;
            let dy = (3.0 * (bl - tl) + 10.0 * (bc - tc) + 3.0 * (br - tr)) * s;
            let nx = -dx;
            let ny = dy;
            let nz = 1.0_f32;
            let inv_len = (nx * nx + ny * ny + nz * nz).sqrt().max(1.0e-5).recip();
            normal_px.extend_from_slice(&[
                clamp_u8(nx * inv_len * 0.5 + 0.5),
                clamp_u8(ny * inv_len * 0.5 + 0.5),
                clamp_u8(nz * inv_len * 0.5 + 0.5),
                255,
            ]);

            // Subtle cavity AO in R, derived roughness in G, metallic=0 in B.
            let avg_nbr = (tl + tc + tr + ml + mr + bl + bc + br) * 0.125;
            let cavity = (mc - avg_nbr + 0.5).clamp(0.0, 1.0);
            let ao = 0.72_f32.mul_add(1.0, cavity * 0.28);
            let rt = if spec.invert_rough { 1.0 - mc } else { mc };
            let rough = spec.rough_min + (spec.rough_max - spec.rough_min) * rt;
            orm_px.extend_from_slice(&[clamp_u8(ao), clamp_u8(rough), 0, 255]);
        }
    }

    let normal = RgbaTexture {
        width: albedo.width,
        height: albedo.height,
        pixels: normal_px,
    };
    let orm = RgbaTexture {
        width: albedo.width,
        height: albedo.height,
        pixels: orm_px,
    };

    UploadedTextureTriad {
        albedo: images.add(rgba_texture_to_bevy_image(
            albedo,
            MipFilterKind::SrgbAlbedo,
            anisotropy,
        )),
        normal: images.add(rgba_texture_to_bevy_image(
            &normal,
            MipFilterKind::TangentNormal,
            anisotropy,
        )),
        roughness: images.add(rgba_texture_to_bevy_image(
            &orm,
            MipFilterKind::Linear,
            anisotropy,
        )),
    }
}

/// Decodes `tex_linden_leaf_sprig.png` and generates an alpha-weighted mipmap chain with slight
/// per-mip alpha coverage boost so alpha-tested trees stay lush and full at strategic zoom distances.
fn cook_leaf_cutout(bytes: &[u8]) -> Image {
    let base = decode_rgba8("linden_leaf_sprig", bytes);
    let mut cw = base.width.max(1);
    let mut ch = base.height.max(1);
    let mut all = Vec::with_capacity(base.pixels.len() + base.pixels.len() / 2);
    all.extend_from_slice(&base.pixels);
    let mut cur = base.pixels;
    let mut mip_count: u32 = 1;

    while cw > 1 || ch > 1 {
        let sw = usize::try_from(cw).unwrap_or(1);
        let sh = usize::try_from(ch).unwrap_or(1);
        let nw = (cw / 2).max(1);
        let nh = (ch / 2).max(1);
        let dw = usize::try_from(nw).unwrap_or(1);
        let dh = usize::try_from(nh).unwrap_or(1);
        let mut next = Vec::with_capacity(dw * dh * 4);
        // Gentle per-mip coverage boost counteracts alpha-test thinning without bloating silhouettes.
        let boost = if mip_count <= 3 { 1.14_f32 } else { 1.08_f32 };

        for y in 0..dh {
            for x in 0..dw {
                let coords = [
                    (x * 2, y * 2),
                    ((x * 2 + 1).min(sw - 1), y * 2),
                    (x * 2, (y * 2 + 1).min(sh - 1)),
                    ((x * 2 + 1).min(sw - 1), (y * 2 + 1).min(sh - 1)),
                ];
                let mut sum_a = 0.0_f32;
                let mut sum_r = 0.0_f32;
                let mut sum_g = 0.0_f32;
                let mut sum_b = 0.0_f32;
                for (px, py) in coords {
                    let idx = (py * sw + px) * 4;
                    let cr = f32::from(cur.get(idx).copied().unwrap_or(78)) / 255.0;
                    let cg = f32::from(cur.get(idx + 1).copied().unwrap_or(120)) / 255.0;
                    let cb = f32::from(cur.get(idx + 2).copied().unwrap_or(48)) / 255.0;
                    let ca = f32::from(cur.get(idx + 3).copied().unwrap_or(0)) / 255.0;
                    sum_r += cr * ca;
                    sum_g += cg * ca;
                    sum_b += cb * ca;
                    sum_a += ca;
                }
                let (out_r, out_g, out_b) = if sum_a > 1.0e-4 {
                    (sum_r / sum_a, sum_g / sum_a, sum_b / sum_a)
                } else {
                    (78.0 / 255.0, 120.0 / 255.0, 48.0 / 255.0)
                };
                let out_a = ((sum_a * 0.25) * boost).clamp(0.0, 1.0);
                next.extend_from_slice(&[
                    clamp_u8(out_r),
                    clamp_u8(out_g),
                    clamp_u8(out_b),
                    clamp_u8(out_a),
                ]);
            }
        }
        all.extend_from_slice(&next);
        cur = next;
        cw = nw;
        ch = nh;
        mip_count += 1;
    }

    let mut image = Image::new(
        Extent3d {
            width: base.width.max(1),
            height: base.height.max(1),
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        all,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.mip_level_count = mip_count;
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
