//! Calibrated hybrid PBR + custom `ExtendedMaterial` palette combining embedded `512×512`
//! seamless Berlin PBR surface plates (with Sobel/Scharr normals, derived ORM, and coverage-preserving
//! leaf mipmaps), 3D interior parallax mapping windows, procedural radial decals, and fading VFX.

pub mod decals;
pub mod pbr_cook;
pub mod sync;
pub mod upload;

use std::collections::HashMap;

use bevy::{
    ecs::system::SystemParam, material::AlphaMode, math::Affine2, pbr::ExtendedMaterial, prelude::*,
};
use bg_forge::{EmissiveRole, MaterialSlot, MaterialSlotSpec};

pub use decals::{AURA_RING_PEAK_UV_RADIUS, ProceduralDecalTextures};
pub use pbr_cook::HybridPbrBank;
pub use sync::{
    DynamicMaterialStorages, SpawnMeshStyle, spawn_contact_ao_quad, spawn_forge_mesh_children,
    spawn_light_pool_quad, sync_dynamic_materials,
};
pub use upload::{
    CachedForgeMesh, CachedSubmesh, ForgeMeshCatalog, MipFilterKind, ProceduralTextureBank,
    UploadedTextureTriad, asset_mesh_index, forge_submesh_to_bevy_mesh, rgba_texture_to_bevy_image,
};

use crate::{
    config::{BetongoldRenderConfig, RenderBackend},
    shaders::{
        BerlinFacadeExtension, BerlinFacadeMaterial, BerlinFacadeUniforms, BerlinGroundExtension,
        BerlinGroundMaterial, BerlinGroundUniforms, BerlinWindowExtension, BerlinWindowMaterial,
        BerlinWindowUniforms, GroundSurfaceKind, SpreeWaterExtension, SpreeWaterMaterial,
        SpreeWaterUniforms,
    },
};

/// Visual weathering / selection / neutral-ownership variant for architectural facade materials.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FacadeVariant {
    /// Standard maintained building (full vivid warm pastel plaster for player & civic houses).
    #[default]
    Normal,
    /// Softly muted, slightly cooler architectural-maquette tint for `BuildingOwner::Neutral` neighbors.
    Neutral,
    /// Neglected, squatted, or pipe-burst building with heightened grime and subtle darkening.
    Weathered,
    /// Currently selected building with restrained warm U-Bahn gold highlight.
    Selected,
}

/// Four pre-allocated `BerlinFacadeMaterial` handles for a single facade [`MaterialSlot`].
#[derive(Debug, Clone)]
pub struct FacadeVariantHandles {
    /// Standard maintained variant.
    pub normal: Handle<BerlinFacadeMaterial>,
    /// Softly muted, slightly cooler neighbor-owned variant.
    pub neutral: Handle<BerlinFacadeMaterial>,
    /// Extra-weathered condition variant.
    pub weathered: Handle<BerlinFacadeMaterial>,
    /// Selected highlight variant.
    pub selected: Handle<BerlinFacadeMaterial>,
}

impl FacadeVariantHandles {
    /// Selects the handle matching `variant`.
    #[must_use]
    pub fn get(&self, variant: FacadeVariant) -> Handle<BerlinFacadeMaterial> {
        match variant {
            FacadeVariant::Normal => self.normal.clone(),
            FacadeVariant::Neutral => self.neutral.clone(),
            FacadeVariant::Weathered => self.weathered.clone(),
            FacadeVariant::Selected => self.selected.clone(),
        }
    }
}

/// Returns `true` when `slot` uses our custom [`BerlinFacadeMaterial`] extension.
#[must_use]
pub const fn is_facade_slot(slot: MaterialSlot) -> bool {
    matches!(
        slot,
        MaterialSlot::PlasterOchre
            | MaterialSlot::PlasterRose
            | MaterialSlot::PlasterMint
            | MaterialSlot::PlasterCream
            | MaterialSlot::PlasterWhite
            | MaterialSlot::PlasterMuted
            | MaterialSlot::PlasterLimestone
            | MaterialSlot::BrickRed
            | MaterialSlot::BrickDark
            | MaterialSlot::ConcretePanel
            | MaterialSlot::StonePlinth
            | MaterialSlot::TrimCream
    )
}

/// Returns `true` when `slot` uses our 3D Interior Parallax Mapping [`BerlinWindowMaterial`].
#[must_use]
pub const fn is_window_slot(slot: MaterialSlot) -> bool {
    matches!(
        slot,
        MaterialSlot::WindowDark
            | MaterialSlot::WindowLit
            | MaterialSlot::WindowClub
            | MaterialSlot::GlassCrown
    )
}

pub(crate) const fn is_roof_slot(slot: MaterialSlot) -> bool {
    matches!(
        slot,
        MaterialSlot::RoofClay | MaterialSlot::RoofSlate | MaterialSlot::RoofTar
    )
}

pub(crate) const fn facade_roughness_floor(slot: MaterialSlot) -> f32 {
    match slot {
        MaterialSlot::PlasterLimestone | MaterialSlot::StonePlinth | MaterialSlot::TrimCream => {
            0.20
        }
        MaterialSlot::BrickRed | MaterialSlot::BrickDark | MaterialSlot::ConcretePanel => 0.24,
        _ => 0.26,
    }
}

/// Complete material registry shared by terrain, buildings, crowds, picking, overlay, and VFX.
#[derive(Resource, Debug, Clone)]
pub struct BerlinMaterialPalette {
    /// Uploaded `512×512` embedded hybrid PBR texture bank (with Scharr normals & ORM).
    pub hybrid: HybridPbrBank,
    /// Uploaded procedural radial alpha decal textures.
    pub decals: ProceduralDecalTextures,
    /// Shared unit horizontal `1×1 m` quad mesh.
    pub unit_quad: Handle<Mesh>,
    /// `BerlinFacadeMaterial` variant triples for all masonry/plaster/brick/stone slots.
    pub facade_slots: HashMap<MaterialSlot, FacadeVariantHandles>,
    /// `BerlinWindowMaterial` handles for 3D interior parallax mapping (`WindowDark`/`Lit`/`Club`/`GlassCrown`).
    pub window_dark: Handle<BerlinWindowMaterial>,
    /// Warm-lit 3D interior parallax window material.
    pub window_lit: Handle<BerlinWindowMaterial>,
    /// Calm-by-day, warmly-lit-by-night 3D parallax window material for neutral Berlin neighbors.
    pub window_neutral_lit: Handle<BerlinWindowMaterial>,
    /// Moody pulsing `KlangwerkClub` 3D interior parallax window material.
    pub window_club: Handle<BerlinWindowMaterial>,
    /// Sleek reflective penthouse/skyscraper 3D interior parallax curtain-wall material.
    pub window_crown: Handle<BerlinWindowMaterial>,
    /// `StandardMaterial` handles for every semantic [`MaterialSlot`].
    pub standard_slots: HashMap<MaterialSlot, Handle<StandardMaterial>>,
    /// Six softly varied muted coat materials for commuters/protesters/parked cars.
    pub coat_variants: Vec<Handle<StandardMaterial>>,
    /// Four subtle foliage canopy tint overrides (`FoliageCard` alpha-tested leaf-sprig variants).
    pub foliage_card_variants: Vec<Handle<StandardMaterial>>,
    /// Four subtle foliage canopy tint overrides for fallback opaque `FoliageLeaf` submeshes.
    pub foliage_variants: Vec<Handle<StandardMaterial>>,
    /// Seven textured stucco plaster materials for distant 360° Berlin horizon quarters.
    pub horizon_plaster_variants: Vec<Handle<StandardMaterial>>,
    /// Three textured roof materials (charcoal slate, terracotta clay, russet umber) for horizon blocks.
    pub horizon_roof_variants: Vec<Handle<StandardMaterial>>,
    /// Softly muted clay roof material for `BuildingOwner::Neutral` neighbors.
    pub neutral_roof_clay: Handle<StandardMaterial>,
    /// Softly muted slate roof material for `BuildingOwner::Neutral` neighbors.
    pub neutral_roof_slate: Handle<StandardMaterial>,
    /// Softly muted tar flat-roof material for `BuildingOwner::Neutral` neighbors.
    pub neutral_roof_tar: Handle<StandardMaterial>,
    /// Calm muted slate-gray window glass for `BuildingOwner::Neutral` neighbors (zero warm glow).
    pub neutral_window: Handle<StandardMaterial>,
    /// Berlin Spree river custom water material.
    pub spree_water: Handle<SpreeWaterMaterial>,
    /// Asphalt road material (`BerlinGroundMaterial` + `tex_asphalt`).
    pub ground_asphalt: Handle<BerlinGroundMaterial>,
    /// Granite cobblestone sidewalk / plaza material (`BerlinGroundMaterial` + `tex_cobble`).
    pub ground_sidewalk: Handle<BerlinGroundMaterial>,
    /// Lush organic park grass material (`BerlinGroundMaterial` + `tex_grass`).
    pub ground_park: Handle<BerlinGroundMaterial>,
    /// Soft warm olive-sage meadow grass for empty buildable `Land` lots (`tex_grass`).
    pub courtyard_grass: Handle<BerlinGroundMaterial>,
    /// Outer horizon apron material (`BerlinGroundMaterial` + `tex_cobble`, matched to `ground_sidewalk`).
    pub ground_apron: Handle<BerlinGroundMaterial>,
    /// Warm cream gravel park walkways and Rathaus plaza paving.
    pub park_gravel: Handle<StandardMaterial>,
    /// Pale warm sandstone curb and coping trim.
    pub courtyard_curb: Handle<StandardMaterial>,
    /// Warm oak timber for tiny park benches.
    pub bench_wood: Handle<StandardMaterial>,
    /// Deep recessed Spree riverbed slab.
    pub riverbed: Handle<StandardMaterial>,
    /// Dressed red-brick Spree embankment retaining wall (`tex_brick`).
    pub embankment_wall: Handle<StandardMaterial>,
    /// Dark wet waterline algae/moss contact band (`y = -0.90..-0.50 m`).
    pub waterline_algae: Handle<StandardMaterial>,
    /// Pale granite embankment coping ledge.
    pub embankment_coping: Handle<StandardMaterial>,
    /// Dark cast-iron waterfront railing & bollard metal.
    pub railing_iron: Handle<StandardMaterial>,
    /// Crisp off-white asphalt lane markings and crosswalk zebra stripes.
    pub road_marking: Handle<StandardMaterial>,
    /// Embedded dark-charcoal iron tram rails (low metallic to avoid reflecting blue sky).
    pub tram_rail: Handle<StandardMaterial>,
    /// Subtle recessed dark-slate groove beneath embedded tram rails.
    pub tram_groove: Handle<StandardMaterial>,
    /// Warm red-brick viaduct material for east tram bridge & arched outer bridges (`tex_brick`).
    pub bridge_stone: Handle<StandardMaterial>,
    /// Refined warm architectural-gold plinth trim for player-owned houses.
    pub player_plinth_gold: Handle<StandardMaterial>,
    /// Brighter warm U-Bahn-gold plinth trim for the currently selected or beacon house.
    pub player_plinth_gold_active: Handle<StandardMaterial>,
    /// Double-sided warm U-Bahn-gold rooftop pennant crest for player-owned houses.
    pub player_pennant_gold: Handle<StandardMaterial>,
    /// Soft emerald-green (`sRGB [68, 178, 112]`) plinth outline for hovered buyable neutral houses.
    pub neutral_hover_plinth: Handle<StandardMaterial>,
    /// Warm U-Bahn-gold flat hover outline for hovered player or civic buildings.
    pub player_hover_plinth: Handle<StandardMaterial>,
    /// Crisp crimson flat hover outline for hovered rival buildings.
    pub rival_hover_plinth: Handle<StandardMaterial>,
    /// Subtle warm charcoal outer trim bar framing the `0..64 m` playable Kreuz-Kiez.
    pub district_border_charcoal: Handle<StandardMaterial>,
    /// Subtle brushed-brass inlay line inside the `0..64 m` playable district boundary trim.
    pub district_border_brass: Handle<StandardMaterial>,
    /// Luminous faceted 3D warm-gold downward beacon chevron/diamond material.
    pub beacon_gold: Handle<StandardMaterial>,
    /// Pulsing warm-gold circular ground ring beneath the active beacon building.
    pub beacon_ring: Handle<StandardMaterial>,
    /// Soft glowing sage-emerald circular effect-radius aura ring (valid adjacency).
    pub aura_ring_valid: Handle<StandardMaterial>,
    /// Soft glowing warm-amber circular effect-radius aura ring (`Heizwerk` utility coverage).
    pub aura_ring_utility: Handle<StandardMaterial>,
    /// Soft terracotta-crimson circular effect-radius aura ring (invalid placement).
    pub aura_ring_invalid: Handle<StandardMaterial>,
    /// Burgundy rooftop pennant flag identifying rival *`ImmoRex` AG* buildings.
    pub rival_banner: Handle<StandardMaterial>,
    /// Brushed brass flagpole for rival *`ImmoRex` AG* rooftop pennants.
    pub rival_pole: Handle<StandardMaterial>,
    /// Glowing hexagonal lantern bulb core (modulated with `LightingMood`).
    pub lamp_bulb: Handle<StandardMaterial>,
    /// Soft radial dark contact-AO grounding decal (`AlphaMode::Blend`).
    pub contact_ao: Handle<StandardMaterial>,
    /// Soft additive warm amber streetlamp / Späti ground light pool (`AlphaMode::Add`).
    pub light_pool_warm: Handle<StandardMaterial>,
    /// Soft additive magenta-amber club ground light pool (`AlphaMode::Add`).
    pub light_pool_club: Handle<StandardMaterial>,
    /// Soft additive flashing electric cobalt-blue police light pool (`AlphaMode::Add`).
    pub light_pool_blue: Handle<StandardMaterial>,
    /// Subtle warm-gold selection plinth/frame halo beneath the selected building.
    pub selection_halo: Handle<StandardMaterial>,
    /// Translucent emerald build ghost material (valid placement ground quad).
    pub ghost_valid: Handle<StandardMaterial>,
    /// Translucent coral-red build ghost material (invalid placement ground quad).
    pub ghost_invalid: Handle<StandardMaterial>,
    /// Shaded translucent emerald architectural hologram material for 3D building ghosts.
    pub ghost_model_valid: Handle<StandardMaterial>,
    /// Shaded translucent coral-red architectural hologram material for invalid 3D building ghosts.
    pub ghost_model_invalid: Handle<StandardMaterial>,
    /// Translucent U-Bahn yellow pulsing merge ghost material.
    pub ghost_merge: Handle<StandardMaterial>,
    /// Warm cream dust puff material (build / demolish).
    pub vfx_dust: Handle<StandardMaterial>,
    /// Warm golden sparkle cube material (merge / payout).
    pub vfx_gold: Handle<StandardMaterial>,
    /// Three opacity-graded smooth translucent rising smoke/steam wisp materials (`0.22 -> 0.03`).
    pub vfx_smoke_tiers: [Handle<StandardMaterial>; 3],
    /// Translucent pale-blue delicate diagonal rain streak material.
    pub vfx_rain: Handle<StandardMaterial>,
    /// Crisp glowing circular annular protest ground ring material.
    pub vfx_protest_ring: Handle<StandardMaterial>,
    /// Soft V-chevron translucent alpha-faded foam wake behind drifting Spree barges.
    pub barge_wake: Handle<StandardMaterial>,
}

/// Bundled asset storages used during startup palette and mesh initialization (`<= 7` params).
#[derive(SystemParam)]
pub struct MaterialAssetStorages<'w> {
    /// Image asset storage.
    pub images: ResMut<'w, Assets<Image>>,
    /// Mesh asset storage.
    pub meshes: ResMut<'w, Assets<Mesh>>,
    /// Standard PBR material storage.
    pub standard: ResMut<'w, Assets<StandardMaterial>>,
    /// Custom facade extended material storage.
    pub facades: ResMut<'w, Assets<BerlinFacadeMaterial>>,
    /// Custom ground extended material storage.
    pub grounds: ResMut<'w, Assets<BerlinGroundMaterial>>,
    /// Custom Spree water extended material storage.
    pub waters: ResMut<'w, Assets<SpreeWaterMaterial>>,
    /// Custom 3D interior parallax window material storage.
    pub windows: ResMut<'w, Assets<BerlinWindowMaterial>>,
}

impl core::fmt::Debug for MaterialAssetStorages<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("MaterialAssetStorages")
            .finish_non_exhaustive()
    }
}

fn srgb_u8(r: u8, g: u8, b: u8) -> Color {
    Color::srgb(
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
    )
}

/// Softly desaturates an sRGB color toward its perceptual luminance with an optional cool tint shift.
fn mute_srgb(color: Color, sat_scale: f32, cool_shift: f32, lum_mul: f32) -> Color {
    let s = color.to_srgba();
    let luma = s.red * 0.299 + s.green * 0.587 + s.blue * 0.114;
    let r = (luma + (s.red - luma) * sat_scale - cool_shift * 0.8) * lum_mul;
    let g = (luma + (s.green - luma) * sat_scale) * lum_mul;
    let b = (luma + (s.blue - luma) * sat_scale + cool_shift) * lum_mul;
    Color::srgba(
        r.clamp(0.0, 1.0),
        g.clamp(0.0, 1.0),
        b.clamp(0.0, 1.0),
        s.alpha,
    )
}

fn bright_tint_for_textured_slot(slot: MaterialSlot, spec: MaterialSlotSpec) -> Color {
    // Rich, saturated Berlin diorama tints tuned for AgX tonemapping (zero chalky pastel wash).
    match slot {
        MaterialSlot::ConcretePanel | MaterialSlot::FoliageCard => Color::WHITE,
        MaterialSlot::RoofClay => srgb_u8(220, 146, 114),
        MaterialSlot::RoofSlate => srgb_u8(168, 178, 194),
        MaterialSlot::BrickRed => srgb_u8(208, 114, 90),
        MaterialSlot::BrickDark => srgb_u8(158, 98, 88),
        MaterialSlot::StonePlinth => srgb_u8(156, 150, 142),
        MaterialSlot::PlasterOchre => srgb_u8(236, 190, 118),
        MaterialSlot::PlasterRose => srgb_u8(224, 154, 136),
        MaterialSlot::PlasterMint => srgb_u8(152, 198, 166),
        MaterialSlot::PlasterCream => srgb_u8(230, 218, 194),
        MaterialSlot::PlasterWhite => srgb_u8(232, 228, 218),
        MaterialSlot::PlasterMuted => srgb_u8(206, 194, 174),
        MaterialSlot::PlasterLimestone => srgb_u8(216, 202, 178),
        MaterialSlot::TrimCream => srgb_u8(248, 240, 224),
        MaterialSlot::RoofTar => srgb_u8(116, 118, 122),
        MaterialSlot::WaterBasin => srgb_u8(34, 96, 104),
        _ => Color::linear_rgba(
            spec.base_linear[0],
            spec.base_linear[1],
            spec.base_linear[2],
            spec.base_linear[3],
        ),
    }
}

fn attach_hybrid_triad(mat: &mut StandardMaterial, triad: &UploadedTextureTriad, tile: f32) {
    mat.base_color_texture = Some(triad.albedo.clone());
    mat.normal_map_texture = Some(triad.normal.clone());
    mat.metallic_roughness_texture = Some(triad.roughness.clone());
    mat.occlusion_texture = Some(triad.roughness.clone());
    mat.perceptual_roughness = 1.0;
    mat.uv_transform = Affine2::from_scale(Vec2::splat(tile));
}

fn build_standard_from_spec(spec: MaterialSlotSpec, hybrid: &HybridPbrBank) -> StandardMaterial {
    let base_color = bright_tint_for_textured_slot(spec.slot, spec);
    let emissive = match spec.emissive_role {
        EmissiveRole::None => LinearRgba::BLACK,
        EmissiveRole::WindowWarm => LinearRgba::rgb(0.36, 0.26, 0.14),
        EmissiveRole::WindowClub => LinearRgba::rgb(0.55, 0.18, 0.34),
        EmissiveRole::PoliceBeacon => LinearRgba::rgb(0.4, 2.2, 6.0),
    };
    let reflectance = match spec.slot {
        MaterialSlot::WindowDark | MaterialSlot::GlassCrown | MaterialSlot::WaterBasin => 0.72,
        MaterialSlot::TrimCream => 0.34,
        _ => 0.42,
    };
    let mut mat = StandardMaterial {
        base_color,
        emissive,
        emissive_exposure_weight: 0.0,
        perceptual_roughness: spec.roughness.clamp(0.05, 0.96),
        metallic: spec.metallic.clamp(0.0, 0.96),
        reflectance,
        ..StandardMaterial::default()
    };

    match spec.slot {
        MaterialSlot::PlasterOchre
        | MaterialSlot::PlasterRose
        | MaterialSlot::PlasterMint
        | MaterialSlot::PlasterCream
        | MaterialSlot::PlasterWhite
        | MaterialSlot::PlasterMuted
        | MaterialSlot::PlasterLimestone => attach_hybrid_triad(&mut mat, &hybrid.stucco, 3.6),
        MaterialSlot::BrickRed | MaterialSlot::BrickDark => {
            attach_hybrid_triad(&mut mat, &hybrid.brick, 4.2);
        }
        MaterialSlot::RoofClay => attach_hybrid_triad(&mut mat, &hybrid.roof_clay, 3.8),
        MaterialSlot::RoofSlate => attach_hybrid_triad(&mut mat, &hybrid.roof_slate, 3.0),
        MaterialSlot::ConcretePanel => attach_hybrid_triad(&mut mat, &hybrid.concrete, 2.6),
        MaterialSlot::StonePlinth => attach_hybrid_triad(&mut mat, &hybrid.cobble, 3.2),
        MaterialSlot::RoofTar => attach_hybrid_triad(&mut mat, &hybrid.asphalt, 2.4),
        MaterialSlot::FoliageCard => {
            mat.base_color_texture = Some(hybrid.linden_leaf.clone());
            mat.alpha_mode = AlphaMode::Mask(0.42);
            mat.double_sided = true;
            mat.cull_mode = None;
            mat.perceptual_roughness = 0.76;
            mat.reflectance = 0.28;
        }
        MaterialSlot::TrimCream => {
            mat.perceptual_roughness = 0.86;
        }
        MaterialSlot::WaterBasin => {
            mat.perceptual_roughness = 0.05;
        }
        _ => {}
    }
    mat
}

fn build_facade_variants(
    spec: MaterialSlotSpec,
    hybrid: &HybridPbrBank,
    facades: &mut Assets<BerlinFacadeMaterial>,
) -> FacadeVariantHandles {
    let base = build_standard_from_spec(spec, hybrid);
    let rough_floor = facade_roughness_floor(spec.slot);

    let mut neutral_base = base.clone();
    let (sat_scale, cool_shift, lum_mul) = match spec.slot {
        MaterialSlot::TrimCream | MaterialSlot::StonePlinth => (0.68, 0.004, 0.98),
        MaterialSlot::BrickRed | MaterialSlot::BrickDark => {
            neutral_base.base_color_texture = Some(hybrid.brick_neutral_albedo.clone());
            (0.88, 0.004, 0.97)
        }
        _ => (0.88, 0.004, 0.98),
    };
    neutral_base.base_color = mute_srgb(base.base_color, sat_scale, cool_shift, lum_mul);

    let mut u_normal = BerlinFacadeUniforms::default();
    u_normal.warm_fill_color.w = rough_floor;
    u_normal.style_params = Vec4::new(0.0, 1.24, 0.0, 0.0);
    let mut u_neutral = u_normal;
    u_neutral.grain_tint_params.w = 0.0;
    u_neutral.style_params = Vec4::new(0.12, 1.08, 0.0, 0.0);
    let mut u_weathered = u_normal;
    u_weathered.weather_grime_ao.x = 0.68;
    u_weathered.grain_tint_params.w = 0.14;
    u_weathered.style_params = Vec4::new(0.0, 1.0, 0.0, 0.0);
    let mut u_selected = u_normal;
    u_selected.cool_fill_color.w = 0.85;

    FacadeVariantHandles {
        normal: facades.add(ExtendedMaterial {
            base: base.clone(),
            extension: BerlinFacadeExtension { uniforms: u_normal },
        }),
        neutral: facades.add(ExtendedMaterial {
            base: neutral_base,
            extension: BerlinFacadeExtension {
                uniforms: u_neutral,
            },
        }),
        weathered: facades.add(ExtendedMaterial {
            base: base.clone(),
            extension: BerlinFacadeExtension {
                uniforms: u_weathered,
            },
        }),
        selected: facades.add(ExtendedMaterial {
            base,
            extension: BerlinFacadeExtension {
                uniforms: u_selected,
            },
        }),
    }
}

fn build_ground_material(
    kind: GroundSurfaceKind,
    base_color: Color,
    triad: &UploadedTextureTriad,
    grounds: &mut Assets<BerlinGroundMaterial>,
) -> Handle<BerlinGroundMaterial> {
    grounds.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color,
            base_color_texture: Some(triad.albedo.clone()),
            normal_map_texture: Some(triad.normal.clone()),
            metallic_roughness_texture: Some(triad.roughness.clone()),
            occlusion_texture: Some(triad.roughness.clone()),
            perceptual_roughness: 1.0,
            metallic: 0.0,
            reflectance: 0.44,
            ..StandardMaterial::default()
        },
        extension: BerlinGroundExtension {
            uniforms: BerlinGroundUniforms::for_kind(kind),
        },
    })
}

fn build_window_mat(
    windows: &mut Assets<BerlinWindowMaterial>,
    kind: f32,
    base_lit: f32,
) -> Handle<BerlinWindowMaterial> {
    let mut u = BerlinWindowUniforms::default();
    u.lit_params.x = base_lit;
    u.lit_params.z = kind;
    windows.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgb(0.08, 0.11, 0.15),
            perceptual_roughness: 0.06,
            metallic: 0.08,
            reflectance: 0.72,
            ..StandardMaterial::default()
        },
        extension: BerlinWindowExtension { uniforms: u },
    })
}

fn add_pbr(
    standard: &mut Assets<StandardMaterial>,
    base_color: Color,
    roughness: f32,
    metallic: f32,
) -> Handle<StandardMaterial> {
    standard.add(StandardMaterial {
        base_color,
        perceptual_roughness: roughness,
        metallic,
        ..StandardMaterial::default()
    })
}

fn add_unlit_decal(
    standard: &mut Assets<StandardMaterial>,
    texture: Option<Handle<Image>>,
    base_color: Color,
    emissive: LinearRgba,
    alpha_mode: AlphaMode,
) -> Handle<StandardMaterial> {
    standard.add(StandardMaterial {
        base_color,
        base_color_texture: texture,
        emissive,
        emissive_exposure_weight: 0.0,
        unlit: true,
        alpha_mode,
        depth_bias: 2.0,
        ..StandardMaterial::default()
    })
}

fn build_textured_swatches(
    standard: &mut Assets<StandardMaterial>,
    colors: &[Color],
    triad: &UploadedTextureTriad,
    tile: f32,
) -> Vec<Handle<StandardMaterial>> {
    colors
        .iter()
        .copied()
        .map(|base_color| {
            standard.add(StandardMaterial {
                base_color,
                base_color_texture: Some(triad.albedo.clone()),
                normal_map_texture: Some(triad.normal.clone()),
                metallic_roughness_texture: Some(triad.roughness.clone()),
                occlusion_texture: Some(triad.roughness.clone()),
                perceptual_roughness: 1.0,
                metallic: 0.0,
                uv_transform: Affine2::from_scale(Vec2::splat(tile)),
                ..StandardMaterial::default()
            })
        })
        .collect()
}

/// Startup system building the entire hybrid [`BerlinMaterialPalette`] and [`ForgeMeshCatalog`].
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
#[expect(
    clippy::too_many_lines,
    reason = "Flat declarative assembly of all shared hybrid PBR material handles at startup"
)]
pub fn init_materials_and_meshes_system(
    mut commands: Commands<'_, '_>,
    config: Res<'_, BetongoldRenderConfig>,
    mut assets: MaterialAssetStorages<'_>,
) {
    let anisotropy = if config.backend == RenderBackend::WebGl2 {
        1
    } else {
        8
    };
    let hybrid = HybridPbrBank::build(&mut assets.images, anisotropy);
    let decals = ProceduralDecalTextures::build(&mut assets.images);
    let unit_quad = assets
        .meshes
        .add(Plane3d::default().mesh().size(1.0, 1.0).build());

    let mut facade_slots = HashMap::with_capacity(14);
    let mut standard_slots = HashMap::with_capacity(MaterialSlot::ALL.len());
    for slot in MaterialSlot::ALL {
        let spec = slot.spec();
        if is_facade_slot(slot) {
            facade_slots.insert(
                slot,
                build_facade_variants(spec, &hybrid, &mut assets.facades),
            );
        }
        standard_slots.insert(
            slot,
            assets.standard.add(build_standard_from_spec(spec, &hybrid)),
        );
    }

    let window_dark = build_window_mat(&mut assets.windows, 0.0, 0.0);
    let window_lit = build_window_mat(&mut assets.windows, 1.0, 1.0);
    let window_neutral_lit = build_window_mat(&mut assets.windows, 1.0, 0.0);
    let window_club = build_window_mat(&mut assets.windows, 2.0, 1.0);
    let window_crown = build_window_mat(&mut assets.windows, 3.0, 0.5);

    let spree_water = assets.waters.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgb(0.14, 0.25, 0.24),
            perceptual_roughness: 0.10,
            metallic: 0.02,
            ..StandardMaterial::default()
        },
        extension: SpreeWaterExtension {
            uniforms: SpreeWaterUniforms::default(),
        },
    });

    // Calm, cohesive architectural-maquette vehicle & commuter palette (warm slate/cream/charcoal/taupe).
    let coat_colors = [
        srgb_u8(94, 102, 112),  // warm slate
        srgb_u8(204, 198, 186), // pale cream-stone
        srgb_u8(64, 66, 70),    // charcoal
        srgb_u8(146, 138, 126), // dusty taupe
        srgb_u8(108, 120, 108), // muted sage
        srgb_u8(82, 92, 106),   // soft graphite-blue
    ];
    // Rich natural Berlin linden canopy tones (curbing neon-lime while deepening interior contrast).
    let foliage_tints = [
        srgb_u8(152, 186, 122), // sunlit linden green
        srgb_u8(130, 168, 108), // deep park linden
        srgb_u8(142, 178, 118), // rich courtyard sage-green
        srgb_u8(164, 192, 126), // warm crown olive
    ];
    let foliage_opaque = [
        srgb_u8(78, 112, 66),
        srgb_u8(66, 98, 58),
        srgb_u8(74, 106, 64),
        srgb_u8(88, 118, 70),
    ];
    // Warm sunlit outer-horizon Berlin maquette palette matching the richer core district.
    let horizon_plaster_tints = [
        srgb_u8(226, 206, 172), // warm honey stone
        srgb_u8(218, 178, 162), // warm Gründerzeit rose
        srgb_u8(228, 220, 202), // sunlit cream
        srgb_u8(174, 198, 178), // soft linden sage
        srgb_u8(218, 202, 178), // warm limestone
        srgb_u8(192, 192, 196), // cool slate-gray
        srgb_u8(216, 176, 154), // warm Berlin terracotta
    ];
    let horizon_roof_variants = vec![
        assets.standard.add(StandardMaterial {
            base_color: srgb_u8(148, 158, 172),
            base_color_texture: Some(hybrid.roof_slate.albedo.clone()),
            normal_map_texture: Some(hybrid.roof_slate.normal.clone()),
            metallic_roughness_texture: Some(hybrid.roof_slate.roughness.clone()),
            perceptual_roughness: 1.0,
            uv_transform: Affine2::from_scale(Vec2::splat(3.0)),
            ..StandardMaterial::default()
        }),
        assets.standard.add(StandardMaterial {
            base_color: srgb_u8(212, 146, 114),
            base_color_texture: Some(hybrid.roof_clay.albedo.clone()),
            normal_map_texture: Some(hybrid.roof_clay.normal.clone()),
            metallic_roughness_texture: Some(hybrid.roof_clay.roughness.clone()),
            perceptual_roughness: 1.0,
            uv_transform: Affine2::from_scale(Vec2::splat(3.2)),
            ..StandardMaterial::default()
        }),
        assets.standard.add(StandardMaterial {
            base_color: srgb_u8(184, 126, 102),
            base_color_texture: Some(hybrid.roof_clay.albedo.clone()),
            normal_map_texture: Some(hybrid.roof_clay.normal.clone()),
            metallic_roughness_texture: Some(hybrid.roof_clay.roughness.clone()),
            perceptual_roughness: 1.0,
            uv_transform: Affine2::from_scale(Vec2::splat(3.2)),
            ..StandardMaterial::default()
        }),
    ];
    let neutral_roof_clay = assets.standard.add(StandardMaterial {
        base_color: srgb_u8(214, 156, 128),
        base_color_texture: Some(hybrid.roof_clay_neutral_albedo.clone()),
        normal_map_texture: Some(hybrid.roof_clay.normal.clone()),
        metallic_roughness_texture: Some(hybrid.roof_clay.roughness.clone()),
        perceptual_roughness: 1.0,
        uv_transform: Affine2::from_scale(Vec2::splat(3.2)),
        ..StandardMaterial::default()
    });
    let neutral_roof_slate = assets.standard.add(StandardMaterial {
        base_color: srgb_u8(168, 178, 192),
        base_color_texture: Some(hybrid.roof_slate_neutral_albedo.clone()),
        normal_map_texture: Some(hybrid.roof_slate.normal.clone()),
        metallic_roughness_texture: Some(hybrid.roof_slate.roughness.clone()),
        perceptual_roughness: 1.0,
        uv_transform: Affine2::from_scale(Vec2::splat(3.0)),
        ..StandardMaterial::default()
    });
    let neutral_roof_tar = assets.standard.add(StandardMaterial {
        base_color: srgb_u8(142, 144, 148),
        base_color_texture: Some(hybrid.asphalt.albedo.clone()),
        normal_map_texture: Some(hybrid.asphalt.normal.clone()),
        metallic_roughness_texture: Some(hybrid.asphalt.roughness.clone()),
        perceptual_roughness: 1.0,
        uv_transform: Affine2::from_scale(Vec2::splat(2.4)),
        ..StandardMaterial::default()
    });
    let neutral_window = assets.standard.add(StandardMaterial {
        base_color: srgb_u8(58, 70, 86),
        emissive: LinearRgba::BLACK,
        emissive_exposure_weight: 0.0,
        perceptual_roughness: 0.22,
        metallic: 0.08,
        reflectance: 0.56,
        ..StandardMaterial::default()
    });

    let coat_variants = coat_colors
        .into_iter()
        .map(|c| add_pbr(&mut assets.standard, c, 0.80, 0.04))
        .collect();
    let foliage_variants = foliage_opaque
        .into_iter()
        .map(|c| add_pbr(&mut assets.standard, c, 0.78, 0.0))
        .collect();
    let foliage_card_variants = foliage_tints
        .into_iter()
        .map(|base_color| {
            assets.standard.add(StandardMaterial {
                base_color,
                base_color_texture: Some(hybrid.linden_leaf.clone()),
                alpha_mode: AlphaMode::Mask(0.42),
                double_sided: true,
                cull_mode: None,
                perceptual_roughness: 0.76,
                reflectance: 0.28,
                ..StandardMaterial::default()
            })
        })
        .collect();
    let horizon_plaster_variants = build_textured_swatches(
        &mut assets.standard,
        &horizon_plaster_tints,
        &hybrid.stucco,
        1.8,
    );

    let vfx_smoke_tiers = [
        add_unlit_decal(
            &mut assets.standard,
            None,
            Color::srgba(0.92, 0.94, 0.96, 0.22),
            LinearRgba::BLACK,
            AlphaMode::Blend,
        ),
        add_unlit_decal(
            &mut assets.standard,
            None,
            Color::srgba(0.92, 0.94, 0.96, 0.10),
            LinearRgba::BLACK,
            AlphaMode::Blend,
        ),
        add_unlit_decal(
            &mut assets.standard,
            None,
            Color::srgba(0.92, 0.94, 0.96, 0.03),
            LinearRgba::BLACK,
            AlphaMode::Blend,
        ),
    ];

    let palette = BerlinMaterialPalette {
        ground_asphalt: build_ground_material(
            GroundSurfaceKind::Asphalt,
            srgb_u8(180, 184, 190),
            &hybrid.asphalt,
            &mut assets.grounds,
        ),
        ground_sidewalk: build_ground_material(
            GroundSurfaceKind::Sidewalk,
            srgb_u8(216, 208, 196),
            &hybrid.cobble,
            &mut assets.grounds,
        ),
        ground_park: build_ground_material(
            GroundSurfaceKind::ParkGrass,
            srgb_u8(184, 224, 154),
            &hybrid.grass,
            &mut assets.grounds,
        ),
        courtyard_grass: build_ground_material(
            GroundSurfaceKind::ParkGrass,
            srgb_u8(196, 226, 166),
            &hybrid.grass,
            &mut assets.grounds,
        ),
        ground_apron: build_ground_material(
            GroundSurfaceKind::HorizonApron,
            srgb_u8(214, 206, 194),
            &hybrid.cobble,
            &mut assets.grounds,
        ),
        park_gravel: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(232, 222, 202),
            base_color_texture: Some(hybrid.cobble.albedo.clone()),
            normal_map_texture: Some(hybrid.cobble.normal.clone()),
            perceptual_roughness: 0.88,
            ..StandardMaterial::default()
        }),
        courtyard_curb: add_pbr(&mut assets.standard, srgb_u8(186, 178, 164), 0.82, 0.0),
        bench_wood: add_pbr(&mut assets.standard, srgb_u8(146, 94, 54), 0.72, 0.0),
        riverbed: add_pbr(&mut assets.standard, srgb_u8(16, 30, 34), 0.96, 0.0),
        embankment_wall: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(212, 146, 122),
            base_color_texture: Some(hybrid.brick.albedo.clone()),
            normal_map_texture: Some(hybrid.brick.normal.clone()),
            metallic_roughness_texture: Some(hybrid.brick.roughness.clone()),
            perceptual_roughness: 1.0,
            ..StandardMaterial::default()
        }),
        waterline_algae: add_pbr(&mut assets.standard, srgb_u8(34, 48, 38), 0.18, 0.0),
        embankment_coping: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(168, 162, 152),
            base_color_texture: Some(hybrid.cobble.albedo.clone()),
            normal_map_texture: Some(hybrid.cobble.normal.clone()),
            perceptual_roughness: 0.82,
            ..StandardMaterial::default()
        }),
        railing_iron: add_pbr(&mut assets.standard, srgb_u8(46, 50, 56), 0.48, 0.55),
        road_marking: add_pbr(&mut assets.standard, srgb_u8(150, 146, 138), 0.86, 0.0),
        tram_rail: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(42, 45, 50),
            perceptual_roughness: 0.62,
            metallic: 0.06,
            reflectance: 0.25,
            ..StandardMaterial::default()
        }),
        tram_groove: add_pbr(&mut assets.standard, srgb_u8(30, 32, 36), 0.88, 0.0),
        bridge_stone: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(216, 192, 178),
            base_color_texture: Some(hybrid.brick.albedo.clone()),
            normal_map_texture: Some(hybrid.brick.normal.clone()),
            perceptual_roughness: 0.86,
            ..StandardMaterial::default()
        }),
        player_plinth_gold: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(240, 190, 28),
            emissive: LinearRgba::rgb(0.45, 0.33, 0.03),
            emissive_exposure_weight: 0.0,
            perceptual_roughness: 0.32,
            metallic: 0.44,
            ..StandardMaterial::default()
        }),
        player_plinth_gold_active: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(248, 204, 44),
            emissive: LinearRgba::rgb(0.85, 0.64, 0.06),
            emissive_exposure_weight: 0.0,
            perceptual_roughness: 0.24,
            metallic: 0.42,
            ..StandardMaterial::default()
        }),
        player_pennant_gold: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(232, 182, 28),
            emissive: LinearRgba::rgb(0.32, 0.23, 0.02),
            emissive_exposure_weight: 0.0,
            perceptual_roughness: 0.38,
            metallic: 0.28,
            double_sided: true,
            cull_mode: None,
            ..StandardMaterial::default()
        }),
        neutral_hover_plinth: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(68.0 / 255.0, 178.0 / 255.0, 112.0 / 255.0, 0.88),
            emissive: LinearRgba::rgb(0.20, 0.68, 0.38),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 2.0,
            ..StandardMaterial::default()
        }),
        player_hover_plinth: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(242.0 / 255.0, 194.0 / 255.0, 36.0 / 255.0, 0.88),
            emissive: LinearRgba::rgb(0.88, 0.66, 0.08),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 2.0,
            ..StandardMaterial::default()
        }),
        rival_hover_plinth: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(202.0 / 255.0, 62.0 / 255.0, 52.0 / 255.0, 0.88),
            emissive: LinearRgba::rgb(0.76, 0.20, 0.16),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 2.0,
            ..StandardMaterial::default()
        }),
        district_border_charcoal: add_pbr(&mut assets.standard, srgb_u8(54, 52, 50), 0.72, 0.18),
        district_border_brass: add_pbr(&mut assets.standard, srgb_u8(194, 162, 92), 0.36, 0.68),
        beacon_gold: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(242, 188, 22),
            emissive: LinearRgba::rgb(0.82, 0.58, 0.04),
            emissive_exposure_weight: 0.0,
            perceptual_roughness: 0.26,
            metallic: 0.40,
            ..StandardMaterial::default()
        }),
        beacon_ring: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.82, 0.18, 0.94),
            base_color_texture: Some(decals.aura_ring.clone()),
            emissive: LinearRgba::rgb(1.65, 1.24, 0.14),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 3.0,
            ..StandardMaterial::default()
        }),
        aura_ring_valid: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(0.30, 0.70, 0.48, 0.66),
            base_color_texture: Some(decals.aura_ring.clone()),
            emissive: LinearRgba::rgb(0.20, 0.56, 0.34),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 3.0,
            ..StandardMaterial::default()
        }),
        aura_ring_utility: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(0.90, 0.72, 0.24, 0.64),
            base_color_texture: Some(decals.aura_ring.clone()),
            emissive: LinearRgba::rgb(0.72, 0.54, 0.12),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 3.0,
            ..StandardMaterial::default()
        }),
        aura_ring_invalid: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(0.76, 0.24, 0.20, 0.50),
            base_color_texture: Some(decals.aura_ring.clone()),
            emissive: LinearRgba::rgb(0.62, 0.16, 0.12),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 3.0,
            ..StandardMaterial::default()
        }),
        rival_banner: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(168, 28, 58),
            perceptual_roughness: 0.62,
            metallic: 0.08,
            double_sided: true,
            cull_mode: None,
            ..StandardMaterial::default()
        }),
        rival_pole: assets.standard.add(StandardMaterial {
            base_color: srgb_u8(224, 188, 102),
            perceptual_roughness: 0.34,
            metallic: 0.78,
            double_sided: true,
            cull_mode: None,
            ..StandardMaterial::default()
        }),
        lamp_bulb: assets.standard.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.86, 0.64),
            emissive: LinearRgba::rgb(0.35, 0.30, 0.22),
            emissive_exposure_weight: 0.0,
            perceptual_roughness: 0.20,
            ..StandardMaterial::default()
        }),
        contact_ao: add_unlit_decal(
            &mut assets.standard,
            Some(decals.contact_ao.clone()),
            Color::WHITE,
            LinearRgba::BLACK,
            AlphaMode::Blend,
        ),
        light_pool_warm: add_unlit_decal(
            &mut assets.standard,
            Some(decals.light_pool.clone()),
            Color::linear_rgba(0.0, 0.0, 0.0, 0.0),
            LinearRgba::BLACK,
            AlphaMode::Add,
        ),
        light_pool_club: add_unlit_decal(
            &mut assets.standard,
            Some(decals.light_pool.clone()),
            Color::linear_rgba(0.0, 0.0, 0.0, 0.0),
            LinearRgba::BLACK,
            AlphaMode::Add,
        ),
        light_pool_blue: add_unlit_decal(
            &mut assets.standard,
            Some(decals.light_pool.clone()),
            Color::linear_rgba(0.0, 0.0, 0.0, 0.0),
            LinearRgba::BLACK,
            AlphaMode::Add,
        ),
        selection_halo: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.74, 0.14, 0.78),
            emissive: LinearRgba::rgb(1.35, 1.02, 0.18),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 2.5,
            ..StandardMaterial::default()
        }),
        ghost_valid: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(0.22, 0.74, 0.48, 0.48),
            emissive: LinearRgba::rgb(0.24, 0.78, 0.46),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 3.5,
            ..StandardMaterial::default()
        }),
        ghost_invalid: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(0.84, 0.28, 0.24, 0.52),
            emissive: LinearRgba::rgb(0.82, 0.24, 0.20),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 3.5,
            ..StandardMaterial::default()
        }),
        ghost_model_valid: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(0.28, 0.82, 0.54, 0.62),
            emissive: LinearRgba::rgb(0.08, 0.26, 0.16),
            perceptual_roughness: 0.45,
            metallic: 0.05,
            alpha_mode: AlphaMode::Blend,
            ..StandardMaterial::default()
        }),
        ghost_model_invalid: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(0.90, 0.30, 0.26, 0.62),
            emissive: LinearRgba::rgb(0.30, 0.07, 0.06),
            perceptual_roughness: 0.45,
            metallic: 0.05,
            alpha_mode: AlphaMode::Blend,
            ..StandardMaterial::default()
        }),
        ghost_merge: assets.standard.add(StandardMaterial {
            base_color: Color::srgba(0.94, 0.75, 0.12, 0.62),
            emissive: LinearRgba::rgb(1.25, 0.96, 0.14),
            emissive_exposure_weight: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 4.0,
            ..StandardMaterial::default()
        }),
        vfx_dust: add_unlit_decal(
            &mut assets.standard,
            None,
            Color::srgba(0.88, 0.84, 0.76, 0.72),
            LinearRgba::BLACK,
            AlphaMode::Blend,
        ),
        vfx_gold: assets.standard.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.80, 0.24),
            emissive: LinearRgba::rgb(2.2, 1.62, 0.30),
            emissive_exposure_weight: 0.0,
            unlit: true,
            ..StandardMaterial::default()
        }),
        vfx_smoke_tiers,
        vfx_rain: add_unlit_decal(
            &mut assets.standard,
            None,
            Color::srgba(0.76, 0.84, 0.94, 0.11),
            LinearRgba::BLACK,
            AlphaMode::Blend,
        ),
        vfx_protest_ring: add_unlit_decal(
            &mut assets.standard,
            Some(decals.protest_ring.clone()),
            Color::srgba(1.0, 1.0, 1.0, 0.55),
            LinearRgba::rgb(0.45, 0.14, 0.06),
            AlphaMode::Blend,
        ),
        barge_wake: add_unlit_decal(
            &mut assets.standard,
            Some(decals.barge_wake.clone()),
            Color::WHITE,
            LinearRgba::BLACK,
            AlphaMode::Blend,
        ),
        coat_variants,
        foliage_card_variants,
        foliage_variants,
        horizon_plaster_variants,
        horizon_roof_variants,
        neutral_roof_clay,
        neutral_roof_slate,
        neutral_roof_tar,
        neutral_window,
        facade_slots,
        window_dark,
        window_lit,
        window_neutral_lit,
        window_club,
        window_crown,
        standard_slots,
        spree_water,
        hybrid,
        decals,
        unit_quad,
    };

    let catalog = ForgeMeshCatalog::build_all(&mut assets.meshes);
    tracing::info!(
        submeshes = catalog.total_submeshes(),
        "initialized hybrid 512x512 BerlinMaterialPalette and 37-asset ForgeMeshCatalog"
    );
    commands.insert_resource(palette);
    commands.insert_resource(catalog);
}
