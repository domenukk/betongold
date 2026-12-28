//! Mesh-child spawning helpers (binding facade, 3D interior parallax window, foliage-card, and
//! standard PBR materials) plus per-frame dynamic uniform & emissive synchronization.

use bevy::{ecs::system::SystemParam, light::NotShadowCaster, prelude::*};
use bg_forge::MaterialSlot;

use crate::{
    lighting::presets::MoodLightingPreset,
    materials::{
        BerlinMaterialPalette, CachedForgeMesh, FacadeVariant, facade_roughness_floor,
        is_facade_slot, is_roof_slot, is_window_slot,
    },
    shaders::{
        BerlinFacadeMaterial, BerlinFacadeUniforms, BerlinGroundMaterial, BerlinGroundUniforms,
        BerlinWindowMaterial, GroundSurfaceKind, SpreeWaterMaterial,
    },
};

/// Optional material overrides when spawning a [`CachedForgeMesh`] as child entities.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpawnMeshStyle {
    /// Facade weathering/selection variant for masonry/plaster submeshes.
    pub facade_variant: FacadeVariant,
    /// Optional coat variant index (`0..6`) overriding [`MaterialSlot::ClothCoat`].
    pub coat_variant: Option<usize>,
    /// Optional foliage tint index (`0..4`) overriding `FoliageCard` / `FoliageLeaf`.
    pub foliage_variant: Option<usize>,
    /// Optional muted horizon plaster index (`0..7`) replacing plaster slots on horizon blocks.
    pub horizon_variant: Option<usize>,
    /// Optional varied roof index (`0..3`) replacing roof slots on horizon blocks.
    pub horizon_roof_variant: Option<usize>,
    /// When `true`, swaps roof and window slots to calm neutral-neighbor architectural maquette materials.
    pub neutral_maquette: bool,
    /// When `true`, marks spawned submeshes with [`NotShadowCaster`].
    pub no_shadows: bool,
    /// When `true`, skips the 3D parallax window shader (uses lightweight `StandardMaterial` on far horizon).
    pub simple_windows: bool,
    /// Local transform offset relative to parent entity.
    pub local_transform: Transform,
}

const fn horizon_slot_offset(slot: MaterialSlot) -> usize {
    match slot {
        MaterialSlot::PlasterOchre | MaterialSlot::RoofSlate => 1,
        MaterialSlot::PlasterRose | MaterialSlot::RoofTar => 2,
        MaterialSlot::PlasterMint => 3,
        MaterialSlot::PlasterMuted => 4,
        MaterialSlot::PlasterLimestone => 5,
        MaterialSlot::PlasterWhite => 6,
        _ => 0,
    }
}

/// Spawns all submeshes of `cached` as children of `parent`.
///
/// The caller must ensure `parent` includes `Visibility::default()` (Bevy `0.20` `B0004`).
#[expect(
    clippy::too_many_lines,
    reason = "Flat material dispatch mapping each semantic MaterialSlot to its Bevy material handle"
)]
pub fn spawn_forge_mesh_children(
    parent: &mut ChildSpawnerCommands<'_>,
    cached: &CachedForgeMesh,
    palette: &BerlinMaterialPalette,
    style: SpawnMeshStyle,
) {
    for sub in &cached.submeshes {
        let mut child = if style.neutral_maquette
            && !style.simple_windows
            && sub.slot == MaterialSlot::WindowLit
        {
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(palette.window_neutral_lit.clone()),
                style.local_transform,
            ))
        } else if style.neutral_maquette && is_window_slot(sub.slot) {
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(palette.neutral_window.clone()),
                style.local_transform,
            ))
        } else if !style.simple_windows && is_window_slot(sub.slot) {
            let mat = match sub.slot {
                MaterialSlot::WindowLit => palette.window_lit.clone(),
                MaterialSlot::WindowClub => palette.window_club.clone(),
                MaterialSlot::GlassCrown => palette.window_crown.clone(),
                _ => palette.window_dark.clone(),
            };
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(mat),
                style.local_transform,
            ))
        } else if let Some(r_idx) = style.horizon_roof_variant
            && is_roof_slot(sub.slot)
        {
            let idx = (r_idx + horizon_slot_offset(sub.slot))
                % palette.horizon_roof_variants.len().max(1);
            let Some(handle) = palette.horizon_roof_variants.get(idx).cloned() else {
                continue;
            };
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(handle),
                style.local_transform,
            ))
        } else if style.neutral_maquette && is_roof_slot(sub.slot) {
            let handle = match sub.slot {
                MaterialSlot::RoofClay => palette.neutral_roof_clay.clone(),
                MaterialSlot::RoofSlate => palette.neutral_roof_slate.clone(),
                _ => palette.neutral_roof_tar.clone(),
            };
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(handle),
                style.local_transform,
            ))
        } else if let Some(h_idx) = style.horizon_variant
            && is_facade_slot(sub.slot)
            && !matches!(
                sub.slot,
                MaterialSlot::StonePlinth | MaterialSlot::TrimCream
            )
        {
            let idx = (h_idx + horizon_slot_offset(sub.slot))
                % palette.horizon_plaster_variants.len().max(1);
            let Some(handle) = palette.horizon_plaster_variants.get(idx).cloned() else {
                continue;
            };
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(handle),
                style.local_transform,
            ))
        } else if let Some(f_idx) = style.foliage_variant
            && sub.slot == MaterialSlot::FoliageCard
        {
            let Some(handle) = palette
                .foliage_card_variants
                .get(f_idx % palette.foliage_card_variants.len().max(1))
                .cloned()
            else {
                continue;
            };
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(handle),
                style.local_transform,
            ))
        } else if let Some(f_idx) = style.foliage_variant
            && sub.slot == MaterialSlot::FoliageLeaf
        {
            let Some(handle) = palette
                .foliage_variants
                .get(f_idx % palette.foliage_variants.len().max(1))
                .cloned()
            else {
                continue;
            };
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(handle),
                style.local_transform,
            ))
        } else if let Some(c_idx) = style.coat_variant
            && sub.slot == MaterialSlot::ClothCoat
        {
            let Some(handle) = palette
                .coat_variants
                .get(c_idx % palette.coat_variants.len().max(1))
                .cloned()
            else {
                continue;
            };
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(handle),
                style.local_transform,
            ))
        } else if let Some(facade_set) = palette.facade_slots.get(&sub.slot) {
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(facade_set.get(style.facade_variant)),
                style.local_transform,
            ))
        } else if let Some(std_handle) = palette.standard_slots.get(&sub.slot) {
            parent.spawn((
                Mesh3d(sub.mesh.clone()),
                MeshMaterial3d(std_handle.clone()),
                style.local_transform,
            ))
        } else {
            continue;
        };

        if style.no_shadows {
            child.insert(NotShadowCaster);
        }
    }
}

/// Spawns a soft radial contact-AO grounding quad as a child of `parent`.
pub fn spawn_contact_ao_quad(
    parent: &mut ChildSpawnerCommands<'_>,
    palette: &BerlinMaterialPalette,
    width_m: f32,
    depth_m: f32,
    local_y: f32,
) {
    parent.spawn((
        Mesh3d(palette.unit_quad.clone()),
        MeshMaterial3d(palette.contact_ao.clone()),
        Transform::from_xyz(0.0, local_y, 0.0).with_scale(Vec3::new(width_m, 1.0, depth_m)),
        NotShadowCaster,
    ));
}

/// Spawns an additive radial ground light-pool decal child (modulated automatically by mood).
pub fn spawn_light_pool_quad(
    parent: &mut ChildSpawnerCommands<'_>,
    palette: &BerlinMaterialPalette,
    material: Handle<StandardMaterial>,
    offset: Vec3,
    diameter_m: f32,
) {
    parent.spawn((
        Mesh3d(palette.unit_quad.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(offset).with_scale(Vec3::new(diameter_m, 1.0, diameter_m)),
        NotShadowCaster,
    ));
}

/// Mutable asset storage bundle passed into [`sync_dynamic_materials`] (`<= 7` args).
#[derive(SystemParam)]
pub struct DynamicMaterialStorages<'w> {
    /// Standard PBR material storage.
    pub standard: ResMut<'w, Assets<StandardMaterial>>,
    /// Facade extension material storage.
    pub facades: ResMut<'w, Assets<BerlinFacadeMaterial>>,
    /// Ground extension material storage.
    pub grounds: ResMut<'w, Assets<BerlinGroundMaterial>>,
    /// Spree water extension material storage.
    pub waters: ResMut<'w, Assets<SpreeWaterMaterial>>,
    /// 3D interior parallax window material storage.
    pub windows: ResMut<'w, Assets<BerlinWindowMaterial>>,
}

impl core::fmt::Debug for DynamicMaterialStorages<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("DynamicMaterialStorages")
            .finish_non_exhaustive()
    }
}

struct FacadeVariantUpdate<'a> {
    handle: &'a Handle<BerlinFacadeMaterial>,
    grime: f32,
    extra_dark: f32,
    sel_glow: f32,
    desaturate: f32,
    sat_boost: f32,
}

struct GroundVariantUpdate<'a> {
    handle: &'a Handle<BerlinGroundMaterial>,
    kind: GroundSurfaceKind,
    wet_scale: f32,
}

/// Applies the active [`MoodLightingPreset`], `maintenance_pct`, and `time_secs` to dynamic materials.
pub fn sync_dynamic_materials(
    palette: &BerlinMaterialPalette,
    preset: &MoodLightingPreset,
    maintenance_pct: u8,
    time_secs: f32,
    storages: &mut DynamicMaterialStorages<'_>,
) {
    if let Some(mut water) = storages.waters.get_mut(&palette.spree_water) {
        water.extension.uniforms = preset.to_water_uniforms(time_secs);
    }

    let window_jobs = [
        (&palette.window_dark, 0.0_f32, 0.0_f32),
        (&palette.window_lit, 1.0, 1.0),
        (&palette.window_club, 2.0, 1.0),
        (&palette.window_crown, 3.0, 0.5),
    ];
    for (handle, kind, base_lit) in window_jobs {
        if let Some(mut mat) = storages.windows.get_mut(handle) {
            mat.extension.uniforms = preset.to_window_uniforms(kind, base_lit, time_secs);
        }
    }
    if let Some(mut mat) = storages.windows.get_mut(&palette.window_neutral_lit) {
        let neutral_lit = if preset.local_lamp_scale > 0.15 {
            1.0
        } else {
            0.0
        };
        let mut u = preset.to_window_uniforms(1.0, neutral_lit, time_secs);
        let scaled = u.warm_lamp_color.truncate() * 0.72;
        u.warm_lamp_color = scaled.extend(u.warm_lamp_color.w);
        mat.extension.uniforms = u;
    }

    let maint_f = f32::from(maintenance_pct.clamp(40, 120));
    let global_grime = ((100.0 - maint_f) / 60.0).clamp(0.0, 1.0);
    for (&slot, handles) in &palette.facade_slots {
        let floor = facade_roughness_floor(slot);
        let variants = [
            FacadeVariantUpdate {
                handle: &handles.normal,
                grime: global_grime * 0.65,
                extra_dark: 0.0,
                sel_glow: 0.0,
                desaturate: 0.0,
                sat_boost: 1.15,
            },
            FacadeVariantUpdate {
                handle: &handles.neutral,
                grime: global_grime * 0.15,
                extra_dark: 0.0,
                sel_glow: 0.0,
                desaturate: 0.42,
                sat_boost: 1.0,
            },
            FacadeVariantUpdate {
                handle: &handles.weathered,
                grime: global_grime.mul_add(0.35, 0.58).min(0.95),
                extra_dark: 0.14,
                sel_glow: 0.0,
                desaturate: 0.0,
                sat_boost: 1.0,
            },
            FacadeVariantUpdate {
                handle: &handles.selected,
                grime: global_grime * 0.45,
                extra_dark: 0.0,
                sel_glow: 0.85,
                desaturate: 0.0,
                sat_boost: 1.15,
            },
        ];
        for v in variants {
            if let Some(mut mat) = storages.facades.get_mut(v.handle) {
                mat.extension.uniforms = BerlinFacadeUniforms {
                    weather_grime_ao: Vec4::new(v.grime, 0.52, 2.6, preset.wetness),
                    grain_tint_params: Vec4::new(0.14, 0.18, 0.78, v.extra_dark),
                    warm_fill_color: preset.facade_warm_tint.extend(floor),
                    cool_fill_color: preset.facade_cool_tint.extend(v.sel_glow),
                    style_params: Vec4::new(v.desaturate, v.sat_boost, 0.0, 0.0),
                };
            }
        }
    }

    sync_ground_uniforms(palette, preset, time_secs, &mut storages.grounds);
    sync_emissive_and_wet_slots(palette, preset, time_secs, &mut storages.standard);
}

fn sync_ground_uniforms(
    palette: &BerlinMaterialPalette,
    preset: &MoodLightingPreset,
    time_secs: f32,
    grounds: &mut Assets<BerlinGroundMaterial>,
) {
    let fog_rgb = preset.fog_linear_rgb();
    let entries = [
        GroundVariantUpdate {
            handle: &palette.ground_asphalt,
            kind: GroundSurfaceKind::Asphalt,
            wet_scale: 1.0,
        },
        GroundVariantUpdate {
            handle: &palette.ground_sidewalk,
            kind: GroundSurfaceKind::Sidewalk,
            wet_scale: 0.86,
        },
        GroundVariantUpdate {
            handle: &palette.ground_park,
            kind: GroundSurfaceKind::ParkGrass,
            wet_scale: 0.25,
        },
        GroundVariantUpdate {
            handle: &palette.courtyard_grass,
            kind: GroundSurfaceKind::ParkGrass,
            wet_scale: 0.25,
        },
        GroundVariantUpdate {
            handle: &palette.ground_apron,
            kind: GroundSurfaceKind::HorizonApron,
            wet_scale: 0.62,
        },
    ];
    for g in entries {
        if let Some(mut mat) = grounds.get_mut(g.handle) {
            let mut u = BerlinGroundUniforms::for_kind(g.kind);
            u.weather_params = Vec4::new(
                preset.wetness * g.wet_scale,
                preset.puddle_coverage * g.wet_scale,
                g.kind.as_flag(),
                time_secs,
            );
            u.puddle_sky_color = preset.puddle_sky_linear.extend(preset.puddle_sheen_gain);
            u.fog_fade_color = fog_rgb.extend(165.0);
            mat.extension.uniforms = u;
        }
    }
}

fn sync_emissive_and_wet_slots(
    palette: &BerlinMaterialPalette,
    preset: &MoodLightingPreset,
    time_secs: f32,
    standard: &mut Assets<StandardMaterial>,
) {
    // Keep StandardMaterial WindowLit/WindowClub synced for distant simple-window horizon blocks.
    if let Some(handle) = palette.standard_slots.get(&MaterialSlot::WindowLit)
        && let Some(mut mat) = standard.get_mut(handle)
    {
        mat.emissive = preset.window_lit_emissive * 0.72;
    }

    if let Some(handle) = palette.standard_slots.get(&MaterialSlot::WindowClub)
        && let Some(mut mat) = standard.get_mut(handle)
    {
        let pulse = (time_secs * 3.6).sin().mul_add(0.18, 1.0);
        let boost = if preset.local_lamp_scale > 0.2 {
            4.0 * pulse
        } else {
            0.55
        };
        mat.emissive = LinearRgba::rgb(1.0 * boost, 0.26 * boost, 0.56 * boost);
    }

    let beacon_flash = if (time_secs * 9.0).sin() >= 0.0 {
        1.0_f32
    } else {
        0.22_f32
    };
    if let Some(handle) = palette.standard_slots.get(&MaterialSlot::WindowBeacon)
        && let Some(mut mat) = standard.get_mut(handle)
    {
        let gain = beacon_flash * (0.45 + 0.55 * preset.beacon_light_scale.min(1.5));
        mat.emissive = LinearRgba::rgb(0.4 * gain, 2.2 * gain, 10.0 * gain);
    }

    if let Some(mut mat) = standard.get_mut(&palette.lamp_bulb) {
        mat.emissive = preset.lamp_bulb_emissive;
    }

    let wet_rough = (1.0 - preset.wetness * 0.62).clamp(0.32, 1.0);
    for slot in [
        MaterialSlot::RoofClay,
        MaterialSlot::RoofSlate,
        MaterialSlot::RoofTar,
    ] {
        if let Some(handle) = palette.standard_slots.get(&slot)
            && let Some(mut mat) = standard.get_mut(handle)
        {
            mat.perceptual_roughness = wet_rough;
        }
    }
    for handle in [
        &palette.neutral_roof_clay,
        &palette.neutral_roof_slate,
        &palette.neutral_roof_tar,
    ] {
        if let Some(mut mat) = standard.get_mut(handle) {
            mat.perceptual_roughness = wet_rough;
        }
    }

    let warm_s = preset.light_pool_scale;
    if let Some(mut mat) = standard.get_mut(&palette.light_pool_warm) {
        mat.base_color = Color::linear_rgba(0.76 * warm_s, 0.36 * warm_s, 0.08 * warm_s, 1.0);
    }
    if let Some(mut mat) = standard.get_mut(&palette.light_pool_club) {
        mat.base_color = Color::linear_rgba(0.68 * warm_s, 0.16 * warm_s, 0.34 * warm_s, 1.0);
    }
    let blue_s = (0.20 + 0.95 * preset.light_pool_scale) * beacon_flash;
    if let Some(mut mat) = standard.get_mut(&palette.light_pool_blue) {
        mat.base_color = Color::linear_rgba(0.14 * blue_s, 0.62 * blue_s, 1.85 * blue_s, 1.0);
    }
}
