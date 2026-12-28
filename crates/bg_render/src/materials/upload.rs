//! Mesh and procedural RGBA8 PBR texture upload helpers converting `bg_forge` assets into Bevy assets.

use bevy::{
    asset::{Assets, Handle, RenderAssetUsages},
    image::{Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, Mesh, PrimitiveTopology},
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use bg_forge::{
    AssetMeshId, ForgeMeshAsset, ForgeSubmesh, MaterialSlot, ProceduralTextureKind,
    ProceduralTextureSet, RgbaTexture, build_mesh_data, generate_texture_set,
};

/// Uploaded GPU handles for one procedural PBR texture triad from `bg_forge`.
#[derive(Debug, Clone)]
pub struct UploadedTextureTriad {
    /// Repeating `sRGB` albedo variation texture.
    pub albedo: Handle<Image>,
    /// Repeating linear OpenGL-style tangent-space normal map.
    pub normal: Handle<Image>,
    /// Repeating linear packed roughness/ORM texture (`G = roughness`, `B = 0` non-metallic).
    pub roughness: Handle<Image>,
}

/// Collection of all five procedural PBR texture triads uploaded once at startup.
#[derive(Debug, Clone)]
pub struct ProceduralTextureBank {
    /// Fine Berlin stucco/plaster grain.
    pub plaster: UploadedTextureTriad,
    /// Granite cobblestone/asphalt micro-relief.
    pub cobble: UploadedTextureTriad,
    /// Running-bond red/clinker brick courses.
    pub brick: UploadedTextureTriad,
    /// Scalloped terracotta/slate roof tiles.
    pub roof_tile: UploadedTextureTriad,
    /// Precast concrete panel seams.
    pub concrete: UploadedTextureTriad,
}

impl ProceduralTextureBank {
    /// Generates and uploads all five tileable procedural texture triads into `Assets<Image>`.
    #[must_use]
    pub fn build(images: &mut Assets<Image>, anisotropy: u16) -> Self {
        Self {
            plaster: upload_texture_set(
                images,
                &generate_texture_set(ProceduralTextureKind::Plaster),
                anisotropy,
            ),
            cobble: upload_texture_set(
                images,
                &generate_texture_set(ProceduralTextureKind::Cobble),
                anisotropy,
            ),
            brick: upload_texture_set(
                images,
                &generate_texture_set(ProceduralTextureKind::Brick),
                anisotropy,
            ),
            roof_tile: upload_texture_set(
                images,
                &generate_texture_set(ProceduralTextureKind::RoofTile),
                anisotropy,
            ),
            concrete: upload_texture_set(
                images,
                &generate_texture_set(ProceduralTextureKind::Concrete),
                anisotropy,
            ),
        }
    }

    /// Looks up the uploaded triad matching a [`ProceduralTextureKind`].
    #[must_use]
    pub const fn get(&self, kind: ProceduralTextureKind) -> &UploadedTextureTriad {
        match kind {
            ProceduralTextureKind::Plaster => &self.plaster,
            ProceduralTextureKind::Cobble => &self.cobble,
            ProceduralTextureKind::Brick => &self.brick,
            ProceduralTextureKind::RoofTile => &self.roof_tile,
            ProceduralTextureKind::Concrete => &self.concrete,
        }
    }
}

/// Mipmap filter mode controlling how 2×2 texel blocks are averaged across mip levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MipFilterKind {
    /// Convert sRGB -> linear, average 2×2, convert back to sRGB (albedo maps).
    SrgbAlbedo,
    /// Unpack tangent-space normal `[0,1] -> [-1,1]`, average, renormalize (normal maps).
    TangentNormal,
    /// Straight linear RGBA averaging (roughness / ORM maps).
    Linear,
}

fn srgb_to_lin(u: u8) -> f32 {
    let s = f32::from(u) / 255.0;
    if s <= 0.040_45 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

fn lin_to_srgb(l: f32) -> u8 {
    let c = l.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    let scaled = (s.clamp(0.0, 1.0) * 255.0).round();
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "scaled is clamped to [0.0, 255.0]"
    )]
    {
        scaled as u8
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Three explicit linear/sRGB/tangent-normal 2x2 mipmap box-filter kernels"
)]
fn downsample_rgba8_level(src: &[u8], src_w: u32, src_h: u32, kind: MipFilterKind) -> Vec<u8> {
    let dst_w = (src_w / 2).max(1);
    let dst_h = (src_h / 2).max(1);
    let sw = usize::try_from(src_w).unwrap_or(1);
    let sh = usize::try_from(src_h).unwrap_or(1);
    let dw = usize::try_from(dst_w).unwrap_or(1);
    let dh = usize::try_from(dst_h).unwrap_or(1);
    let mut dst = Vec::with_capacity(dw * dh * 4);

    let read_px = |x: usize, y: usize| -> [u8; 4] {
        let cx = x % sw;
        let cy = y % sh;
        let base = (cy * sw + cx) * 4;
        [
            src.get(base).copied().unwrap_or(128),
            src.get(base + 1).copied().unwrap_or(128),
            src.get(base + 2).copied().unwrap_or(128),
            src.get(base + 3).copied().unwrap_or(255),
        ]
    };

    for y in 0..dh {
        for x in 0..dw {
            let p0 = read_px(x * 2, y * 2);
            let p1 = read_px(x * 2 + 1, y * 2);
            let p2 = read_px(x * 2, y * 2 + 1);
            let p3 = read_px(x * 2 + 1, y * 2 + 1);
            let out = match kind {
                MipFilterKind::SrgbAlbedo => [
                    lin_to_srgb(
                        (srgb_to_lin(p0[0])
                            + srgb_to_lin(p1[0])
                            + srgb_to_lin(p2[0])
                            + srgb_to_lin(p3[0]))
                            * 0.25,
                    ),
                    lin_to_srgb(
                        (srgb_to_lin(p0[1])
                            + srgb_to_lin(p1[1])
                            + srgb_to_lin(p2[1])
                            + srgb_to_lin(p3[1]))
                            * 0.25,
                    ),
                    lin_to_srgb(
                        (srgb_to_lin(p0[2])
                            + srgb_to_lin(p1[2])
                            + srgb_to_lin(p2[2])
                            + srgb_to_lin(p3[2]))
                            * 0.25,
                    ),
                    u8::try_from(
                        (u16::from(p0[3])
                            + u16::from(p1[3])
                            + u16::from(p2[3])
                            + u16::from(p3[3])
                            + 2)
                            / 4,
                    )
                    .unwrap_or(255),
                ],
                MipFilterKind::TangentNormal => {
                    let unpack = |u: u8| f32::from(u) / 127.5 - 1.0;
                    let nx = unpack(p0[0]) + unpack(p1[0]) + unpack(p2[0]) + unpack(p3[0]);
                    let ny = unpack(p0[1]) + unpack(p1[1]) + unpack(p2[1]) + unpack(p3[1]);
                    let nz = unpack(p0[2]) + unpack(p1[2]) + unpack(p2[2]) + unpack(p3[2]);
                    let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1.0e-5);
                    let pack = |c: f32| {
                        let s = ((c / len * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round();
                        #[expect(
                            clippy::cast_possible_truncation,
                            clippy::cast_sign_loss,
                            reason = "packed normal component is clamped to [0.0, 255.0]"
                        )]
                        {
                            s as u8
                        }
                    };
                    [pack(nx), pack(ny), pack(nz), 255]
                }
                MipFilterKind::Linear => [
                    u8::try_from(
                        (u16::from(p0[0])
                            + u16::from(p1[0])
                            + u16::from(p2[0])
                            + u16::from(p3[0])
                            + 2)
                            / 4,
                    )
                    .unwrap_or(128),
                    u8::try_from(
                        (u16::from(p0[1])
                            + u16::from(p1[1])
                            + u16::from(p2[1])
                            + u16::from(p3[1])
                            + 2)
                            / 4,
                    )
                    .unwrap_or(128),
                    u8::try_from(
                        (u16::from(p0[2])
                            + u16::from(p1[2])
                            + u16::from(p2[2])
                            + u16::from(p3[2])
                            + 2)
                            / 4,
                    )
                    .unwrap_or(128),
                    u8::try_from(
                        (u16::from(p0[3])
                            + u16::from(p1[3])
                            + u16::from(p2[3])
                            + u16::from(p3[3])
                            + 2)
                            / 4,
                    )
                    .unwrap_or(255),
                ],
            };
            dst.extend_from_slice(&out);
        }
    }
    dst
}

/// Converts a single [`RgbaTexture`] into a repeating trilinear + anisotropic Bevy [`Image`]
/// with a full generated mipmap chain (eliminates grazing-angle cobblestone/roof moiré!).
#[must_use]
pub fn rgba_texture_to_bevy_image(
    tex: &RgbaTexture,
    kind: MipFilterKind,
    anisotropy_clamp: u16,
) -> Image {
    let width = tex.width.max(1);
    let height = tex.height.max(1);
    let expected_len = usize::try_from(width)
        .unwrap_or(1)
        .saturating_mul(usize::try_from(height).unwrap_or(1))
        .saturating_mul(4);
    let base_pixels = if tex.pixels.len() == expected_len {
        tex.pixels.clone()
    } else {
        let mut fallback = vec![128_u8; expected_len];
        let copy_len = tex.pixels.len().min(expected_len);
        fallback[..copy_len].copy_from_slice(&tex.pixels[..copy_len]);
        fallback
    };

    let mut all_bytes = Vec::with_capacity(base_pixels.len() + base_pixels.len() / 2);
    all_bytes.extend_from_slice(&base_pixels);
    let mut cur = base_pixels;
    let mut cw = width;
    let mut ch = height;
    let mut mip_count: u32 = 1;
    while cw > 1 || ch > 1 {
        let next = downsample_rgba8_level(&cur, cw, ch, kind);
        cw = (cw / 2).max(1);
        ch = (ch / 2).max(1);
        all_bytes.extend_from_slice(&next);
        cur = next;
        mip_count += 1;
    }

    let format = if kind == MipFilterKind::SrgbAlbedo {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        all_bytes,
        format,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.mip_level_count = mip_count;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: anisotropy_clamp.max(1),
        ..ImageSamplerDescriptor::default()
    });
    image
}

fn upload_texture_set(
    images: &mut Assets<Image>,
    set: &ProceduralTextureSet,
    anisotropy: u16,
) -> UploadedTextureTriad {
    UploadedTextureTriad {
        albedo: images.add(rgba_texture_to_bevy_image(
            &set.albedo,
            MipFilterKind::SrgbAlbedo,
            anisotropy,
        )),
        normal: images.add(rgba_texture_to_bevy_image(
            &set.normal,
            MipFilterKind::TangentNormal,
            anisotropy,
        )),
        roughness: images.add(rgba_texture_to_bevy_image(
            &set.roughness,
            MipFilterKind::Linear,
            anisotropy,
        )),
    }
}

/// One uploaded submesh belonging to a cached [`ForgeMeshAsset`].
#[derive(Debug, Clone)]
pub struct CachedSubmesh {
    /// Uploaded Bevy `Mesh` handle.
    pub mesh: Handle<Mesh>,
    /// Semantic material slot assigned by `bg_forge`.
    pub slot: MaterialSlot,
}

/// All uploaded submeshes and exact local-space bounds for a single [`AssetMeshId`].
#[derive(Debug, Clone)]
pub struct CachedForgeMesh {
    /// Submesh list in deterministic order.
    pub submeshes: Vec<CachedSubmesh>,
    /// Local-space AABB minimum corner (`m`).
    pub aabb_min: [f32; 3],
    /// Local-space AABB maximum corner (`m`).
    pub aabb_max: [f32; 3],
}

/// Converts a single [`ForgeSubmesh`] into a Bevy [`Mesh`] with optional `MikkTSpace` tangents.
#[must_use]
pub fn forge_submesh_to_bevy_mesh(sub: &ForgeSubmesh, generate_tangents: bool) -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let vert_count = sub.positions.len();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, sub.positions.clone());

    if sub.normals.len() == vert_count {
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, sub.normals.clone());
    } else {
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; vert_count]);
    }

    if sub.uvs.len() == vert_count {
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, sub.uvs.clone());
    } else {
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; vert_count]);
    }

    if sub.colors.len() == vert_count {
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, sub.colors.clone());
    }

    mesh.insert_indices(Indices::U32(sub.indices.clone()));

    if generate_tangents && let Err(err) = mesh.generate_tangents() {
        tracing::trace!(
            material = %sub.material_name,
            error = %err,
            "using analytical fallback tangents so Bevy 0.20 still binds normal maps"
        );
        let fallback_tangents: Vec<[f32; 4]> = (0..vert_count)
            .map(|i| {
                let n = sub.normals.get(i).copied().unwrap_or([0.0, 1.0, 0.0]);
                let up = if n[1].abs() > 0.92 {
                    [1.0_f32, 0.0, 0.0]
                } else {
                    [0.0_f32, 1.0, 0.0]
                };
                let tx = up[1] * n[2] - up[2] * n[1];
                let ty = up[2] * n[0] - up[0] * n[2];
                let tz = up[0] * n[1] - up[1] * n[0];
                let len = (tx * tx + ty * ty + tz * tz).sqrt();
                if len > 1.0e-5 {
                    [tx / len, ty / len, tz / len, 1.0]
                } else {
                    [1.0, 0.0, 0.0, 1.0]
                }
            })
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, fallback_tangents);
    }
    mesh
}

/// Pre-uploaded Bevy `Mesh` cache for all 37 [`AssetMeshId`] procedural assets.
#[derive(bevy::ecs::resource::Resource, Debug, Clone)]
pub struct ForgeMeshCatalog {
    entries: Vec<CachedForgeMesh>,
}

impl ForgeMeshCatalog {
    /// Builds and uploads all 37 procedural meshes from `bg_forge` in canonical order.
    #[must_use]
    pub fn build_all(meshes: &mut Assets<Mesh>) -> Self {
        let mut entries = Vec::with_capacity(AssetMeshId::ALL.len());
        for id in AssetMeshId::ALL {
            let asset: ForgeMeshAsset = build_mesh_data(id);
            let mut submeshes = Vec::with_capacity(asset.submeshes.len());
            for sub in &asset.submeshes {
                let needs_tangents = true;
                let handle = meshes.add(forge_submesh_to_bevy_mesh(sub, needs_tangents));
                submeshes.push(CachedSubmesh {
                    mesh: handle,
                    slot: sub.material,
                });
            }
            entries.push(CachedForgeMesh {
                submeshes,
                aabb_min: asset.aabb_min,
                aabb_max: asset.aabb_max,
            });
        }
        Self { entries }
    }

    /// Returns the cached submeshes for `id`.
    #[must_use]
    pub fn get(&self, id: AssetMeshId) -> Option<&CachedForgeMesh> {
        self.entries.get(asset_mesh_index(id))
    }

    /// Returns total uploaded submesh count across all 37 assets.
    #[must_use]
    pub fn total_submeshes(&self) -> usize {
        self.entries.iter().map(|entry| entry.submeshes.len()).sum()
    }
}

/// Maps an [`AssetMeshId`] to its dense index in `AssetMeshId::ALL`.
#[must_use]
pub const fn asset_mesh_index(id: AssetMeshId) -> usize {
    match id {
        AssetMeshId::AltbauA => 0,
        AssetMeshId::AltbauB => 1,
        AssetMeshId::AltbauC => 2,
        AssetMeshId::AltbauLux => 3,
        AssetMeshId::Plattenbau => 4,
        AssetMeshId::PlattenbauLux => 5,
        AssetMeshId::Superblock2x1 => 6,
        AssetMeshId::Superblock2x2 => 7,
        AssetMeshId::Spaeti => 8,
        AssetMeshId::MatchaBistro => 9,
        AssetMeshId::KlangwerkClub => 10,
        AssetMeshId::Heizwerk => 11,
        AssetMeshId::Polizeiwache => 12,
        AssetMeshId::MegaTower => 13,
        AssetMeshId::Rathaus => 14,
        AssetMeshId::AlexTurm => 15,
        AssetMeshId::SpreeBridge => 16,
        AssetMeshId::LindenTree => 17,
        AssetMeshId::StreetLamp => 18,
        AssetMeshId::TowerCrane => 19,
        AssetMeshId::Scaffold => 20,
        AssetMeshId::SquatBanner => 21,
        AssetMeshId::TramCar => 22,
        AssetMeshId::PoliceVan => 23,
        AssetMeshId::SpreeBarge => 24,
        AssetMeshId::Citizen => 25,
        AssetMeshId::Protester => 26,
        AssetMeshId::HorizonBlock => 27,
        AssetMeshId::ParkedCar => 28,
        AssetMeshId::QuayPier => 29,
        AssetMeshId::ParkFountain => 30,
        AssetMeshId::CafeSet => 31,
        AssetMeshId::BikeRack => 32,
        AssetMeshId::Litfass => 33,
        AssetMeshId::Ampel => 34,
        AssetMeshId::CityPark => 35,
        AssetMeshId::UbahnStation => 36,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_mesh_index_matches_canonical_all_order() {
        assert_eq!(AssetMeshId::ALL.len(), 37);
        for (idx, &id) in AssetMeshId::ALL.iter().enumerate() {
            assert_eq!(asset_mesh_index(id), idx, "index mismatch for {id:?}");
        }
    }
}
