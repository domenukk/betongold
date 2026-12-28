//! Cohesive Berlin street-life micro-props (`CafeSet`) neatly placed along `Späti`/`MatchaBistro`
//! sidewalks and the Rathaus plaza, plus recessed residential firewall infill slabs.

use bevy::{light::NotShadowCaster, prelude::*};
use bg_forge::{AssetMeshId, MaterialSlot};
use bg_kernel::{
    BuildingKind, CityGrid, GRID_SIZE_U8, RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, SIDEWALK_CURB_M,
    TILE_SIZE_M, building_facing_yaw, tile_center_world, tile_index,
};

use crate::{
    materials::{
        BerlinMaterialPalette, ForgeMeshCatalog, SpawnMeshStyle, spawn_contact_ao_quad,
        spawn_forge_mesh_children,
    },
    world::{
        mesh_util::{BoxSpec, MeshBatch},
        terrain::TerrainScopedEntity,
    },
};

/// Spawns cohesive `CafeSet`, `BikeRack`, and `Litfass` street-life props tagged [`TerrainScopedEntity`].
pub fn spawn_street_furniture(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    spawn_cafe_sets(commands, grid, palette, catalog);
    spawn_berlin_sidewalk_accents(commands, grid, palette, catalog);
}

#[expect(
    clippy::too_many_arguments,
    reason = "Compact internal helper spawning one prop with its radial contact-AO quad"
)]
fn spawn_prop(
    commands: &mut Commands<'_, '_>,
    id: AssetMeshId,
    pos: Vec3,
    yaw: f32,
    scale: f32,
    ao_size: f32,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    let Some(mesh) = catalog.get(id) else {
        return;
    };
    commands
        .spawn((
            TerrainScopedEntity,
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
            Visibility::default(),
        ))
        .with_children(|parent| {
            spawn_forge_mesh_children(
                parent,
                mesh,
                palette,
                SpawnMeshStyle {
                    no_shadows: ao_size < 1.1,
                    ..SpawnMeshStyle::default()
                },
            );
            spawn_contact_ao_quad(parent, palette, ao_size, ao_size, 0.02);
        });
}

fn spawn_cafe_sets(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    // Sidewalk café umbrellas right in front of every Späti & MatchaBistro.
    for bldg in &grid.buildings {
        if !matches!(bldg.kind, BuildingKind::Spaeti | BuildingKind::MatchaBistro) {
            continue;
        }
        let c = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
        let yaw = building_facing_yaw(grid, bldg.x, bldg.z, bldg.w, bldg.h);
        // Mesh front faces -Z; rotate (0, 0, -2.02) by yaw to land cleanly on the front sidewalk.
        let fwd = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
        let right = Quat::from_rotation_y(yaw) * Vec3::X;
        let base_y = SIDEWALK_CURB_M;
        let p1 = Vec3::new(c.x, base_y, c.z) + fwd * 1.98 + right * 0.92;
        spawn_prop(
            commands,
            AssetMeshId::CafeSet,
            p1,
            yaw + 0.35,
            0.92,
            1.35,
            palette,
            catalog,
        );
        if bldg.kind == BuildingKind::MatchaBistro {
            let p2 = Vec3::new(c.x, base_y, c.z) + fwd * 1.98 - right * 0.92;
            spawn_prop(
                commands,
                AssetMeshId::CafeSet,
                p2,
                yaw - 0.28,
                0.88,
                1.30,
                palette,
                catalog,
            );
        }
    }

    // Two cozy café umbrella sets flanking the Rathaus forecourt fountain.
    let rx = (f32::from(RATHAUS_ORIGIN_X) + 1.0) * TILE_SIZE_M;
    let rz = (f32::from(RATHAUS_ORIGIN_Z) + 2.5) * TILE_SIZE_M;
    let py = SIDEWALK_CURB_M * 0.85 + 0.02;
    spawn_prop(
        commands,
        AssetMeshId::CafeSet,
        Vec3::new(rx - 2.65, py, rz + 0.55),
        0.52,
        0.95,
        1.40,
        palette,
        catalog,
    );
    spawn_prop(
        commands,
        AssetMeshId::CafeSet,
        Vec3::new(rx + 2.65, py, rz + 0.55),
        -0.48,
        0.95,
        1.40,
        palette,
        catalog,
    );
}

fn spawn_berlin_sidewalk_accents(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    let base_y = SIDEWALK_CURB_M;
    for bldg in &grid.buildings {
        if bldg.w != 1 || bldg.h != 1 {
            continue;
        }
        let c = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
        let yaw = building_facing_yaw(grid, bldg.x, bldg.z, bldg.w, bldg.h);
        let fwd = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
        let right = Quat::from_rotation_y(yaw) * Vec3::X;
        if matches!(bldg.kind, BuildingKind::Spaeti | BuildingKind::MatchaBistro) {
            spawn_prop(
                commands,
                AssetMeshId::BikeRack,
                Vec3::new(c.x, base_y, c.z) + fwd * 1.94 - right * 1.48,
                yaw,
                0.85,
                0.95,
                palette,
                catalog,
            );
        } else if matches!(bldg.kind, BuildingKind::Altbau | BuildingKind::Neubau)
            && (u16::from(bldg.x) * 7 + u16::from(bldg.z) * 13) % 7 == 0
        {
            spawn_prop(
                commands,
                AssetMeshId::Litfass,
                Vec3::new(c.x, base_y, c.z) + fwd * 2.02 + right * 1.56,
                yaw,
                0.82,
                0.92,
                palette,
                catalog,
            );
        }
    }
}

fn is_single_residential_at(grid: &CityGrid, x: u8, z: u8) -> bool {
    tile_index(x, z)
        .and_then(|idx| grid.tiles.get(idx))
        .and_then(|cell| cell.building_id)
        .is_some_and(|bid| {
            grid.buildings
                .iter()
                .find(|b| b.id == bid)
                .is_some_and(|b| {
                    b.w == 1
                        && b.h == 1
                        && matches!(b.kind, BuildingKind::Altbau | BuildingKind::Plattenbau)
                })
        })
}

/// Batches recessed, non-overlapping matte plaster firewall infill slabs (`0.30 × 3.10 × 4.8 m`)
/// strictly centered on shared tile seams between adjacent `1×1` `Altbau`/`Plattenbau` buildings
/// so Berlin `Blockrandbebauung` rows read continuously with zero coplanar z-fighting.
pub fn spawn_residential_firewalls(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
) {
    let mut batch = MeshBatch::with_capacity(512, 768);
    let base_y = SIDEWALK_CURB_M * 0.45;
    let top_y = base_y + 4.92;
    let half_thick = 0.36_f32;
    let half_depth = 1.40_f32;

    for tz in 0..GRID_SIZE_U8 {
        for tx in 0..GRID_SIZE_U8 {
            if !is_single_residential_at(grid, tx, tz) {
                continue;
            }
            let cx = (f32::from(tx) + 0.5) * TILE_SIZE_M;
            let cz = (f32::from(tz) + 0.5) * TILE_SIZE_M;
            if tx + 1 < GRID_SIZE_U8 && is_single_residential_at(grid, tx + 1, tz) {
                let seam_x = f32::from(tx + 1) * TILE_SIZE_M;
                batch.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(seam_x - half_thick, base_y, cz - half_depth),
                    max: Vec3::new(seam_x + half_thick, top_y, cz + half_depth),
                    uv_scale: 3.0,
                });
            }
            if tz + 1 < GRID_SIZE_U8 && is_single_residential_at(grid, tx, tz + 1) {
                let seam_z = f32::from(tz + 1) * TILE_SIZE_M;
                batch.push_box_no_bottom(BoxSpec {
                    min: Vec3::new(cx - half_depth, base_y, seam_z - half_thick),
                    max: Vec3::new(cx + half_depth, top_y, seam_z + half_thick),
                    uv_scale: 3.0,
                });
            }
        }
    }

    if batch.is_empty() {
        return;
    }
    let mat = palette
        .standard_slots
        .get(&MaterialSlot::PlasterMuted)
        .cloned()
        .unwrap_or_else(|| palette.courtyard_curb.clone());
    commands.spawn((
        TerrainScopedEntity,
        Mesh3d(meshes.add(batch.into_mesh(true))),
        MeshMaterial3d(mat),
        Transform::IDENTITY,
        NotShadowCaster,
    ));
}
