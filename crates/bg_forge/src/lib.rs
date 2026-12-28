//! Ring-1 pure-Rust procedural `.glb` and PBR texture cooker for `BETONGOLD`.
//!
//! Produces all 37 tactile Berlin architectural diorama assets using `glb_kit` with:
//! - Dual output: direct in-memory [`ForgeMeshAsset`] triangle/material buffers (instant, zero
//!   HTTP 404 on WASM and headless Lavapipe) and validated `glTF` 2.0 `.glb` files via
//!   [`cook_all_glbs`] / [`encode_glb_bytes`].
//! - `+Y` up, `-Z` forward, `1 unit = 1 m`, every mesh resting flush on local `y = 0.0`.
//! - Physically recessed pierced-wall windows, chamfered plinths/cornices, pitched mansard and
//!   hip roofs, semantic `MaterialSlot` names, and baked `COLOR_0` ground/crevice vertex AO.
//! - Deterministic tileable `128x128` procedural `RGBA8` PBR textures (`albedo`, `normal`,
//!   `roughness`) in [`textures`].
#![forbid(unsafe_code)]

pub mod builder;
pub mod civic;
pub mod export;
pub mod glb_kit;
pub mod ids;
pub mod landmarks;
pub mod props;
pub mod residential;
pub mod textures;

use std::io;

use crate::glb_kit::{GlbForgeError, mesh::NodeMeshBuilder};
use thiserror::Error;

pub use builder::{BuiltMesh, CanopyColorAnchor};
pub use export::{
    CookReport, CookedAssetEntry, FORGE_GENERATOR, cook_all_glbs, encode_glb_bytes, validate_glb,
};
pub use ids::{
    AssetMeshId, EmissiveRole, FootprintM, FootprintTiles, ForgeMeshAsset, ForgeSubmesh,
    MaterialSlot, MaterialSlotSpec, ProceduralTextureKind, QUAY_PIER_EMBED_Y_M,
    SPREE_BRIDGE_DECK_Y_M, SPREE_BRIDGE_EMBED_Y_M, srgb_u8_to_linear_f32,
};
pub use textures::{
    ProceduralTextureSet, RgbaTexture, TEXTURE_SIZE, generate_all_textures, generate_texture_set,
};

/// Typed error returned by `bg_forge` packing, validation, and disk cooking operations.
#[derive(Debug, Error)]
pub enum ForgeError {
    /// Underlying `glTF` 2.0 encoding or validation error.
    #[error("glTF packing/validation failed: {0}")]
    Glb(#[from] GlbForgeError),
    /// Generated asset produced an empty geometry or JSON payload.
    #[error("procedural asset '{name}' was unexpectedly empty")]
    EmptyAsset {
        /// Identifier of the empty asset.
        name: String,
    },
    /// Filesystem I/O failure while writing cooked `.glb` files.
    #[error("filesystem I/O error: {0}")]
    Io(#[from] io::Error),
}

/// Builds the finished [`BuiltMesh`] (raw builder + foliage crown color anchors) for `id`.
#[must_use]
pub fn build_mesh_bundle(id: AssetMeshId) -> BuiltMesh {
    match id {
        AssetMeshId::AltbauA => residential::build_altbau_a(),
        AssetMeshId::AltbauB => residential::build_altbau_b(),
        AssetMeshId::AltbauC => residential::build_altbau_c(),
        AssetMeshId::AltbauLux => residential::build_altbau_lux(),
        AssetMeshId::Plattenbau => residential::build_plattenbau(),
        AssetMeshId::PlattenbauLux => residential::build_plattenbau_lux(),
        AssetMeshId::Superblock2x1 => residential::build_superblock_2x1(),
        AssetMeshId::Superblock2x2 => residential::build_superblock_2x2(),
        AssetMeshId::Spaeti => civic::build_spaeti(),
        AssetMeshId::MatchaBistro => civic::build_matcha_bistro(),
        AssetMeshId::KlangwerkClub => civic::build_klangwerk_club(),
        AssetMeshId::Heizwerk => civic::build_heizwerk(),
        AssetMeshId::Polizeiwache => civic::build_polizeiwache(),
        AssetMeshId::MegaTower => landmarks::build_mega_tower(),
        AssetMeshId::Rathaus => landmarks::build_rathaus(),
        AssetMeshId::AlexTurm => landmarks::build_alex_turm(),
        AssetMeshId::SpreeBridge => landmarks::build_spree_bridge(),
        AssetMeshId::LindenTree => props::build_linden_tree(),
        AssetMeshId::StreetLamp => props::build_street_lamp(),
        AssetMeshId::TowerCrane => props::build_tower_crane(),
        AssetMeshId::Scaffold => props::build_scaffold(),
        AssetMeshId::SquatBanner => props::build_squat_banner(),
        AssetMeshId::TramCar => props::build_tram_car(),
        AssetMeshId::PoliceVan => props::build_police_van(),
        AssetMeshId::SpreeBarge => props::build_spree_barge(),
        AssetMeshId::Citizen => props::build_citizen(),
        AssetMeshId::Protester => props::build_protester(),
        AssetMeshId::HorizonBlock => landmarks::build_horizon_block(),
        AssetMeshId::ParkedCar => props::build_parked_car(),
        AssetMeshId::QuayPier => props::build_quay_pier(),
        AssetMeshId::ParkFountain => props::build_park_fountain(),
        AssetMeshId::CafeSet => props::build_cafe_set(),
        AssetMeshId::BikeRack => props::build_bike_rack(),
        AssetMeshId::Litfass => props::build_litfass(),
        AssetMeshId::Ampel => props::build_ampel(),
        AssetMeshId::CityPark => civic::build_city_park(),
        AssetMeshId::UbahnStation => civic::build_ubahn_station(),
    }
}

/// Builds the raw [`NodeMeshBuilder`] (with baked `COLOR_0` vertex AO) for `id`.
#[must_use]
pub fn build_node_builder(id: AssetMeshId) -> NodeMeshBuilder {
    build_mesh_bundle(id).builder
}

/// Builds a pure-Rust runtime [`ForgeMeshAsset`] with material-bucketed triangle buffers for `id`.
#[must_use]
pub fn build_mesh_data(id: AssetMeshId) -> ForgeMeshAsset {
    let bundle = build_mesh_bundle(id);
    export::node_builder_to_asset(id, &bundle.builder, &bundle.foliage_anchors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_37_ids_round_trip_and_filenames_are_unique() {
        assert_eq!(AssetMeshId::ALL.len(), 37);
        let mut names = std::collections::BTreeSet::new();
        for id in AssetMeshId::ALL {
            assert_eq!(AssetMeshId::from_name(id.as_str()), Some(id));
            assert!(
                std::path::Path::new(&id.file_name())
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("glb"))
            );
            assert!(
                names.insert(id.as_str()),
                "duplicate asset id {}",
                id.as_str()
            );
        }
    }

    #[test]
    fn all_material_srgb_values_stay_in_calibrated_range() {
        let mut names = std::collections::BTreeSet::new();
        for spec in MaterialSlotSpec::all() {
            assert!(names.insert(spec.name), "duplicate material {}", spec.name);
            assert_eq!(MaterialSlot::from_name(spec.name), Some(spec.slot));
            for ch in spec.base_srgb {
                assert!(
                    (30..=240).contains(&ch),
                    "material {} channel {} outside [30, 240]",
                    spec.name,
                    ch
                );
            }
            assert!((0.0..=1.0).contains(&spec.roughness));
            assert!((0.0..=1.0).contains(&spec.metallic));
        }
        for required in [
            "WindowLit",
            "WindowDark",
            "WindowBeacon",
            "MetalSteel",
            "MetalBrass",
            "PlasterOchre",
            "PlasterRose",
            "PlasterMint",
            "PlasterCream",
            "PlasterWhite",
            "BrickRed",
            "ConcretePanel",
            "RoofClay",
            "RoofSlate",
            "FoliageCard",
            "FoliageLight",
            "FoliageLeaf",
            "FoliageDark",
            "WaterBasin",
            "WoodBark",
            "TramYellow",
            "AwningRed",
            "AwningSage",
            "BannerCoral",
            "BannerAmber",
            "BannerTeal",
            "CraneYellow",
            "StonePlinth",
        ] {
            assert!(
                MaterialSlotSpec::by_name(required).is_some(),
                "missing required material slot {required}"
            );
        }
    }

    #[test]
    fn all_37_meshes_are_valid_grounded_bounded_and_pack_to_glb() {
        for id in AssetMeshId::ALL {
            let asset = build_mesh_data(id);
            assert!(
                asset.total_triangles > 0,
                "{} must have at least one triangle",
                id.as_str()
            );
            assert!(
                !asset.submeshes.is_empty(),
                "{} must have at least one submesh",
                id.as_str()
            );
            assert!(
                asset.aabb_min[1] >= -0.02 && asset.aabb_min[1] <= 0.02,
                "{} min_y={} not flush on y=0.0",
                id.as_str(),
                asset.aabb_min[1]
            );
            let fp = id.footprint_m();
            let half_w = fp.width * 0.5 + 0.02;
            let half_d = fp.depth * 0.5 + 0.02;
            assert!(
                asset.aabb_min[0] >= -half_w && asset.aabb_max[0] <= half_w,
                "{} X bounds [{:.3}, {:.3}] exceed +/-{:.3}",
                id.as_str(),
                asset.aabb_min[0],
                asset.aabb_max[0],
                half_w
            );
            assert!(
                asset.aabb_min[2] >= -half_d && asset.aabb_max[2] <= half_d,
                "{} Z bounds [{:.3}, {:.3}] exceed +/-{:.3}",
                id.as_str(),
                asset.aabb_min[2],
                asset.aabb_max[2],
                half_d
            );

            for sub in &asset.submeshes {
                let n = sub.positions.len();
                assert_eq!(sub.normals.len(), n);
                assert_eq!(sub.uvs.len(), n);
                assert_eq!(sub.colors.len(), n, "{} missing COLOR_0 AO", id.as_str());
                assert_eq!(sub.indices.len() % 3, 0);
                for &p in &sub.positions {
                    assert!(p[0].is_finite() && p[1].is_finite() && p[2].is_finite());
                }
                for &nrm in &sub.normals {
                    let len = (nrm[0] * nrm[0] + nrm[1] * nrm[1] + nrm[2] * nrm[2]).sqrt();
                    assert!(len.is_finite() && len > 0.5 && len < 1.5);
                }
                for &uv in &sub.uvs {
                    assert!(uv[0].is_finite() && uv[1].is_finite());
                    assert!((0.0..=1.0).contains(&uv[0]) && (0.0..=1.0).contains(&uv[1]));
                }
                for &idx in &sub.indices {
                    assert!((idx as usize) < n, "{} index {idx} >= {n}", id.as_str());
                }
            }

            let glb = encode_glb_bytes(id).expect("GLB serialization should succeed");
            validate_glb(&glb).expect("GLB validation should succeed");
            assert!(glb.len() > 20);
        }
    }

    #[test]
    fn foliage_cards_have_varied_vertex_colors_and_linden_uses_no_sphere_blobs() {
        let tree = build_mesh_data(AssetMeshId::LindenTree);
        let mut saw_card = false;
        for sub in &tree.submeshes {
            assert!(!matches!(
                sub.material,
                MaterialSlot::FoliageLight | MaterialSlot::FoliageLeaf | MaterialSlot::FoliageDark
            ));
            if sub.material == MaterialSlot::FoliageCard {
                saw_card = true;
                assert!(sub.indices.len() / 3 >= 48 * 4);
                let first = sub.colors[0];
                let varied = sub.colors.iter().any(|c| (c[1] - first[1]).abs() > 0.05);
                assert!(
                    varied,
                    "FoliageCard COLOR_0 must encode a varied crown gradient"
                );
            }
        }
        assert!(saw_card, "LindenTree must emit a FoliageCard submesh");
    }

    #[test]
    fn city_park_and_ubahn_station_contracts_and_materials() {
        for (id, expected_name) in [
            (AssetMeshId::CityPark, "city_park"),
            (AssetMeshId::UbahnStation, "ubahn_station"),
        ] {
            assert_eq!(id.as_str(), expected_name);
            assert!(id.is_building());
            assert_eq!(id.footprint_tiles(), FootprintTiles { width: 1, depth: 1 });
            assert_eq!(
                id.footprint_m(),
                FootprintM {
                    width: 3.75,
                    depth: 3.75,
                }
            );
            assert!(id.suggested_spawn_y().abs() <= f32::EPSILON);
        }

        let park = build_mesh_data(AssetMeshId::CityPark);
        let park_mats: std::collections::BTreeSet<MaterialSlot> =
            park.submeshes.iter().map(|s| s.material).collect();
        for required in [
            MaterialSlot::StonePlinth,
            MaterialSlot::TrimCream,
            MaterialSlot::PlasterLimestone,
            MaterialSlot::MetalIron,
            MaterialSlot::WoodOak,
            MaterialSlot::WoodBark,
            MaterialSlot::FoliageCard,
            MaterialSlot::FoliageDark,
            MaterialSlot::RoofClay,
            MaterialSlot::BannerCoral,
            MaterialSlot::BannerAmber,
        ] {
            assert!(
                park_mats.contains(&required),
                "CityPark missing {required:?}"
            );
        }
        assert!(!park_mats.contains(&MaterialSlot::FoliageLight));
        assert!(!park_mats.contains(&MaterialSlot::FoliageLeaf));
        let foliage_sub = park
            .submeshes
            .iter()
            .find(|s| s.material == MaterialSlot::FoliageCard)
            .expect("CityPark FoliageCard submesh");
        assert!(foliage_sub.indices.len() / 3 >= 120 * 4);
        let first_c = foliage_sub.colors[0];
        assert!(
            foliage_sub
                .colors
                .iter()
                .any(|c| (c[1] - first_c[1]).abs() > 0.05),
            "CityPark FoliageCard COLOR_0 should vary across crowns"
        );

        let ubahn = build_mesh_data(AssetMeshId::UbahnStation);
        let ubahn_mats: std::collections::BTreeSet<MaterialSlot> =
            ubahn.submeshes.iter().map(|s| s.material).collect();
        for required in [
            MaterialSlot::StonePlinth,
            MaterialSlot::PlasterLimestone,
            MaterialSlot::TrimCream,
            MaterialSlot::WindowDark,
            MaterialSlot::WindowLit,
            MaterialSlot::MetalIron,
            MaterialSlot::GlassCrown,
            MaterialSlot::PoliceNavy,
        ] {
            assert!(
                ubahn_mats.contains(&required),
                "UbahnStation missing {required:?}"
            );
        }
        assert!(
            ubahn.aabb_max[1] >= 4.0 && ubahn.aabb_max[1] <= 4.6,
            "UbahnStation pylon height {} out of expected range",
            ubahn.aabb_max[1]
        );
    }

    #[test]
    fn procedural_textures_are_complete_and_deterministic() {
        let a = generate_all_textures();
        let b = generate_all_textures();
        assert_eq!(a.len(), 5);
        assert_eq!(a, b);
        let expected_bytes = (TEXTURE_SIZE * TEXTURE_SIZE * 4) as usize;
        for set in a {
            assert_eq!(set.albedo.pixels.len(), expected_bytes);
            assert_eq!(set.normal.pixels.len(), expected_bytes);
            assert_eq!(set.roughness.pixels.len(), expected_bytes);
        }
    }

    #[test]
    fn spree_barge_is_compact_for_spree_channel() {
        let barge = build_mesh_data(AssetMeshId::SpreeBarge);
        let width = barge.aabb_max[0] - barge.aabb_min[0];
        let length = barge.aabb_max[2] - barge.aabb_min[2];
        assert!(width <= 1.30, "spree_barge width {width:.3} > 1.30 m");
        assert!(length <= 4.20, "spree_barge length {length:.3} > 4.20 m");
    }

    #[test]
    fn no_coplanar_overlapping_horizontal_faces_in_any_mesh() {
        struct HorizTri {
            up: bool,
            y: f64,
            mat: MaterialSlot,
            x0: f64,
            x1: f64,
            z0: f64,
            z1: f64,
            pts: [(f64, f64); 3],
        }
        let mut violations = Vec::new();
        for id in AssetMeshId::ALL {
            let asset = build_mesh_data(id);
            let mut tris = Vec::new();
            for sub in &asset.submeshes {
                for tri in sub.indices.as_chunks::<3>().0 {
                    let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                    let ny = (f64::from(sub.normals[i0][1])
                        + f64::from(sub.normals[i1][1])
                        + f64::from(sub.normals[i2][1]))
                        / 3.0;
                    if ny.abs() <= 0.95 {
                        continue;
                    }
                    let (p0, p1, p2) = (sub.positions[i0], sub.positions[i1], sub.positions[i2]);
                    let y = (f64::from(p0[1]) + f64::from(p1[1]) + f64::from(p2[1])) / 3.0;
                    let pts = [
                        (f64::from(p0[0]), f64::from(p0[2])),
                        (f64::from(p1[0]), f64::from(p1[2])),
                        (f64::from(p2[0]), f64::from(p2[2])),
                    ];
                    tris.push(HorizTri {
                        up: ny > 0.0,
                        y,
                        mat: sub.material,
                        x0: pts[0].0.min(pts[1].0).min(pts[2].0),
                        x1: pts[0].0.max(pts[1].0).max(pts[2].0),
                        z0: pts[0].1.min(pts[1].1).min(pts[2].1),
                        z1: pts[0].1.max(pts[1].1).max(pts[2].1),
                        pts,
                    });
                }
            }
            tris.sort_by(|a, b| a.up.cmp(&b.up).then_with(|| a.y.total_cmp(&b.y)));
            let mut reported = std::collections::BTreeSet::new();
            for i in 0..tris.len() {
                let a = &tris[i];
                for b in &tris[i + 1..] {
                    if b.up != a.up || b.y - a.y >= 0.025 {
                        break;
                    }
                    if a.mat == b.mat
                        || a.x1 <= b.x0
                        || b.x1 <= a.x0
                        || a.z1 <= b.z0
                        || b.z1 <= a.z0
                    {
                        continue;
                    }
                    let area = xz_tri_overlap_area(&a.pts, &b.pts);
                    if area > 0.002 {
                        let pair = if a.mat < b.mat {
                            (a.mat, b.mat)
                        } else {
                            (b.mat, a.mat)
                        };
                        let key = (
                            id.as_str(),
                            a.up,
                            format!("{:.3}", a.y),
                            format!("{:.3}", b.y),
                            pair,
                        );
                        if reported.insert(key) {
                            violations.push(format!(
                                "{} {} y={:.3} vs {:.3} (dy={:.3}) {:?} vs {:?} area={:.4} xz=[{:.2}..{:.2},{:.2}..{:.2}]",
                                id.as_str(),
                                if a.up { "UP" } else { "DN" },
                                a.y,
                                b.y,
                                (b.y - a.y).abs(),
                                pair.0,
                                pair.1,
                                area,
                                a.x0.max(b.x0),
                                a.x1.min(b.x1),
                                a.z0.max(b.z0),
                                a.z1.min(b.z1),
                            ));
                        }
                    }
                }
            }
        }
        assert!(
            violations.is_empty(),
            "Found {} coplanar horizontal overlap groups:\n{}",
            violations.len(),
            violations.join("\n")
        );
    }

    fn poly_signed_area(poly: &[(f64, f64)]) -> f64 {
        let mut s = 0.0;
        for i in 0..poly.len() {
            let (x1, y1) = poly[i];
            let (x2, y2) = poly[(i + 1) % poly.len()];
            s += x1 * y2 - x2 * y1;
        }
        0.5 * s
    }

    fn xz_tri_overlap_area(subj: &[(f64, f64); 3], clip: &[(f64, f64); 3]) -> f64 {
        let mut clip_ccw = *clip;
        if poly_signed_area(&clip_ccw) < 0.0 {
            clip_ccw.reverse();
        }
        let mut out = subj.to_vec();
        for i in 0..3 {
            if out.is_empty() {
                return 0.0;
            }
            let (cx1, cy1) = clip_ccw[i];
            let (cx2, cy2) = clip_ccw[(i + 1) % 3];
            let (ex, ey) = (cx2 - cx1, cy2 - cy1);
            let inside = |p: (f64, f64)| ex * (p.1 - cy1) - ey * (p.0 - cx1) >= -1.0e-9;
            let intersect = |a: (f64, f64), b: (f64, f64)| {
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let denom = ex * dy - ey * dx;
                if denom.abs() < 1.0e-12 {
                    return a;
                }
                let t = (ex * (cy1 - a.1) - ey * (cx1 - a.0)) / denom;
                (dx.mul_add(t, a.0), dy.mul_add(t, a.1))
            };
            let inp = std::mem::take(&mut out);
            let mut prev = inp[inp.len() - 1];
            let mut prev_in = inside(prev);
            for cur in inp {
                let cur_in = inside(cur);
                if cur_in {
                    if !prev_in {
                        out.push(intersect(prev, cur));
                    }
                    out.push(cur);
                } else if prev_in {
                    out.push(intersect(prev, cur));
                }
                prev = cur;
                prev_in = cur_in;
            }
        }
        if out.len() < 3 {
            0.0
        } else {
            poly_signed_area(&out).abs()
        }
    }
}
