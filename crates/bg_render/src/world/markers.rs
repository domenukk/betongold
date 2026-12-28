//! 3D ownership visual hierarchy (warm U-Bahn-gold plinth trim & compact double-sided rooftop
//! pennant for player houses, burgundy-and-gold pennant & plinth for rival houses) and the
//! smoothly bobbing, spinning 3D golden beacon marker + pulsing ground ring guiding onboarding.

use bevy::{light::NotShadowCaster, prelude::*};
use bg_forge::{AssetMeshId, MaterialSlot};
use bg_kernel::{
    Building, BuildingKind, BuildingOwner, CityGrid, CourtyardSpec, GROUND_Y_M, SIDEWALK_CURB_M,
    TILE_SIZE_M, tile_center_world,
};

use crate::{
    materials::{
        BerlinMaterialPalette, ForgeMeshCatalog, SpawnMeshStyle, spawn_forge_mesh_children,
    },
    world::mesh_util::build_beacon_diamond_mesh,
};

/// World elevation (`m`) for the bold player/rival 3D base plinth trim (cleanly outside curb shadow).
pub const PLINTH_TRIM_WORLD_Y_M: f32 = GROUND_Y_M + 0.18;

/// World elevation (`m`) for the pulsing golden beacon ring (strictly above curb `0.14 m`,
/// park turf `0.161 m`, heatmap `0.178 m`, hover outline `0.210 m`, and merge hints `0.228 m`).
pub const BEACON_RING_Y_M: f32 = GROUND_Y_M + 0.238;

/// Marker component attached to player-owned rooftop gold pennants (hidden when `clean_hud == true`).
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct PlayerRoofPennant;

/// Visibility and finish style for a player-owned 3D base plinth trim.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum PlinthTrimStyle {
    /// Standard warm U-Bahn-gold plinth trim (always visible when `!clean_hud`).
    #[default]
    Standard,
    /// Subtle sage/brass plinth trim for [`BuildingKind::CityPark`] (visible only when hovered/selected/beacon).
    ParkActiveOnly,
    /// Crisp subtle brushed-brass plinth trim for [`BuildingKind::UbahnStation`] (always visible when `!clean_hud`).
    TransitSubtle,
}

/// Marker component attached to player-owned warm-gold base plinth trims (hidden when `clean_hud == true`).
#[derive(Component, Debug, Clone, Copy)]
pub struct PlayerPlinthTrim {
    /// Authoritative simulation building ID for glowing the selected or beacon house.
    pub building_id: u32,
    /// Visual finish and active-only visibility rule for this building's plinth trim.
    pub style: PlinthTrimStyle,
}

/// Marker component attached to rival burgundy base plinth trims (hidden when `clean_hud == true`).
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct RivalPlinthTrim;

/// Disjoint ECS query filter matching rooftop pennants and rival plinths hidden in `clean_hud`.
pub type CleanHudMarkerFilter = (
    Or<(With<PlayerRoofPennant>, With<RivalPlinthTrim>)>,
    Without<BeaconArrowEntity>,
    Without<BeaconRingEntity>,
    Without<PlayerPlinthTrim>,
);

/// Disjoint ECS query filter matching [`PlayerPlinthTrim`] entities for visibility & material sync.
pub type PlayerPlinthFilter = (
    Without<BeaconArrowEntity>,
    Without<BeaconRingEntity>,
    Without<PlayerRoofPennant>,
    Without<RivalPlinthTrim>,
);

/// Snapshot of active `(selected, beacon, hovered)` building IDs for plinth highlight swaps.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PlinthHighlightKey {
    /// Currently selected building ID, if any.
    pub selected: Option<u32>,
    /// Currently beacon-highlighted building ID, if any.
    pub beacon: Option<u32>,
    /// Currently hovered building ID, if any.
    pub hovered: Option<u32>,
}

/// Marker component attached to the bobbing/spinning 3D golden beacon diamond/chevron entity.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct BeaconArrowEntity;

/// Marker component attached to the pulsing golden circular ground ring around the beacon house.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct BeaconRingEntity;

/// Persistent singleton entities for the active onboarding golden beacon.
#[derive(Debug, Default)]
pub struct BeaconVisualState {
    /// Floating 3D diamond/chevron entity.
    pub arrow_entity: Option<Entity>,
    /// Pulsing ground ring entity.
    pub ring_entity: Option<Entity>,
}

/// Approximate roof peak height (`m`) in building-local space for rooftop pennants and beacons.
#[must_use]
pub const fn roof_y_for_building(kind: BuildingKind, luxury: bool) -> f32 {
    match kind {
        BuildingKind::Road => 0.0,
        BuildingKind::Altbau => {
            if luxury {
                6.5
            } else {
                6.2
            }
        }
        BuildingKind::Plattenbau => {
            if luxury {
                8.2
            } else {
                7.9
            }
        }
        BuildingKind::Neubau => {
            if luxury {
                6.5
            } else {
                8.2
            }
        }
        BuildingKind::Superblock2x1 => 8.57,
        BuildingKind::Superblock2x2 => 9.75,
        BuildingKind::Spaeti => 4.6,
        BuildingKind::MatchaBistro => 3.7,
        BuildingKind::KlangwerkClub => 5.8,
        BuildingKind::Heizwerk => 7.4,
        BuildingKind::Polizeiwache => 6.4,
        BuildingKind::MegaTower => 21.5,
        BuildingKind::Rathaus => 12.2,
        BuildingKind::CityPark => 2.83,
        BuildingKind::UbahnStation => 4.22,
    }
}

fn sage_trim_material(palette: &BerlinMaterialPalette) -> Handle<StandardMaterial> {
    palette
        .standard_slots
        .get(&MaterialSlot::AwningSage)
        .cloned()
        .unwrap_or_else(|| palette.district_border_brass.clone())
}

/// Resolves the plinth trim material handle for a player-owned building given its style and state.
#[must_use]
pub fn player_plinth_material(
    palette: &BerlinMaterialPalette,
    style: PlinthTrimStyle,
    active: bool,
    selected_or_beacon: bool,
) -> Handle<StandardMaterial> {
    match style {
        PlinthTrimStyle::Standard | PlinthTrimStyle::TransitSubtle if active => {
            palette.player_plinth_gold_active.clone()
        }
        PlinthTrimStyle::Standard => palette.player_plinth_gold.clone(),
        PlinthTrimStyle::ParkActiveOnly if selected_or_beacon => {
            palette.district_border_brass.clone()
        }
        PlinthTrimStyle::ParkActiveOnly => sage_trim_material(palette),
        PlinthTrimStyle::TransitSubtle => palette.district_border_brass.clone(),
    }
}

/// Spawns ownership-identifying plinth trim bars and rooftop pennants as children of a building.
///
/// - [`BuildingOwner::Player`]: refined warm architectural-gold 4-bar plinth trim border + compact
///   double-sided gold rooftop pennant crest (omitted on `CityPark` and `UbahnStation`; `CityPark`
///   shows a subtle sage/brass plinth only when hovered/selected/beacon; all hidden when
///   `clean_hud == true`).
/// - [`BuildingOwner::Rival`]: burgundy 4-bar plinth trim (hidden when `clean_hud == true`) + bold
///   double-sided burgundy-and-gold rooftop pennant.
/// - [`BuildingOwner::Neutral`] / [`BuildingOwner::Civic`]: no plinth trim, no pennant.
pub fn spawn_ownership_markers(
    parent: &mut ChildSpawnerCommands<'_>,
    bldg: &Building,
    palette: &BerlinMaterialPalette,
    plinth_mesh: &Handle<Mesh>,
    highlighted: bool,
    clean_hud: bool,
) {
    let fp_w = f32::from(bldg.w) * TILE_SIZE_M;
    let fp_h = f32::from(bldg.h) * TILE_SIZE_M;
    let roof_y = roof_y_for_building(bldg.kind, bldg.luxury);
    let hud_vis = if clean_hud {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    match bldg.owner {
        BuildingOwner::Player => {
            spawn_player_ownership_markers(
                parent,
                bldg,
                palette,
                plinth_mesh,
                highlighted,
                clean_hud,
            );
        }
        BuildingOwner::Rival => {
            // Burgundy plinth trim (hidden on clean_hud showcase shots) + bold rooftop pennant.
            let plinth_local_y = PLINTH_TRIM_WORLD_Y_M - SIDEWALK_CURB_M * 0.45;
            parent.spawn((
                RivalPlinthTrim,
                Mesh3d(plinth_mesh.clone()),
                MeshMaterial3d(palette.rival_banner.clone()),
                Transform::from_xyz(0.0, plinth_local_y, 0.0).with_scale(Vec3::new(
                    fp_w + 0.06,
                    1.0,
                    fp_h + 0.06,
                )),
                hud_vis,
                NotShadowCaster,
            ));
            parent.spawn((
                RivalPlinthTrim,
                Mesh3d(palette.unit_quad.clone()),
                MeshMaterial3d(palette.rival_banner.clone()),
                Transform::from_xyz(0.0, roof_y + 1.12, 0.46)
                    .with_rotation(Quat::from_rotation_z(core::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.54, 1.0, 0.90)),
                hud_vis,
                NotShadowCaster,
            ));
            for pole_rot in [
                Quat::from_rotation_x(core::f32::consts::FRAC_PI_2),
                Quat::from_rotation_z(core::f32::consts::FRAC_PI_2),
            ] {
                parent.spawn((
                    RivalPlinthTrim,
                    Mesh3d(palette.unit_quad.clone()),
                    MeshMaterial3d(palette.rival_pole.clone()),
                    Transform::from_xyz(0.0, roof_y + 0.78, 0.0)
                        .with_rotation(pole_rot)
                        .with_scale(Vec3::new(0.10, 1.0, 1.65)),
                    hud_vis,
                    NotShadowCaster,
                ));
            }
        }
        BuildingOwner::Neutral | BuildingOwner::Civic => {}
    }
}

fn spawn_player_ownership_markers(
    parent: &mut ChildSpawnerCommands<'_>,
    bldg: &Building,
    palette: &BerlinMaterialPalette,
    plinth_mesh: &Handle<Mesh>,
    highlighted: bool,
    clean_hud: bool,
) {
    let fp_w = f32::from(bldg.w) * TILE_SIZE_M;
    let fp_h = f32::from(bldg.h) * TILE_SIZE_M;
    let roof_y = roof_y_for_building(bldg.kind, bldg.luxury);
    let hud_vis = if clean_hud {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    let style = match bldg.kind {
        BuildingKind::CityPark => PlinthTrimStyle::ParkActiveOnly,
        BuildingKind::UbahnStation => PlinthTrimStyle::TransitSubtle,
        _ => PlinthTrimStyle::Standard,
    };
    let plinth_mat = player_plinth_material(palette, style, highlighted, highlighted);
    let (pad, height_scale) = match style {
        PlinthTrimStyle::ParkActiveOnly => (0.04, 0.55),
        PlinthTrimStyle::TransitSubtle => (0.04, 0.62),
        PlinthTrimStyle::Standard => (0.06, 1.0),
    };
    let plinth_vis = if !clean_hud && (style != PlinthTrimStyle::ParkActiveOnly || highlighted) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let plinth_local_y = PLINTH_TRIM_WORLD_Y_M - SIDEWALK_CURB_M * 0.45;
    parent.spawn((
        PlayerPlinthTrim {
            building_id: bldg.id.0,
            style,
        },
        Mesh3d(plinth_mesh.clone()),
        MeshMaterial3d(plinth_mat),
        Transform::from_xyz(0.0, plinth_local_y, 0.0).with_scale(Vec3::new(
            fp_w + pad,
            height_scale,
            fp_h + pad,
        )),
        plinth_vis,
        NotShadowCaster,
    ));

    // Keep parks and U-Bahn transit entrances crisp and free of rooftop flag clutter.
    if !matches!(
        bldg.kind,
        BuildingKind::CityPark | BuildingKind::UbahnStation
    ) {
        parent.spawn((
            PlayerRoofPennant,
            Mesh3d(palette.unit_quad.clone()),
            MeshMaterial3d(palette.player_pennant_gold.clone()),
            Transform::from_xyz(0.0, roof_y + 0.72, 0.39)
                .with_rotation(Quat::from_rotation_z(core::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(0.46, 1.0, 0.76)),
            hud_vis,
            NotShadowCaster,
        ));
        parent.spawn((
            PlayerRoofPennant,
            Mesh3d(palette.unit_quad.clone()),
            MeshMaterial3d(palette.rival_pole.clone()),
            Transform::from_xyz(0.0, roof_y + 0.50, 0.0)
                .with_rotation(Quat::from_rotation_x(core::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(0.08, 1.0, 1.00)),
            hud_vis,
            NotShadowCaster,
        ));
    }
}

/// Attaches subtle crisp rooftop/courtyard differentiation accents on merged superblocks
/// (`Superblock2x1` / `Superblock2x2`) whenever `bldg.courtyard_spec != CourtyardSpec::Standard`.
pub fn spawn_courtyard_spec_accents(
    parent: &mut ChildSpawnerCommands<'_>,
    bldg: &Building,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    plinth_mesh: &Handle<Mesh>,
) {
    if bldg.courtyard_spec == CourtyardSpec::Standard
        || !matches!(
            bldg.kind,
            BuildingKind::Superblock2x1 | BuildingKind::Superblock2x2
        )
    {
        return;
    }
    let is_2x2 = bldg.kind == BuildingKind::Superblock2x2;
    match bldg.courtyard_spec {
        CourtyardSpec::Standard => {}
        CourtyardSpec::Garden => {
            spawn_garden_accents(parent, palette, catalog, plinth_mesh, is_2x2);
        }
        CourtyardSpec::Concierge => {
            spawn_concierge_accents(parent, palette, plinth_mesh, is_2x2);
        }
        CourtyardSpec::Microlofts => {
            spawn_microlofts_accents(parent, palette, plinth_mesh, is_2x2);
        }
    }
}

fn spawn_garden_accents(
    parent: &mut ChildSpawnerCommands<'_>,
    palette: &BerlinMaterialPalette,
    catalog: &ForgeMeshCatalog,
    plinth_mesh: &Handle<Mesh>,
    is_2x2: bool,
) {
    let sage = sage_trim_material(palette);
    let tree_spots: &[(Vec3, usize)] = if is_2x2 {
        &[
            (Vec3::new(-2.58, 6.80, 2.58), 0),
            (Vec3::new(2.58, 6.80, 2.58), 2),
        ]
    } else {
        &[
            (Vec3::new(-3.02, 6.56, -0.82), 0),
            (Vec3::new(3.02, 6.56, -0.82), 2),
        ]
    };
    if let Some(tree) = catalog.get(AssetMeshId::LindenTree) {
        for &(pos, foliage_idx) in tree_spots {
            parent
                .spawn((
                    Transform::from_translation(pos).with_scale(Vec3::splat(0.30)),
                    Visibility::default(),
                ))
                .with_children(|tp| {
                    spawn_forge_mesh_children(
                        tp,
                        tree,
                        palette,
                        SpawnMeshStyle {
                            foliage_variant: Some(foliage_idx),
                            no_shadows: true,
                            ..SpawnMeshStyle::default()
                        },
                    );
                });
        }
    }
    if is_2x2 {
        spawn_trim_frame(
            parent,
            plinth_mesh,
            &sage,
            Vec3::new(0.0, 8.38, 2.54),
            Vec3::new(4.70, 0.90, 1.68),
        );
        spawn_trim_frame(
            parent,
            plinth_mesh,
            &sage,
            Vec3::new(0.0, 0.22, 0.0),
            Vec3::new(2.96, 0.85, 2.96),
        );
    } else {
        spawn_trim_frame(
            parent,
            plinth_mesh,
            &sage,
            Vec3::new(0.0, 8.48, 0.0),
            Vec3::new(5.26, 0.90, 2.34),
        );
    }
}

fn spawn_concierge_accents(
    parent: &mut ChildSpawnerCommands<'_>,
    palette: &BerlinMaterialPalette,
    plinth_mesh: &Handle<Mesh>,
    is_2x2: bool,
) {
    let brass = &palette.district_border_brass;
    if is_2x2 {
        for cx in [-2.36_f32, 2.36] {
            spawn_trim_frame(
                parent,
                plinth_mesh,
                brass,
                Vec3::new(cx, 9.66, -2.48),
                Vec3::new(1.76, 1.15, 1.68),
            );
        }
        spawn_trim_frame(
            parent,
            plinth_mesh,
            brass,
            Vec3::new(0.0, 8.38, 2.54),
            Vec3::new(4.70, 1.05, 1.68),
        );
    } else {
        spawn_trim_frame(
            parent,
            plinth_mesh,
            brass,
            Vec3::new(0.0, 8.48, 0.0),
            Vec3::new(5.26, 1.15, 2.34),
        );
    }
}

fn spawn_microlofts_accents(
    parent: &mut ChildSpawnerCommands<'_>,
    palette: &BerlinMaterialPalette,
    plinth_mesh: &Handle<Mesh>,
    is_2x2: bool,
) {
    if is_2x2 {
        spawn_skylight_bar(
            parent,
            palette,
            plinth_mesh,
            Vec3::new(0.0, 8.36, -2.14),
            2.40,
            0.34,
        );
        spawn_skylight_bar(
            parent,
            palette,
            plinth_mesh,
            Vec3::new(0.0, 8.28, 2.14),
            2.60,
            0.34,
        );
    } else {
        for sz in [-0.76_f32, 0.76] {
            spawn_skylight_bar(
                parent,
                palette,
                plinth_mesh,
                Vec3::new(0.0, 8.38, sz),
                3.40,
                0.38,
            );
        }
    }
}

fn spawn_trim_frame(
    parent: &mut ChildSpawnerCommands<'_>,
    plinth_mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    pos: Vec3,
    scale: Vec3,
) {
    parent.spawn((
        Mesh3d(plinth_mesh.clone()),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(pos).with_scale(scale),
        NotShadowCaster,
    ));
}

fn spawn_skylight_bar(
    parent: &mut ChildSpawnerCommands<'_>,
    palette: &BerlinMaterialPalette,
    plinth_mesh: &Handle<Mesh>,
    pos: Vec3,
    width: f32,
    depth: f32,
) {
    let curb_mat = palette
        .standard_slots
        .get(&MaterialSlot::MetalIron)
        .unwrap_or(&palette.district_border_charcoal);
    spawn_trim_frame(
        parent,
        plinth_mesh,
        curb_mat,
        pos,
        Vec3::new(width, 1.60, depth),
    );
    parent.spawn((
        Mesh3d(palette.unit_quad.clone()),
        MeshMaterial3d(palette.lamp_bulb.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.135, pos.z).with_scale(Vec3::new(
            (width - 0.18).max(0.2),
            1.0,
            (depth - 0.12).max(0.15),
        )),
        NotShadowCaster,
    ));
}

/// Lazily spawns the persistent golden beacon diamond arrow and pulsing base ring entities.
pub fn ensure_beacon_entities(
    commands: &mut Commands<'_, '_>,
    meshes: &mut Assets<Mesh>,
    palette: &BerlinMaterialPalette,
    beacon: &mut BeaconVisualState,
) {
    if beacon.arrow_entity.is_none() {
        let arrow_mesh = meshes.add(build_beacon_diamond_mesh());
        let entity = commands
            .spawn((
                BeaconArrowEntity,
                Mesh3d(arrow_mesh),
                MeshMaterial3d(palette.beacon_gold.clone()),
                Transform::from_xyz(0.0, -50.0, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id();
        beacon.arrow_entity = Some(entity);
    }
    if beacon.ring_entity.is_none() {
        let entity = commands
            .spawn((
                BeaconRingEntity,
                Mesh3d(palette.unit_quad.clone()),
                MeshMaterial3d(palette.beacon_ring.clone()),
                Transform::from_xyz(0.0, BEACON_RING_Y_M, 0.0),
                Visibility::Hidden,
                NotShadowCaster,
            ))
            .id();
        beacon.ring_entity = Some(entity);
    }
}

/// Disjoint ECS query filter for [`BeaconArrowEntity`].
pub type BeaconArrowFilter = (With<BeaconArrowEntity>, Without<BeaconRingEntity>);

/// Disjoint ECS query filter for [`BeaconRingEntity`].
pub type BeaconRingFilter = (With<BeaconRingEntity>, Without<BeaconArrowEntity>);

/// Mutable transform + visibility query tuple for beacon marker entities.
pub type BeaconTransformItem = (&'static mut Transform, &'static mut Visibility);

/// Updates the visibility and pulsing ground ring of the 3D beacon.
///
/// The 3D diamond arrow remains hidden because Wave 10 renders the ultra-crisp zero-lag animated
/// SVG `beacon_pin` directly above the roof peak (avoiding double-pointer overlap).
pub fn sync_beacon_visuals(
    beacon_building_id: Option<u32>,
    clean_hud: bool,
    time_secs: f32,
    grid: &CityGrid,
    beacon: &BeaconVisualState,
    arrow_query: &mut Query<'_, '_, BeaconTransformItem, BeaconArrowFilter>,
    ring_query: &mut Query<'_, '_, BeaconTransformItem, BeaconRingFilter>,
) {
    if let Some(e) = beacon.arrow_entity
        && let Ok((_, mut vis)) = arrow_query.get_mut(e)
    {
        *vis = Visibility::Hidden;
    }

    let target = if clean_hud {
        None
    } else {
        beacon_building_id.and_then(|id| grid.buildings.iter().find(|b| b.id.0 == id))
    };

    let Some(bldg) = target else {
        if let Some(e) = beacon.ring_entity
            && let Ok((_, mut vis)) = ring_query.get_mut(e)
        {
            *vis = Visibility::Hidden;
        }
        return;
    };

    let center = tile_center_world(bldg.x, bldg.z, bldg.w, bldg.h);

    if let Some(e) = beacon.ring_entity
        && let Ok((mut tf, mut vis)) = ring_query.get_mut(e)
    {
        let footprint_m = f32::from(bldg.w.max(bldg.h)) * TILE_SIZE_M;
        let pulse = (time_secs * 2.6).sin().mul_add(0.5, 0.5);
        let diameter = footprint_m + 1.4 + pulse * 1.6;
        tf.translation = Vec3::new(center.x, BEACON_RING_Y_M, center.z);
        tf.scale = Vec3::new(diameter, 1.0, diameter);
        *vis = Visibility::Visible;
    }
}

#[cfg(test)]
mod tests {
    use bg_kernel::{Archetype, SimState};

    use super::*;
    use crate::world::buildings::{asset_for_building, building_state_hash};

    #[test]
    fn wave11_building_asset_mapping_and_state_hash_track_wear_and_spec() {
        let sim = SimState::new_game(Archetype::RentShark, 2027);
        let mut bldg = sim
            .grid
            .building_at(6, 6)
            .cloned()
            .expect("starter building at (6, 6)");

        bldg.kind = BuildingKind::CityPark;
        assert_eq!(asset_for_building(&bldg), Some(AssetMeshId::CityPark));
        assert!((roof_y_for_building(BuildingKind::CityPark, false) - 2.83).abs() < 1.0e-4);

        bldg.kind = BuildingKind::UbahnStation;
        assert_eq!(asset_for_building(&bldg), Some(AssetMeshId::UbahnStation));
        assert!((roof_y_for_building(BuildingKind::UbahnStation, false) - 4.22).abs() < 1.0e-4);

        bldg.kind = BuildingKind::Neubau;
        bldg.luxury = false;
        assert_eq!(asset_for_building(&bldg), Some(AssetMeshId::PlattenbauLux));
        bldg.luxury = true;
        assert_eq!(asset_for_building(&bldg), Some(AssetMeshId::AltbauLux));

        bldg.kind = BuildingKind::Superblock2x1;
        bldg.courtyard_spec = CourtyardSpec::Standard;
        let h_std = building_state_hash(&bldg, false, false);
        let h_neglected = building_state_hash(&bldg, false, true);
        assert_ne!(h_std, h_neglected);

        bldg.courtyard_spec = CourtyardSpec::Garden;
        let h_garden = building_state_hash(&bldg, false, false);
        bldg.courtyard_spec = CourtyardSpec::Concierge;
        let h_concierge = building_state_hash(&bldg, false, false);
        bldg.courtyard_spec = CourtyardSpec::Microlofts;
        let h_micro = building_state_hash(&bldg, false, false);
        assert_ne!(h_std, h_garden);
        assert_ne!(h_garden, h_concierge);
        assert_ne!(h_concierge, h_micro);
    }
}
