//! `glTF` 2.0 `.glb` binary serialization, validation, and batch disk cooking via `glb_kit`.

use std::{fs, path::Path};

use crate::glb_kit::{
    glb::{
        GlbNodeSpec, NodeExtrasSpec, PbrMaterialSpec, TexturePackingMode, pack_glb_bytes_with_mode,
        validate_glb_bytes,
    },
    math::Vec3,
    mesh::NodeMeshBuilder,
};

use crate::{
    ForgeError, build_mesh_bundle, build_node_builder,
    builder::{CanopyColorAnchor, apply_foliage_vertex_colors},
    ids::{AssetMeshId, ForgeMeshAsset, ForgeSubmesh, MaterialSlot, MaterialSlotSpec},
};

/// Generator identifier embedded in every cooked `.glb` asset's `asset.generator` field.
pub const FORGE_GENERATOR: &str = "betongold_bg_forge_v1";

/// Summary record for one cooked `.glb` file.
#[derive(Debug, Clone, PartialEq)]
pub struct CookedAssetEntry {
    /// Canonical asset ID.
    pub id: AssetMeshId,
    /// Written filename (e.g. `"altbau_a.glb"`).
    pub file_name: String,
    /// Total encoded `.glb` byte size.
    pub byte_len: usize,
    /// Total vertex count.
    pub vertices: usize,
    /// Total triangle count.
    pub triangles: usize,
    /// Minimum local-space AABB corner (`m`).
    pub aabb_min: [f32; 3],
    /// Maximum local-space AABB corner (`m`).
    pub aabb_max: [f32; 3],
}

/// Batch report returned by [`cook_all_glbs`].
#[derive(Debug, Clone, PartialEq)]
pub struct CookReport {
    /// Per-asset entries for all 28 cooked `.glb` files.
    pub entries: Vec<CookedAssetEntry>,
    /// Total triangle count across all 28 assets.
    pub total_triangles: usize,
    /// Total byte count written across all 28 `.glb` files.
    pub total_bytes: usize,
}

/// Converts a built [`NodeMeshBuilder`] and foliage crown anchors into a runtime [`ForgeMeshAsset`].
#[must_use]
pub fn node_builder_to_asset(
    id: AssetMeshId,
    builder: &NodeMeshBuilder,
    foliage_anchors: &[CanopyColorAnchor],
) -> ForgeMeshAsset {
    let prims = builder.build_local_primitives();
    let aabb = builder.world_aabb();
    let mut submeshes = Vec::with_capacity(prims.len());
    let mut total_vertices = 0_usize;
    let mut total_triangles = 0_usize;
    for prim in prims {
        let material =
            MaterialSlot::from_name(&prim.mat_name).unwrap_or(MaterialSlot::PlasterCream);
        total_vertices = total_vertices.saturating_add(prim.positions.len());
        total_triangles = total_triangles.saturating_add(prim.indices.len() / 3);
        let mut sub = ForgeSubmesh {
            material_name: prim.mat_name,
            material,
            positions: prim.positions,
            normals: prim.normals,
            uvs: prim.uvs,
            colors: prim.colors,
            indices: prim.indices,
        };
        apply_foliage_vertex_colors(&mut sub, foliage_anchors);
        submeshes.push(sub);
    }
    ForgeMeshAsset {
        id,
        submeshes,
        aabb_min: aabb.min.to_f32_array(),
        aabb_max: aabb.max.to_f32_array(),
        total_vertices,
        total_triangles,
    }
}

/// Encodes and validates a single [`AssetMeshId`] into self-contained `glTF` 2.0 `.glb` bytes.
///
/// # Errors
/// Returns [`ForgeError::Glb`] if packing or `glTF` 2.0 structural validation fails.
pub fn encode_glb_bytes(id: AssetMeshId) -> Result<Vec<u8>, ForgeError> {
    let builder = build_node_builder(id);
    encode_builder_glb(id, &builder)
}

/// Encodes an already-built [`NodeMeshBuilder`] into validated `glTF` 2.0 `.glb` bytes.
///
/// # Errors
/// Returns [`ForgeError::Glb`] if packing or validation fails.
pub fn encode_builder_glb(
    id: AssetMeshId,
    builder: &NodeMeshBuilder,
) -> Result<Vec<u8>, ForgeError> {
    let mats: Vec<PbrMaterialSpec<'static>> = MaterialSlot::ALL
        .into_iter()
        .map(|slot| MaterialSlotSpec::to_glb_spec(slot.spec()))
        .collect();
    let mat_preset = if id.is_building() {
        "masonry_relief"
    } else {
        "diorama_prop"
    };
    let node_spec = GlbNodeSpec {
        name: id.as_str(),
        translation: Vec3::ZERO,
        children: &[],
        extras: Some(NodeExtrasSpec {
            cull_role: "structural",
            mat_preset,
            cast_shadow: true,
        }),
    };
    let bytes = pack_glb_bytes_with_mode(
        std::slice::from_ref(builder),
        &[node_spec],
        &mats,
        &[],
        FORGE_GENERATOR,
        TexturePackingMode::UntexturedPbr,
    )?;
    validate_glb(&bytes)?;
    Ok(bytes)
}

/// Validates a `glTF` 2.0 binary `.glb` payload via `glb_kit`.
///
/// # Errors
/// Returns [`ForgeError::Glb`] if the payload fails structural header/chunk checks.
pub fn validate_glb(bytes: &[u8]) -> Result<(), ForgeError> {
    let json = validate_glb_bytes(bytes)?;
    if json.is_empty() {
        return Err(ForgeError::EmptyAsset {
            name: "glb_json".to_owned(),
        });
    }
    Ok(())
}

/// Builds, validates, and writes all 37 `.glb` files into `out_dir`.
///
/// # Errors
/// Returns [`ForgeError`] if directory creation, `glTF` packing, validation, or file writing fails.
pub fn cook_all_glbs(out_dir: &Path) -> Result<CookReport, ForgeError> {
    fs::create_dir_all(out_dir)?;
    let mut entries = Vec::with_capacity(AssetMeshId::ALL.len());
    let mut total_triangles = 0_usize;
    let mut total_bytes = 0_usize;
    for id in AssetMeshId::ALL {
        let bundle = build_mesh_bundle(id);
        let asset = node_builder_to_asset(id, &bundle.builder, &bundle.foliage_anchors);
        let bytes = encode_builder_glb(id, &bundle.builder)?;
        let file_name = id.file_name();
        let target = out_dir.join(&file_name);
        fs::write(&target, &bytes)?;
        total_triangles = total_triangles.saturating_add(asset.total_triangles);
        total_bytes = total_bytes.saturating_add(bytes.len());
        entries.push(CookedAssetEntry {
            id,
            file_name,
            byte_len: bytes.len(),
            vertices: asset.total_vertices,
            triangles: asset.total_triangles,
            aabb_min: asset.aabb_min,
            aabb_max: asset.aabb_max,
        });
    }
    Ok(CookReport {
        entries,
        total_triangles,
        total_bytes,
    })
}
