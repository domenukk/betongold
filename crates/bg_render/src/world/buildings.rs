//! Incremental building synchronization, construction scaffolds & rotating tower cranes,
//! squatter banners, golden selection plinth halos, squash-and-stretch pop-in animations,
//! streetlamps, linden park trees, and budgeted warm local `PointLight` pools.

use std::collections::{HashMap, HashSet};

use bevy::{light::NotShadowCaster, prelude::*};
use bg_forge::AssetMeshId;
use bg_kernel::{
    Building, BuildingCondition, BuildingId, BuildingKind, BuildingOwner, CityGrid, CourtyardSpec,
    GRID_SIZE_U8, HERO_BRIDGE_X, RATHAUS_ORIGIN_X, RATHAUS_ORIGIN_Z, SIDEWALK_CURB_M, TILE_SIZE_M,
    TRAM_BRIDGE_X, TerrainKind, building_facing_yaw, is_spree_channel, spree_north_row,
    tile_center_world, tile_index,
};

use crate::{
    config::{BetongoldRenderConfig, FNV1A_OFFSET_BASIS, exp_damp_alpha, fnv1a_mix_u64},
    lighting::LocalMoodLight,
    materials::{
        BerlinMaterialPalette, FacadeVariant, ForgeMeshCatalog, SpawnMeshStyle,
        spawn_contact_ao_quad, spawn_forge_mesh_children, spawn_light_pool_quad,
    },
    world::{
        markers::{
            BeaconVisualState, PlinthHighlightKey, ensure_beacon_entities,
            spawn_courtyard_spec_accents, spawn_ownership_markers,
        },
        mesh_util::{build_unit_frame_mesh, build_unit_plinth_frame_mesh},
        props::spawn_street_furniture,
        terrain::TerrainScopedEntity,
    },
};

/// Marker component on each spawned building root entity.
#[derive(Component, Debug, Clone, Copy)]
pub struct BuildingRootEntity {
    /// Authoritative simulation building ID.
    pub id: BuildingId,
}

/// Marker component on rotating construction tower cranes during `BuildingCondition::Upgrading`.
#[derive(Component, Debug, Clone, Copy)]
pub struct RotatingTowerCrane {
    /// Base yaw (`rad`).
    pub base_yaw: f32,
    /// Rotation speed (`rad/s`).
    pub speed: f32,
}

/// Gentle squash-and-stretch pop-in animation played on newly built or merged structures.
#[derive(Component, Debug, Clone, Copy)]
pub struct PopInAnim {
    /// Elapsed animation time (`s`).
    pub elapsed: f32,
    /// Total animation duration (`s`).
    pub duration: f32,
    /// Target resting scale once pop-in finishes.
    pub target_scale: Vec3,
}

/// Gentle real-time wind sway on `LindenTree` entities (keeps orbit video alive).
#[derive(Component, Debug, Clone, Copy)]
pub struct SwayingTree {
    /// Base orientation yaw (`rad`).
    pub base_yaw: f32,
    /// Per-tree phase offset (`rad`).
    pub phase: f32,
}

/// Cached spawned entity + state hash for a single [`BuildingId`].
#[derive(Debug, Clone, Copy)]
pub struct SpawnedBuildingRecord {
    /// Root entity (always created with `Visibility::default()`).
    pub entity: Entity,
    /// Composite visual state fingerprint (`visual_state_tag` + selected + weathered).
    pub state_hash: u64,
}

/// Incremental synchronization state for the `16×16` world buildings and street props.
#[derive(Resource, Debug, Default)]
pub struct WorldSyncState {
    /// Whether the one-shot static Spree river + outer horizon ring has been spawned.
    pub static_env_spawned: bool,
    /// Fingerprint of the last built `16×16` terrain + road grid.
    pub terrain_fingerprint: Option<u64>,
    /// Incrementally synced non-road buildings keyed by [`BuildingId`].
    pub buildings: HashMap<BuildingId, SpawnedBuildingRecord>,
    /// Shared unit hollow selection halo frame mesh.
    pub halo_mesh: Option<Handle<Mesh>>,
    /// Shared unit 3D 4-bar architectural plinth trim mesh for player & rival footprints.
    pub plinth_mesh: Option<Handle<Mesh>>,
    /// Persistent onboarding golden beacon arrow & pulsing base ring entities.
    pub beacon: BeaconVisualState,
    /// Last observed `clean_hud` flag for instant toggling of ownership markers (pennants & plinths).
    pub last_clean_hud: Option<bool>,
    /// Last applied `(selected, beacon)` highlight key for player plinth glow swaps.
    pub last_plinth_highlight: Option<PlinthHighlightKey>,
    /// Set when buildings are spawned/respawned so plinth highlight materials refresh once.
    pub plinth_materials_dirty: bool,
    /// When `true`, skips pop-in animations on the next building sync (clean instant preset loads).
    pub suppress_next_pop_in: bool,
    /// Scratch set of active building IDs reused across frames.
    seen_ids: HashSet<BuildingId>,
}

/// Resolves the matching `bg_forge` [`AssetMeshId`] for a placed [`Building`].
#[must_use]
pub const fn asset_for_building(bldg: &Building) -> Option<AssetMeshId> {
    match bldg.kind {
        BuildingKind::Road => None,
        BuildingKind::Altbau => {
            if bldg.luxury {
                Some(AssetMeshId::AltbauLux)
            } else {
                match bldg.variant % 3 {
                    0 => Some(AssetMeshId::AltbauA),
                    1 => Some(AssetMeshId::AltbauB),
                    _ => Some(AssetMeshId::AltbauC),
                }
            }
        }
        BuildingKind::Plattenbau => {
            if bldg.luxury {
                Some(AssetMeshId::PlattenbauLux)
            } else {
                Some(AssetMeshId::Plattenbau)
            }
        }
        BuildingKind::Neubau => {
            if bldg.luxury {
                Some(AssetMeshId::AltbauLux)
            } else {
                Some(AssetMeshId::PlattenbauLux)
            }
        }
        BuildingKind::Superblock2x1 => Some(AssetMeshId::Superblock2x1),
        BuildingKind::Superblock2x2 => Some(AssetMeshId::Superblock2x2),
        BuildingKind::Spaeti => Some(AssetMeshId::Spaeti),
        BuildingKind::MatchaBistro => Some(AssetMeshId::MatchaBistro),
        BuildingKind::KlangwerkClub => Some(AssetMeshId::KlangwerkClub),
        BuildingKind::Heizwerk => Some(AssetMeshId::Heizwerk),
        BuildingKind::Polizeiwache => Some(AssetMeshId::Polizeiwache),
        BuildingKind::MegaTower => Some(AssetMeshId::MegaTower),
        BuildingKind::Rathaus => Some(AssetMeshId::Rathaus),
        BuildingKind::CityPark => Some(AssetMeshId::CityPark),
        BuildingKind::UbahnStation => Some(AssetMeshId::UbahnStation),
    }
}

pub(crate) fn building_state_hash(bldg: &Building, selected: bool, neglected: bool) -> u64 {
    let kind_tag = match bldg.kind {
        BuildingKind::Road => 0_u64,
        BuildingKind::Altbau => 1,
        BuildingKind::Plattenbau => 2,
        BuildingKind::Superblock2x1 => 3,
        BuildingKind::Superblock2x2 => 4,
        BuildingKind::Spaeti => 5,
        BuildingKind::MatchaBistro => 6,
        BuildingKind::KlangwerkClub => 7,
        BuildingKind::Heizwerk => 8,
        BuildingKind::Polizeiwache => 9,
        BuildingKind::MegaTower => 10,
        BuildingKind::Rathaus => 11,
        BuildingKind::CityPark => 12,
        BuildingKind::UbahnStation => 13,
        BuildingKind::Neubau => 14,
    };
    let mut h = FNV1A_OFFSET_BASIS;
    h = fnv1a_mix_u64(h, kind_tag);
    h = fnv1a_mix_u64(h, u64::from(bldg.visual_state_tag()));
    h = fnv1a_mix_u64(h, u64::from(bldg.x) | (u64::from(bldg.z) << 8));
    let owner_tag = match bldg.owner {
        BuildingOwner::Player => 0_u64,
        BuildingOwner::Rival => 1_u64,
        BuildingOwner::Civic => 2_u64,
        BuildingOwner::Neutral => 3_u64,
    };
    let spec_tag = match bldg.courtyard_spec {
        CourtyardSpec::Standard => 0_u64,
        CourtyardSpec::Garden => 1_u64,
        CourtyardSpec::Concierge => 2_u64,
        CourtyardSpec::Microlofts => 3_u64,
    };
    h = fnv1a_mix_u64(
        h,
        u64::from(selected) | (u64::from(neglected) << 1) | (owner_tag << 2) | (spec_tag << 4),
    );
    h
}

/// Returns the exact cardinal facing yaw (`rad`) used when spawning and picking `bldg`.
#[must_use]
pub fn building_yaw_rad(bldg: &Building, grid: &CityGrid) -> f32 {
    if bldg.kind == BuildingKind::MegaTower {
        return f32::from(bldg.variant % 4) * core::f32::consts::FRAC_PI_2;
    }
    building_facing_yaw(grid, bldg.x, bldg.z, bldg.w, bldg.h)
}

/// Returns `true` when tile `(x, z)` is a road or bridge tile.
#[must_use]
pub fn has_road_at(grid: &CityGrid, x: i16, z: i16) -> bool {
    let (Ok(ux), Ok(uz)) = (u8::try_from(x), u8::try_from(z)) else {
        return false;
    };
    let Some(idx) = tile_index(ux, uz) else {
        return false;
    };
    let Some(cell) = grid.tiles.get(idx) else {
        return false;
    };
    if cell.terrain == TerrainKind::Bridge {
        return true;
    }
    cell.building_id.is_some_and(|bid| {
        grid.buildings
            .iter()
            .find(|b| b.id == bid)
            .is_some_and(|b| b.kind == BuildingKind::Road)
    })
}

fn building_target_scale() -> Vec3 {
    // Keep flanked 1x1 buildings strictly at 1.00 scale (zero coplanar alley z-fighting!);
    // recessed non-overlapping firewall infill slabs link adjacent residential seams cleanly.
    Vec3::ONE
}

/// Parameters bundled for spawning one building entity (`<= 7` args).
#[derive(Debug)]
pub struct BuildingSpawnCtx<'a> {
    /// Grid for road-facing yaw calculation.
    pub grid: &'a CityGrid,
    /// Material palette.
    pub palette: &'a BerlinMaterialPalette,
    /// Uploaded `bg_forge` mesh catalog.
    pub catalog: &'a ForgeMeshCatalog,
    /// Shared unit hollow selection halo mesh.
    pub halo_mesh: &'a Handle<Mesh>,
    /// Shared unit 3D 4-bar architectural plinth trim mesh.
    pub plinth_mesh: &'a Handle<Mesh>,
    /// Visual facade variant (`Normal`, `Neutral`, `Weathered`, or `Selected`).
    pub facade_variant: FacadeVariant,
    /// Whether this building is currently selected (controls selection halo & plinth glow).
    pub selected: bool,
    /// When `true`, spawns player rooftop gold pennants hidden for uncluttered showcase captures.
    pub clean_hud: bool,
    /// Whether to play the squash-and-stretch pop-in animation.
    pub animate_pop_in: bool,
}

fn spawn_single_building(
    commands: &mut Commands<'_, '_>,
    bldg: &Building,
    ctx: &BuildingSpawnCtx<'_>,
) -> Option<Entity> {
    let mesh_id = asset_for_building(bldg)?;
    let cached = ctx.catalog.get(mesh_id)?;
    let center = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);
    let yaw = building_yaw_rad(bldg, ctx.grid);
    let base_y = SIDEWALK_CURB_M * 0.45;
    let target_scale = building_target_scale();
    let init_scale = if ctx.animate_pop_in {
        Vec3::new(target_scale.x * 1.14, 0.25, target_scale.z * 1.14)
    } else {
        target_scale
    };

    let mut root = commands.spawn((
        BuildingRootEntity { id: bldg.id },
        Transform::from_xyz(center.x, base_y, center.z)
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_scale(init_scale),
        Visibility::default(),
    ));
    if ctx.animate_pop_in {
        root.insert(PopInAnim {
            elapsed: 0.0,
            duration: 0.34,
            target_scale,
        });
    }
    let entity = root.id();

    root.with_children(|parent| {
        spawn_forge_mesh_children(
            parent,
            cached,
            ctx.palette,
            SpawnMeshStyle {
                facade_variant: ctx.facade_variant,
                neutral_maquette: bldg.owner == BuildingOwner::Neutral,
                ..SpawnMeshStyle::default()
            },
        );
        spawn_building_overlays(parent, bldg, ctx);
        let ao_w = f32::from(bldg.w) * TILE_SIZE_M + 0.85;
        let ao_h = f32::from(bldg.h) * TILE_SIZE_M + 0.85;
        spawn_contact_ao_quad(parent, ctx.palette, ao_w, ao_h, 0.02);
        if building_allows_point_light(bldg.kind) {
            spawn_building_mood_light(parent, ctx.palette, bldg);
        }
        spawn_ownership_markers(
            parent,
            bldg,
            ctx.palette,
            ctx.plinth_mesh,
            ctx.selected,
            ctx.clean_hud,
        );
    });

    Some(entity)
}

fn spawn_building_overlays(
    parent: &mut ChildSpawnerCommands<'_>,
    bldg: &Building,
    ctx: &BuildingSpawnCtx<'_>,
) {
    let fp_w = f32::from(bldg.w);
    let fp_h = f32::from(bldg.h);
    if bldg.condition == BuildingCondition::Upgrading {
        if let Some(scaffold) = ctx.catalog.get(AssetMeshId::Scaffold) {
            spawn_forge_mesh_children(
                parent,
                scaffold,
                ctx.palette,
                SpawnMeshStyle {
                    local_transform: Transform::from_scale(Vec3::new(fp_w, 1.0, fp_h)),
                    ..SpawnMeshStyle::default()
                },
            );
        }
        if let Some(crane) = ctx.catalog.get(AssetMeshId::TowerCrane) {
            let crane_yaw = f32::from(u8::try_from(bldg.id.0 % 8).unwrap_or(0)) * 0.78;
            parent
                .spawn((
                    RotatingTowerCrane {
                        base_yaw: crane_yaw,
                        speed: 0.22,
                    },
                    Transform::from_xyz(fp_w * 1.45, 0.0, -fp_h * 1.35)
                        .with_rotation(Quat::from_rotation_y(crane_yaw)),
                    Visibility::default(),
                ))
                .with_children(|c_parent| {
                    spawn_forge_mesh_children(
                        c_parent,
                        crane,
                        ctx.palette,
                        SpawnMeshStyle::default(),
                    );
                });
        }
    }

    if bldg.condition == BuildingCondition::Squatted
        && let Some(banner) = ctx.catalog.get(AssetMeshId::SquatBanner)
    {
        spawn_forge_mesh_children(
            parent,
            banner,
            ctx.palette,
            SpawnMeshStyle {
                local_transform: Transform::from_scale(Vec3::new(fp_w, 1.0, fp_h)),
                ..SpawnMeshStyle::default()
            },
        );
    }

    spawn_courtyard_spec_accents(parent, bldg, ctx.palette, ctx.catalog, ctx.plinth_mesh);

    if ctx.selected {
        parent.spawn((
            Mesh3d(ctx.halo_mesh.clone()),
            MeshMaterial3d(ctx.palette.selection_halo.clone()),
            Transform::from_xyz(0.0, 0.155, 0.0).with_scale(Vec3::new(
                fp_w * TILE_SIZE_M + 0.28,
                1.0,
                fp_h * TILE_SIZE_M + 0.28,
            )),
            NotShadowCaster,
        ));
    }
}

const fn building_allows_point_light(kind: BuildingKind) -> bool {
    matches!(
        kind,
        BuildingKind::Spaeti
            | BuildingKind::MatchaBistro
            | BuildingKind::KlangwerkClub
            | BuildingKind::Polizeiwache
            | BuildingKind::MegaTower
    )
}

fn spawn_building_mood_light(
    parent: &mut ChildSpawnerCommands<'_>,
    palette: &BerlinMaterialPalette,
    bldg: &Building,
) {
    let phase = f32::from(u8::try_from(bldg.id.0 % 16).unwrap_or(0)) * 0.4;
    match bldg.kind {
        BuildingKind::Spaeti | BuildingKind::MatchaBistro => {
            parent.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.72, 0.34),
                    intensity: 0.0,
                    range: 18.0,
                    shadow_maps_enabled: false,
                    ..PointLight::default()
                },
                LocalMoodLight {
                    base_intensity_lm: 240_000.0,
                    is_beacon: false,
                    is_club: false,
                    phase_rad: phase,
                },
                Transform::from_xyz(0.0, 2.6, -2.05),
            ));
            spawn_light_pool_quad(
                parent,
                palette,
                palette.light_pool_warm.clone(),
                Vec3::new(0.0, 0.12, -2.15),
                5.4,
            );
        }
        BuildingKind::KlangwerkClub => {
            parent.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.32, 0.60),
                    intensity: 0.0,
                    range: 20.0,
                    shadow_maps_enabled: false,
                    ..PointLight::default()
                },
                LocalMoodLight {
                    base_intensity_lm: 320_000.0,
                    is_beacon: false,
                    is_club: true,
                    phase_rad: phase,
                },
                Transform::from_xyz(0.0, 3.4, -2.1),
            ));
            spawn_light_pool_quad(
                parent,
                palette,
                palette.light_pool_club.clone(),
                Vec3::new(0.0, 0.12, -2.2),
                6.8,
            );
        }
        BuildingKind::Polizeiwache => {
            // Compact tasteful precinct beacon (prevents nuclear cyan glare on neighboring roofs!).
            parent.spawn((
                PointLight {
                    color: Color::srgb(0.20, 0.56, 1.0),
                    intensity: 0.0,
                    range: 5.5,
                    shadow_maps_enabled: false,
                    ..PointLight::default()
                },
                LocalMoodLight {
                    base_intensity_lm: 24_000.0,
                    is_beacon: true,
                    is_club: false,
                    phase_rad: phase,
                },
                Transform::from_xyz(0.0, 5.4, -0.6),
            ));
            spawn_light_pool_quad(
                parent,
                palette,
                palette.light_pool_blue.clone(),
                Vec3::new(0.0, 0.12, -1.9),
                3.2,
            );
        }
        BuildingKind::MegaTower => {
            parent.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.80, 0.42),
                    intensity: 0.0,
                    range: 28.0,
                    shadow_maps_enabled: false,
                    ..PointLight::default()
                },
                LocalMoodLight {
                    base_intensity_lm: 440_000.0,
                    is_beacon: false,
                    is_club: false,
                    phase_rad: phase,
                },
                Transform::from_xyz(0.0, 12.0, 0.0),
            ));
        }
        _ => {}
    }
}

/// Bundled mutable parameters for [`sync_buildings`] (`<= 7` args).
pub struct SyncBuildingsParams<'a> {
    /// Material palette.
    pub palette: &'a BerlinMaterialPalette,
    /// Uploaded `bg_forge` mesh catalog.
    pub catalog: &'a ForgeMeshCatalog,
    /// Incremental world sync state.
    pub state: &'a mut WorldSyncState,
    /// Mesh asset storage (for lazily creating the unit selection halo mesh).
    pub meshes: &'a mut Assets<Mesh>,
}

impl core::fmt::Debug for SyncBuildingsParams<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SyncBuildingsParams")
            .field("buildings", &self.state.buildings.len())
            .finish_non_exhaustive()
    }
}

/// Ensures shared halo/plinth/beacon meshes exist and incrementally syncs all buildings from `grid`.
pub fn sync_buildings(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    selected_id: Option<BuildingId>,
    maintenance_pct: u8,
    clean_hud: bool,
    params: &mut SyncBuildingsParams<'_>,
) {
    if params.state.halo_mesh.is_none() {
        params.state.halo_mesh = Some(params.meshes.add(build_unit_frame_mesh(0.09)));
    }
    if params.state.plinth_mesh.is_none() {
        // Bold 0.22 m wide (0.055 * 4 m tile), 0.08 m tall 4-bar architectural plinth trim.
        params.state.plinth_mesh =
            Some(params.meshes.add(build_unit_plinth_frame_mesh(0.055, 0.08)));
    }
    ensure_beacon_entities(
        commands,
        params.meshes,
        params.palette,
        &mut params.state.beacon,
    );
    let (Some(halo_mesh), Some(plinth_mesh)) = (
        params.state.halo_mesh.clone(),
        params.state.plinth_mesh.clone(),
    ) else {
        return;
    };

    let low_maint = maintenance_pct < 65;
    let initial_load = params.state.buildings.is_empty() || params.state.suppress_next_pop_in;
    params.state.seen_ids.clear();

    for bldg in &grid.buildings {
        if bldg.kind == BuildingKind::Road {
            continue;
        }
        params.state.seen_ids.insert(bldg.id);
        let selected = selected_id == Some(bldg.id);
        let is_neutral = bldg.owner == BuildingOwner::Neutral;
        let neglected = !is_neutral && (low_maint || bldg.condition_pct < 55);
        let hash = building_state_hash(bldg, selected, neglected);
        if let Some(rec) = params.state.buildings.get(&bldg.id)
            && rec.state_hash == hash
        {
            continue;
        }
        let is_new = !params.state.buildings.contains_key(&bldg.id);
        if let Some(old) = params.state.buildings.remove(&bldg.id) {
            commands.entity(old.entity).despawn();
        }
        let weathered = neglected
            || matches!(
                bldg.condition,
                BuildingCondition::Squatted | BuildingCondition::PipeBurst
            );
        let facade_variant = if is_neutral {
            FacadeVariant::Neutral
        } else if selected {
            FacadeVariant::Selected
        } else if weathered {
            FacadeVariant::Weathered
        } else {
            FacadeVariant::Normal
        };
        let ctx = BuildingSpawnCtx {
            grid,
            palette: params.palette,
            catalog: params.catalog,
            halo_mesh: &halo_mesh,
            plinth_mesh: &plinth_mesh,
            facade_variant,
            selected,
            clean_hud,
            animate_pop_in: is_new && !initial_load,
        };
        if let Some(entity) = spawn_single_building(commands, bldg, &ctx) {
            params.state.buildings.insert(
                bldg.id,
                SpawnedBuildingRecord {
                    entity,
                    state_hash: hash,
                },
            );
            params.state.plinth_materials_dirty = true;
        }
    }

    let mut stale = Vec::new();
    for (&id, &rec) in &params.state.buildings {
        if !params.state.seen_ids.contains(&id) {
            stale.push(StaleBuilding {
                id,
                entity: rec.entity,
            });
        }
    }
    for s in stale {
        params.state.buildings.remove(&s.id);
        commands.entity(s.entity).despawn();
    }
    params.state.suppress_next_pop_in = false;
}

struct StaleBuilding {
    id: BuildingId,
    entity: Entity,
}

/// Spawns deterministic Berlin streetlamps, linden park trees, and budgeted warm `PointLight`
/// pools (Rathaus plaza, Spree-Brücke arches, and key road intersections) tagged with
/// [`TerrainScopedEntity`].
pub fn spawn_street_props_and_lamps(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    config: &BetongoldRenderConfig,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    let max_lights = config.backend.max_local_point_lights().saturating_sub(6);
    let mut lights_used = spawn_hero_plaza_and_bridge_lights(commands, palette, max_lights);
    spawn_park_linden_trees(commands, grid, palette, catalog);
    spawn_road_streetlamps(
        commands,
        grid,
        palette,
        catalog,
        max_lights,
        &mut lights_used,
    );
    spawn_parked_cars(commands, grid, palette, catalog);
    spawn_street_furniture(commands, grid, palette, catalog);
}

fn spawn_hero_plaza_and_bridge_lights(
    commands: &mut Commands<'_, '_>,
    palette: &BerlinMaterialPalette,
    max_lights: usize,
) -> usize {
    let mut lights_used: usize = 0;
    let rathaus_cx = (f32::from(RATHAUS_ORIGIN_X) + 1.0) * TILE_SIZE_M;
    let rathaus_z = (f32::from(RATHAUS_ORIGIN_Z) + 2.45) * TILE_SIZE_M;
    let hero_bridge_x = (f32::from(HERO_BRIDGE_X) + 0.5) * TILE_SIZE_M;
    let hero_bridge_z = (f32::from(spree_north_row(HERO_BRIDGE_X)) + 1.0) * TILE_SIZE_M;
    let tram_bridge_x = (f32::from(TRAM_BRIDGE_X) + 0.5) * TILE_SIZE_M;
    let tram_bridge_z = (f32::from(spree_north_row(TRAM_BRIDGE_X)) + 1.0) * TILE_SIZE_M;
    let hero_lights = [
        HeroLightSpot {
            pos: Vec3::new(rathaus_cx, 4.4, rathaus_z),
            lm: 260_000.0,
            range: 20.0,
            pool_y: SIDEWALK_CURB_M + 0.04,
            pool_diam: 8.4,
        },
        // Tucked strictly beneath the twin-tower brick arch vaults (fixes blown-out bridge deck!).
        HeroLightSpot {
            pos: Vec3::new(hero_bridge_x - 0.8, -0.35, hero_bridge_z - 1.9),
            lm: 65_000.0,
            range: 12.0,
            pool_y: -0.78,
            pool_diam: 3.4,
        },
        HeroLightSpot {
            pos: Vec3::new(hero_bridge_x + 0.8, -0.35, hero_bridge_z + 1.9),
            lm: 65_000.0,
            range: 12.0,
            pool_y: -0.78,
            pool_diam: 3.4,
        },
        HeroLightSpot {
            pos: Vec3::new(tram_bridge_x, -0.35, tram_bridge_z),
            lm: 58_000.0,
            range: 11.0,
            pool_y: -0.78,
            pool_diam: 3.2,
        },
    ];
    for (idx, spot) in hero_lights.iter().enumerate() {
        if lights_used >= max_lights {
            break;
        }
        commands.spawn((
            TerrainScopedEntity,
            PointLight {
                color: Color::srgb(1.0, 0.70, 0.30),
                intensity: 0.0,
                range: spot.range,
                shadow_maps_enabled: false,
                ..PointLight::default()
            },
            LocalMoodLight {
                base_intensity_lm: spot.lm,
                is_beacon: false,
                is_club: false,
                phase_rad: crate::config::usize_to_f32_clamped(idx) * 0.9,
            },
            Transform::from_translation(spot.pos),
        ));
        commands.spawn((
            TerrainScopedEntity,
            Mesh3d(palette.unit_quad.clone()),
            MeshMaterial3d(palette.light_pool_warm.clone()),
            Transform::from_xyz(spot.pos.x, spot.pool_y, spot.pos.z).with_scale(Vec3::new(
                spot.pool_diam,
                1.0,
                spot.pool_diam,
            )),
            NotShadowCaster,
        ));
        lights_used += 1;
    }

    lights_used
}

#[expect(
    clippy::too_many_lines,
    reason = "Flat deterministic tree placement across park tiles and sidewalk corners"
)]
fn spawn_park_linden_trees(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    let Some(tree) = catalog.get(AssetMeshId::LindenTree) else {
        return;
    };
    {
        for tz in 0..GRID_SIZE_U8 {
            for tx in 0..GRID_SIZE_U8 {
                let Some(idx) = tile_index(tx, tz) else {
                    continue;
                };
                if grid.tiles.get(idx).map(|c| c.terrain) != Some(TerrainKind::Park) {
                    continue;
                }
                let is_plaza = (tx == RATHAUS_ORIGIN_X || tx == RATHAUS_ORIGIN_X + 1)
                    && tz == RATHAUS_ORIGIN_Z + 2;
                let cx = (f32::from(tx) + 0.5) * TILE_SIZE_M;
                let cz = (f32::from(tz) + 0.5) * TILE_SIZE_M;
                let offsets: &[TreeSpot] = if is_plaza {
                    if tx == RATHAUS_ORIGIN_X {
                        &[TreeSpot {
                            dx: -1.18,
                            dz: -1.18,
                            yaw: 0.4,
                        }]
                    } else {
                        &[TreeSpot {
                            dx: 1.18,
                            dz: -1.18,
                            yaw: 2.1,
                        }]
                    }
                } else {
                    &[
                        TreeSpot {
                            dx: -1.02,
                            dz: -0.92,
                            yaw: 0.4,
                        },
                        TreeSpot {
                            dx: 0.98,
                            dz: 0.88,
                            yaw: 2.3,
                        },
                    ]
                };
                for (spot_i, spot) in offsets.iter().enumerate() {
                    let seed = u64::from(tx.wrapping_mul(19) ^ tz.wrapping_mul(37))
                        .wrapping_add(u64::try_from(spot_i).unwrap_or(0) * 13);
                    let yaw = spot.yaw + f32::from(u8::try_from(seed & 15).unwrap_or(0)) * 0.39;
                    let scale_var = 0.80
                        + (f32::from(u8::try_from((seed >> 4) & 15).unwrap_or(0)) / 15.0) * 0.52;
                    let foliage_var = Some(usize::try_from(seed % 4).unwrap_or(0));
                    commands
                        .spawn((
                            TerrainScopedEntity,
                            SwayingTree {
                                base_yaw: yaw,
                                phase: f32::from(u8::try_from(seed & 63).unwrap_or(0)) * 0.2,
                            },
                            Transform::from_xyz(cx + spot.dx, SIDEWALK_CURB_M * 1.15, cz + spot.dz)
                                .with_rotation(Quat::from_rotation_y(yaw))
                                .with_scale(Vec3::splat(scale_var)),
                            Visibility::default(),
                        ))
                        .with_children(|parent| {
                            spawn_forge_mesh_children(
                                parent,
                                tree,
                                palette,
                                SpawnMeshStyle {
                                    foliage_variant: foliage_var,
                                    ..SpawnMeshStyle::default()
                                },
                            );
                            spawn_contact_ao_quad(
                                parent,
                                palette,
                                2.7 * scale_var,
                                2.7 * scale_var,
                                0.02,
                            );
                        });
                }
            }
        }
    }
    // 4. Extra charming sidewalk street-trees on wide mid-block corners clear of crosswalks.
    let sidewalk_trees = [
        [20.4_f32, 23.2],
        [20.4, 34.8],
        [27.6, 27.6],
        [44.4, 27.6],
        [16.6, 42.6],
    ];
    for (idx, pos) in sidewalk_trees.iter().enumerate() {
        let seed = u64::try_from(idx).unwrap_or(0) * 29 + 71;
        let yaw = f32::from(u8::try_from(seed & 15).unwrap_or(0)) * 0.41;
        let scale = 0.72 + (f32::from(u8::try_from((seed >> 4) & 7).unwrap_or(0)) / 7.0) * 0.18;
        let foliage_var = Some(idx % 4);
        commands
            .spawn((
                TerrainScopedEntity,
                Transform::from_xyz(pos[0], SIDEWALK_CURB_M, pos[1])
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(scale)),
                Visibility::default(),
            ))
            .with_children(|parent| {
                spawn_forge_mesh_children(
                    parent,
                    tree,
                    palette,
                    SpawnMeshStyle {
                        foliage_variant: foliage_var,
                        ..SpawnMeshStyle::default()
                    },
                );
                spawn_contact_ao_quad(parent, palette, 2.1, 2.1, 0.02);
            });
    }
}

fn spawn_road_streetlamps(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    max_lights: usize,
    lights_used: &mut usize,
) {
    let Some(lamp) = catalog.get(AssetMeshId::StreetLamp) else {
        return;
    };
    {
        for tz in 0..GRID_SIZE_U8 {
            for tx in 0..GRID_SIZE_U8 {
                if !has_road_at(grid, i16::from(tx), i16::from(tz)) {
                    continue;
                }
                if (u16::from(tx) + u16::from(tz)) % 3 != 0 {
                    continue;
                }
                let x = f32::from(tx) * TILE_SIZE_M + 0.28;
                let z = f32::from(tz) * TILE_SIZE_M + 0.28;
                let add_light =
                    *lights_used < max_lights && (u16::from(tx) * 3 + u16::from(tz)) % 2 == 0;
                commands
                    .spawn((
                        TerrainScopedEntity,
                        Transform::from_xyz(x, SIDEWALK_CURB_M, z),
                        Visibility::default(),
                    ))
                    .with_children(|parent| {
                        spawn_forge_mesh_children(
                            parent,
                            lamp,
                            palette,
                            SpawnMeshStyle {
                                no_shadows: true,
                                ..SpawnMeshStyle::default()
                            },
                        );
                        spawn_contact_ao_quad(parent, palette, 0.95, 0.95, 0.02);
                        spawn_light_pool_quad(
                            parent,
                            palette,
                            palette.light_pool_warm.clone(),
                            Vec3::new(0.0, 0.03, 0.0),
                            3.6,
                        );
                        if add_light {
                            parent.spawn((
                                PointLight {
                                    color: Color::srgb(1.0, 0.66, 0.30),
                                    intensity: 0.0,
                                    range: 15.0,
                                    shadow_maps_enabled: false,
                                    ..PointLight::default()
                                },
                                LocalMoodLight {
                                    base_intensity_lm: 105_000.0,
                                    is_beacon: false,
                                    is_club: false,
                                    phase_rad: f32::from(tx + tz) * 0.7,
                                },
                                Transform::from_xyz(0.0, 2.75, 0.0),
                            ));
                        }
                    });
                if add_light {
                    *lights_used += 1;
                }
            }
        }
    }
}

fn road_degree(grid: &CityGrid, ix: i16, iz: i16) -> u8 {
    u8::from(has_road_at(grid, ix, iz - 1))
        + u8::from(has_road_at(grid, ix, iz + 1))
        + u8::from(has_road_at(grid, ix + 1, iz))
        + u8::from(has_road_at(grid, ix - 1, iz))
}

fn spawn_parked_cars(
    commands: &mut Commands<'_, '_>,
    grid: &CityGrid,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
) {
    let Some(car) = catalog.get(AssetMeshId::ParkedCar) else {
        return;
    };
    for tz in 0..GRID_SIZE_U8 {
        for tx in 0..GRID_SIZE_U8 {
            if is_spree_channel(tx, tz) || !has_road_at(grid, i16::from(tx), i16::from(tz)) {
                continue;
            }
            let ix = i16::from(tx);
            let iz = i16::from(tz);
            let has_n = has_road_at(grid, ix, iz - 1);
            let has_s = has_road_at(grid, ix, iz + 1);
            let has_e = has_road_at(grid, ix + 1, iz);
            let has_w = has_road_at(grid, ix - 1, iz);
            if u8::from(has_n) + u8::from(has_s) + u8::from(has_e) + u8::from(has_w) != 2 {
                continue;
            }
            // Strictly mid-block: never park adjacent to a cross-street intersection or bridge ramp!
            let adj_intersection = if has_n && has_s {
                road_degree(grid, ix, iz - 1) >= 3
                    || road_degree(grid, ix, iz + 1) >= 3
                    || is_spree_channel(tx, tz.saturating_sub(1))
                    || is_spree_channel(tx, (tz + 1).min(GRID_SIZE_U8 - 1))
            } else if has_e && has_w {
                road_degree(grid, ix - 1, iz) >= 3 || road_degree(grid, ix + 1, iz) >= 3
            } else {
                true
            };
            if adj_intersection {
                continue;
            }
            // Keep parked cars minimal and softly muted (warm slate/cream/charcoal/taupe).
            let hash = u16::from(tx.wrapping_mul(11) ^ tz.wrapping_mul(17));
            if !hash.is_multiple_of(5) {
                continue;
            }
            let cx = (f32::from(tx) + 0.5) * TILE_SIZE_M;
            let cz = (f32::from(tz) + 0.5) * TILE_SIZE_M;
            let side = if (hash & 1) == 0 { 1.0_f32 } else { -1.0 };
            let (px, pz, yaw) = if has_n && has_s {
                (
                    cx + side * 1.06,
                    cz,
                    if side > 0.0 {
                        0.0
                    } else {
                        core::f32::consts::PI
                    },
                )
            } else if has_e && has_w {
                (
                    cx,
                    cz + side * 1.06,
                    if side > 0.0 {
                        core::f32::consts::FRAC_PI_2
                    } else {
                        -core::f32::consts::FRAC_PI_2
                    },
                )
            } else {
                continue;
            };
            let color_idx = usize::from(hash % 4);
            commands
                .spawn((
                    TerrainScopedEntity,
                    Transform::from_xyz(px, 0.03, pz).with_rotation(Quat::from_rotation_y(yaw)),
                    Visibility::default(),
                ))
                .with_children(|parent| {
                    spawn_forge_mesh_children(
                        parent,
                        car,
                        palette,
                        SpawnMeshStyle {
                            coat_variant: Some(color_idx),
                            no_shadows: true,
                            ..SpawnMeshStyle::default()
                        },
                    );
                    spawn_contact_ao_quad(parent, palette, 1.45, 2.25, 0.02);
                });
        }
    }
}

struct HeroLightSpot {
    pos: Vec3,
    lm: f32,
    range: f32,
    pool_y: f32,
    pool_diam: f32,
}

struct TreeSpot {
    dx: f32,
    dz: f32,
    yaw: f32,
}

/// Disjoint ECS query filter for rotating tower cranes.
pub type CraneAnimFilter = (
    Without<PopInAnim>,
    Without<SwayingTree>,
    Without<BuildingRootEntity>,
);

/// Disjoint ECS query filter for building pop-in animations.
pub type PopInAnimFilter = (Without<RotatingTowerCrane>, Without<SwayingTree>);

/// Disjoint ECS query filter for wind-swaying linden trees.
pub type TreeAnimFilter = (
    Without<RotatingTowerCrane>,
    Without<PopInAnim>,
    Without<BuildingRootEntity>,
);

/// Disjoint ECS query filter for settled building root hover scale springs.
pub type BuildingHoverFilter = (
    Without<PopInAnim>,
    Without<RotatingTowerCrane>,
    Without<SwayingTree>,
);

/// Steps rotating tower cranes, swaying trees, and squash-and-stretch building pop-in animations.
pub fn animate_buildings(
    commands: &mut Commands<'_, '_>,
    dt: f32,
    time_secs: f32,
    cranes: &mut Query<'_, '_, (&mut Transform, &RotatingTowerCrane), CraneAnimFilter>,
    pop_ins: &mut Query<'_, '_, (Entity, &mut Transform, &mut PopInAnim), PopInAnimFilter>,
    trees: &mut Query<'_, '_, (&mut Transform, &SwayingTree), TreeAnimFilter>,
) {
    for (mut tf, crane) in cranes {
        let sway = (time_secs * crane.speed).sin() * 0.65;
        tf.rotation = Quat::from_rotation_y(crane.base_yaw + sway);
    }
    for (mut tf, tree) in trees {
        let rx = (time_secs * 1.45 + tree.phase).sin() * 0.022;
        let rz = (time_secs * 1.12 + tree.phase * 1.3).cos() * 0.018;
        tf.rotation = Quat::from_rotation_y(tree.base_yaw)
            * Quat::from_rotation_x(rx)
            * Quat::from_rotation_z(rz);
    }
    for (entity, mut tf, mut anim) in pop_ins {
        anim.elapsed += dt;
        let t = (anim.elapsed / anim.duration.max(0.05)).clamp(0.0, 1.0);
        if t >= 1.0 {
            tf.scale = anim.target_scale;
            commands.entity(entity).remove::<PopInAnim>();
        } else {
            // Tactile damped overshoot curve (bouncy architectural block placement).
            let overshoot = (t * core::f32::consts::PI).sin() * (1.0 - t) * 0.24;
            let sy = (0.25 + 0.75 * t + overshoot).clamp(0.25, 1.18);
            let sxz = (1.14 - 0.14 * t - overshoot * 0.5).clamp(0.90, 1.18);
            tf.scale = Vec3::new(anim.target_scale.x * sxz, sy, anim.target_scale.z * sxz);
        }
    }
}

/// Smoothly interpolates the hovered building's root scale toward `1.018` (and back to `1.0` when
/// unhovered), snapping cleanly to `1.0` when `clean_hud` is active so showcase shots stay pristine.
pub fn animate_building_hover_springs(
    dt: f32,
    hovered_building_id: Option<u32>,
    clean_hud: bool,
    roots: &mut Query<'_, '_, (&mut Transform, &BuildingRootEntity), BuildingHoverFilter>,
) {
    let alpha = exp_damp_alpha(22.0, dt);
    for (mut tf, root) in roots {
        let target = if !clean_hud && hovered_building_id == Some(root.id.0) {
            Vec3::splat(1.018)
        } else {
            Vec3::ONE
        };
        let delta_sq = (tf.scale - target).length_squared();
        if delta_sq <= 1.0e-8 {
            continue;
        }
        if clean_hud || delta_sq <= 1.0e-6 {
            tf.scale = target;
        } else {
            tf.scale = tf.scale.lerp(target, alpha);
        }
    }
}
