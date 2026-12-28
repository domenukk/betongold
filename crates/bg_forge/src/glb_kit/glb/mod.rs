//! Strongly-typed `glTF` 2.0 `.glb` binary encoder and structural validator.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::{
    math::{Vec3, f64_to_f32},
    mesh::NodeMeshBuilder,
};

const GLB_MAGIC: u32 = 0x4654_6C67; // "glTF"
const GLB_VERSION: u32 = 2;
const CHUNK_JSON: u32 = 0x4E4F_534A; // "JSON"
const CHUNK_BIN: u32 = 0x004E_4942; // "BIN\0"
const COMPONENT_TYPE_U32: u32 = 5125;
const COMPONENT_TYPE_F32: u32 = 5126;
const TARGET_ARRAY_BUFFER: u32 = 34_962;
const TARGET_ELEMENT_ARRAY_BUFFER: u32 = 34_963;

/// Typed error returned during `glTF` 2.0 `.glb` encoding or validation.
#[derive(Debug, Error)]
pub enum GlbForgeError {
    /// No geometry primitives were present to encode.
    #[error("cannot pack empty mesh into glTF 2.0 binary")]
    EmptyGeometry,
    /// Builder referenced a material name not found in the material table.
    #[error("unknown material '{0}' referenced by primitive")]
    UnknownMaterial(String),
    /// JSON serialization or deserialization failed.
    #[error("glTF JSON error: {0}")]
    Json(#[from] serde_json::Error),
    /// Structural binary validation failed.
    #[error("invalid GLB container: {0}")]
    InvalidGlb(&'static str),
}

/// `glTF` 2.0 material alpha mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaMode {
    /// Fully opaque surface.
    Opaque,
    /// Alpha-tested cutout surface.
    Mask,
    /// Alpha-blended translucent surface.
    Blend,
}

impl AlphaMode {
    const fn as_gltf_str(self) -> &'static str {
        match self {
            Self::Opaque => "OPAQUE",
            Self::Mask => "MASK",
            Self::Blend => "BLEND",
        }
    }
}

/// Calibrated PBR material descriptor passed to [`pack_glb_bytes_with_mode`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PbrMaterialSpec<'a> {
    /// Unique semantic material name.
    pub name: &'a str,
    /// Linear RGBA base color factor.
    pub base_rgba: [f64; 4],
    /// Perceptual roughness factor (`0.0..=1.0`).
    pub roughness: f64,
    /// Metallic factor (`0.0..=1.0`).
    pub metallic: f64,
    /// Optional embedded texture index (unused in `UntexturedPbr` mode).
    pub textured: Option<usize>,
    /// Alpha mode.
    pub alpha_mode: AlphaMode,
}

/// Custom node metadata written into `node.extras`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeExtrasSpec<'a> {
    /// Culling role identifier.
    pub cull_role: &'a str,
    /// Material preset identifier.
    pub mat_preset: &'a str,
    /// Whether this node casts directional shadows.
    pub cast_shadow: bool,
}

/// Scene node specification for `.glb` packing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlbNodeSpec<'a> {
    /// Node name matching its [`NodeMeshBuilder`].
    pub name: &'a str,
    /// Local translation offset (`m`).
    pub translation: Vec3,
    /// Child node indices.
    pub children: &'a [usize],
    /// Optional strongly-typed node metadata.
    pub extras: Option<NodeExtrasSpec<'a>>,
}

/// Texture embedding strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TexturePackingMode {
    /// Pack pure metallic-roughness PBR factors without embedded image buffers.
    UntexturedPbr,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfRoot {
    asset: GltfAsset,
    scene: usize,
    scenes: Vec<GltfScene>,
    nodes: Vec<GltfNode>,
    meshes: Vec<GltfMesh>,
    materials: Vec<GltfMaterial>,
    buffers: Vec<GltfBuffer>,
    #[serde(rename = "bufferViews")]
    buffer_views: Vec<GltfBufferView>,
    accessors: Vec<GltfAccessor>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfAsset {
    version: String,
    generator: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfScene {
    nodes: Vec<usize>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfNode {
    name: String,
    mesh: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    translation: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    children: Vec<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    extras: Option<GltfNodeExtras>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfNodeExtras {
    cull_role: String,
    mat_preset: String,
    cast_shadow: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfMesh {
    name: String,
    primitives: Vec<GltfPrimitive>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfPrimitive {
    attributes: GltfAttributes,
    indices: usize,
    material: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfAttributes {
    #[serde(rename = "POSITION")]
    position: usize,
    #[serde(rename = "NORMAL")]
    normal: usize,
    #[serde(rename = "TEXCOORD_0")]
    texcoord_0: usize,
    #[serde(rename = "COLOR_0")]
    color_0: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfMaterial {
    name: String,
    #[serde(rename = "pbrMetallicRoughness")]
    pbr_metallic_roughness: GltfPbrMetallicRoughness,
    #[serde(rename = "alphaMode")]
    alpha_mode: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfPbrMetallicRoughness {
    #[serde(rename = "baseColorFactor")]
    base_color: [f32; 4],
    #[serde(rename = "metallicFactor")]
    metallic: f32,
    #[serde(rename = "roughnessFactor")]
    roughness: f32,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfBuffer {
    #[serde(rename = "byteLength")]
    byte_length: usize,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfBufferView {
    buffer: usize,
    #[serde(rename = "byteOffset")]
    byte_offset: usize,
    #[serde(rename = "byteLength")]
    byte_length: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    target: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
struct GltfAccessor {
    #[serde(rename = "bufferView")]
    buffer_view: usize,
    #[serde(rename = "componentType")]
    component_type: u32,
    count: usize,
    #[serde(rename = "type")]
    accessor_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    min: Option<[f32; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max: Option<[f32; 3]>,
}

/// Encodes `builders`, `nodes`, and `materials` into a self-contained `glTF` 2.0 `.glb` byte buffer.
///
/// # Errors
/// Returns [`GlbForgeError`] if geometry is empty, a material name is missing, or serialization fails.
pub fn pack_glb_bytes_with_mode(
    builders: &[NodeMeshBuilder],
    nodes: &[GlbNodeSpec<'_>],
    materials: &[PbrMaterialSpec<'_>],
    _images: &[&[u8]],
    generator: &str,
    _mode: TexturePackingMode,
) -> Result<Vec<u8>, GlbForgeError> {
    let mut bin: Vec<u8> = Vec::new();
    let mut buffer_views: Vec<GltfBufferView> = Vec::new();
    let mut accessors: Vec<GltfAccessor> = Vec::new();
    let mut gltf_meshes: Vec<GltfMesh> = Vec::with_capacity(builders.len());

    let gltf_materials: Vec<GltfMaterial> = materials
        .iter()
        .map(|m| GltfMaterial {
            name: m.name.to_owned(),
            pbr_metallic_roughness: GltfPbrMetallicRoughness {
                base_color: [
                    f64_to_f32(m.base_rgba[0]),
                    f64_to_f32(m.base_rgba[1]),
                    f64_to_f32(m.base_rgba[2]),
                    f64_to_f32(m.base_rgba[3]),
                ],
                metallic: f64_to_f32(m.metallic),
                roughness: f64_to_f32(m.roughness),
            },
            alpha_mode: m.alpha_mode.as_gltf_str().to_owned(),
        })
        .collect();

    for builder in builders {
        let mesh = pack_builder_mesh(
            builder,
            materials,
            &mut bin,
            &mut buffer_views,
            &mut accessors,
        )?;
        gltf_meshes.push(mesh);
    }

    pad_to_4(&mut bin, 0x00);

    let gltf_nodes = build_gltf_nodes(nodes, gltf_meshes.len());
    let root = GltfRoot {
        asset: GltfAsset {
            version: "2.0".to_owned(),
            generator: generator.to_owned(),
        },
        scene: 0,
        scenes: vec![GltfScene {
            nodes: (0..gltf_nodes.len()).collect(),
        }],
        nodes: gltf_nodes,
        meshes: gltf_meshes,
        materials: gltf_materials,
        buffers: vec![GltfBuffer {
            byte_length: bin.len(),
        }],
        buffer_views,
        accessors,
    };

    wrap_glb_container(&root, &bin)
}

fn pack_builder_mesh(
    builder: &NodeMeshBuilder,
    materials: &[PbrMaterialSpec<'_>],
    bin: &mut Vec<u8>,
    buffer_views: &mut Vec<GltfBufferView>,
    accessors: &mut Vec<GltfAccessor>,
) -> Result<GltfMesh, GlbForgeError> {
    let prims = builder.build_local_primitives();
    let mut gltf_prims = Vec::with_capacity(prims.len());
    for prim in prims {
        let mat_idx = materials
            .iter()
            .position(|m| m.name == prim.mat_name)
            .ok_or_else(|| GlbForgeError::UnknownMaterial(prim.mat_name.clone()))?;

        let (p_min, p_max) = vec3_bounds(&prim.positions);
        let pos_acc = push_vec3_accessor(
            bin,
            buffer_views,
            accessors,
            &prim.positions,
            Some((p_min, p_max)),
        );
        let nrm_acc = push_vec3_accessor(bin, buffer_views, accessors, &prim.normals, None);
        let uv_acc = push_vec2_accessor(bin, buffer_views, accessors, &prim.uvs);
        let col_acc = push_vec4_accessor(bin, buffer_views, accessors, &prim.colors);
        let idx_acc = push_u32_accessor(bin, buffer_views, accessors, &prim.indices);

        gltf_prims.push(GltfPrimitive {
            attributes: GltfAttributes {
                position: pos_acc,
                normal: nrm_acc,
                texcoord_0: uv_acc,
                color_0: col_acc,
            },
            indices: idx_acc,
            material: mat_idx,
        });
    }
    if gltf_prims.is_empty() {
        return Err(GlbForgeError::EmptyGeometry);
    }
    Ok(GltfMesh {
        name: builder.name().to_owned(),
        primitives: gltf_prims,
    })
}

fn build_gltf_nodes(nodes: &[GlbNodeSpec<'_>], mesh_count: usize) -> Vec<GltfNode> {
    nodes
        .iter()
        .enumerate()
        .map(|(idx, n)| GltfNode {
            name: n.name.to_owned(),
            mesh: (idx < mesh_count).then_some(idx),
            translation: (n.translation != Vec3::ZERO).then(|| n.translation.to_f32_array()),
            children: n.children.to_vec(),
            extras: n.extras.map(|e| GltfNodeExtras {
                cull_role: e.cull_role.to_owned(),
                mat_preset: e.mat_preset.to_owned(),
                cast_shadow: e.cast_shadow,
            }),
        })
        .collect()
}

fn wrap_glb_container(root: &GltfRoot, bin: &[u8]) -> Result<Vec<u8>, GlbForgeError> {
    let mut json_bytes = serde_json::to_vec(root)?;
    pad_to_4(&mut json_bytes, b' ');

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin.len();
    let total_u32 =
        u32::try_from(total_len).map_err(|_| GlbForgeError::InvalidGlb("size overflow"))?;
    let json_u32 =
        u32::try_from(json_bytes.len()).map_err(|_| GlbForgeError::InvalidGlb("json overflow"))?;
    let bin_u32 =
        u32::try_from(bin.len()).map_err(|_| GlbForgeError::InvalidGlb("bin overflow"))?;

    let mut out = Vec::with_capacity(total_len);
    out.extend_from_slice(&GLB_MAGIC.to_le_bytes());
    out.extend_from_slice(&GLB_VERSION.to_le_bytes());
    out.extend_from_slice(&total_u32.to_le_bytes());
    out.extend_from_slice(&json_u32.to_le_bytes());
    out.extend_from_slice(&CHUNK_JSON.to_le_bytes());
    out.extend_from_slice(&json_bytes);
    out.extend_from_slice(&bin_u32.to_le_bytes());
    out.extend_from_slice(&CHUNK_BIN.to_le_bytes());
    out.extend_from_slice(bin);
    Ok(out)
}

/// Validates a `glTF` 2.0 `.glb` container and returns its decoded JSON chunk string.
///
/// # Errors
/// Returns [`GlbForgeError`] on malformed header, chunk alignment, JSON schema, or buffer bounds.
pub fn validate_glb_bytes(bytes: &[u8]) -> Result<String, GlbForgeError> {
    if bytes.len() < 28 {
        return Err(GlbForgeError::InvalidGlb("buffer shorter than GLB header"));
    }
    let magic = read_u32_le(bytes, 0)?;
    let version = read_u32_le(bytes, 4)?;
    let total_len = usize::try_from(read_u32_le(bytes, 8)?)
        .map_err(|_| GlbForgeError::InvalidGlb("length conversion"))?;
    if magic != GLB_MAGIC || version != GLB_VERSION || total_len != bytes.len() {
        return Err(GlbForgeError::InvalidGlb(
            "header magic/version/length mismatch",
        ));
    }
    let json_len = usize::try_from(read_u32_le(bytes, 12)?)
        .map_err(|_| GlbForgeError::InvalidGlb("json length conversion"))?;
    let json_type = read_u32_le(bytes, 16)?;
    if json_type != CHUNK_JSON || json_len == 0 || !json_len.is_multiple_of(4) {
        return Err(GlbForgeError::InvalidGlb("invalid JSON chunk header"));
    }
    let json_end = 20_usize.saturating_add(json_len);
    if json_end.saturating_add(8) > bytes.len() {
        return Err(GlbForgeError::InvalidGlb("truncated JSON chunk"));
    }
    let json_str = std::str::from_utf8(&bytes[20..json_end])
        .map_err(|_| GlbForgeError::InvalidGlb("non-UTF8 JSON chunk"))?
        .trim_end();
    let root: GltfRoot = serde_json::from_str(json_str)?;

    let bin_len = usize::try_from(read_u32_le(bytes, json_end)?)
        .map_err(|_| GlbForgeError::InvalidGlb("bin length conversion"))?;
    let bin_type = read_u32_le(bytes, json_end + 4)?;
    let bin_start = json_end + 8;
    if bin_type != CHUNK_BIN || bin_start.saturating_add(bin_len) != bytes.len() {
        return Err(GlbForgeError::InvalidGlb("invalid BIN chunk"));
    }
    if root.asset.version != "2.0" || root.meshes.is_empty() {
        return Err(GlbForgeError::InvalidGlb(
            "invalid glTF asset or empty meshes",
        ));
    }
    for bv in &root.buffer_views {
        if bv.byte_offset.saturating_add(bv.byte_length) > bin_len {
            return Err(GlbForgeError::InvalidGlb("bufferView out of BIN bounds"));
        }
    }
    Ok(json_str.to_owned())
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, GlbForgeError> {
    let slice = bytes
        .get(offset..offset + 4)
        .ok_or(GlbForgeError::InvalidGlb("unexpected EOF reading u32"))?;
    let arr: [u8; 4] = slice
        .try_into()
        .map_err(|_| GlbForgeError::InvalidGlb("u32 slice mismatch"))?;
    Ok(u32::from_le_bytes(arr))
}

fn pad_to_4(buf: &mut Vec<u8>, pad_byte: u8) {
    while !buf.len().is_multiple_of(4) {
        buf.push(pad_byte);
    }
}

fn vec3_bounds(pts: &[[f32; 3]]) -> ([f32; 3], [f32; 3]) {
    let mut mn = [f32::INFINITY; 3];
    let mut mx = [f32::NEG_INFINITY; 3];
    for p in pts {
        for k in 0..3 {
            mn[k] = mn[k].min(p[k]);
            mx[k] = mx[k].max(p[k]);
        }
    }
    (mn, mx)
}

fn push_vec3_accessor(
    bin: &mut Vec<u8>,
    views: &mut Vec<GltfBufferView>,
    accessors: &mut Vec<GltfAccessor>,
    data: &[[f32; 3]],
    bounds: Option<([f32; 3], [f32; 3])>,
) -> usize {
    pad_to_4(bin, 0);
    let offset = bin.len();
    for v in data {
        for c in v {
            bin.extend_from_slice(&c.to_le_bytes());
        }
    }
    let bv_idx = views.len();
    views.push(GltfBufferView {
        buffer: 0,
        byte_offset: offset,
        byte_length: bin.len() - offset,
        target: Some(TARGET_ARRAY_BUFFER),
    });
    let acc_idx = accessors.len();
    accessors.push(GltfAccessor {
        buffer_view: bv_idx,
        component_type: COMPONENT_TYPE_F32,
        count: data.len(),
        accessor_type: "VEC3".to_owned(),
        min: bounds.map(|b| b.0),
        max: bounds.map(|b| b.1),
    });
    acc_idx
}

fn push_vec2_accessor(
    bin: &mut Vec<u8>,
    views: &mut Vec<GltfBufferView>,
    accessors: &mut Vec<GltfAccessor>,
    data: &[[f32; 2]],
) -> usize {
    pad_to_4(bin, 0);
    let offset = bin.len();
    for v in data {
        for c in v {
            bin.extend_from_slice(&c.to_le_bytes());
        }
    }
    let bv_idx = views.len();
    views.push(GltfBufferView {
        buffer: 0,
        byte_offset: offset,
        byte_length: bin.len() - offset,
        target: Some(TARGET_ARRAY_BUFFER),
    });
    let acc_idx = accessors.len();
    accessors.push(GltfAccessor {
        buffer_view: bv_idx,
        component_type: COMPONENT_TYPE_F32,
        count: data.len(),
        accessor_type: "VEC2".to_owned(),
        min: None,
        max: None,
    });
    acc_idx
}

fn push_vec4_accessor(
    bin: &mut Vec<u8>,
    views: &mut Vec<GltfBufferView>,
    accessors: &mut Vec<GltfAccessor>,
    data: &[[f32; 4]],
) -> usize {
    pad_to_4(bin, 0);
    let offset = bin.len();
    for v in data {
        for c in v {
            bin.extend_from_slice(&c.to_le_bytes());
        }
    }
    let bv_idx = views.len();
    views.push(GltfBufferView {
        buffer: 0,
        byte_offset: offset,
        byte_length: bin.len() - offset,
        target: Some(TARGET_ARRAY_BUFFER),
    });
    let acc_idx = accessors.len();
    accessors.push(GltfAccessor {
        buffer_view: bv_idx,
        component_type: COMPONENT_TYPE_F32,
        count: data.len(),
        accessor_type: "VEC4".to_owned(),
        min: None,
        max: None,
    });
    acc_idx
}

fn push_u32_accessor(
    bin: &mut Vec<u8>,
    views: &mut Vec<GltfBufferView>,
    accessors: &mut Vec<GltfAccessor>,
    data: &[u32],
) -> usize {
    pad_to_4(bin, 0);
    let offset = bin.len();
    for &idx in data {
        bin.extend_from_slice(&idx.to_le_bytes());
    }
    let bv_idx = views.len();
    views.push(GltfBufferView {
        buffer: 0,
        byte_offset: offset,
        byte_length: bin.len() - offset,
        target: Some(TARGET_ELEMENT_ARRAY_BUFFER),
    });
    let acc_idx = accessors.len();
    accessors.push(GltfAccessor {
        buffer_view: bv_idx,
        component_type: COMPONENT_TYPE_U32,
        count: data.len(),
        accessor_type: "SCALAR".to_owned(),
        min: None,
        max: None,
    });
    acc_idx
}
