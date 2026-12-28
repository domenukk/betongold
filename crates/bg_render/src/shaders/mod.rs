//! `wgsl-tmpl` shader registry and `Bevy` `0.20.1` `ExtendedMaterial` wrappers for `BETONGOLD`.
//!
//! All three shaders (`spree_water`, `berlin_facade`, `berlin_ground`) are 100% WebGL2-safe:
//! a single 16-byte-aligned uniform buffer at `@group(3) @binding(100)`, zero extra textures or
//! samplers, zero storage buffers, zero compute stages, zero `discard` branches, and zero
//! non-uniform `textureSample` calls.

use bevy::{
    asset::{Asset, Assets, Handle, uuid_handle},
    pbr::{ExtendedMaterial, MaterialExtension, StandardMaterial},
    prelude::Vec4,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::{Shader, ShaderRef},
};
use wgsl_tmpl::{TargetDialect, Template};

use crate::config::{RenderBackend, RenderError};

/// Raw `wgsl-tmpl` template source for the Berlin Spree river shader.
pub const SPREE_WATER_TEMPLATE_SRC: &str =
    include_str!("../../../../shaders/spree_water.tmpl.wgsl");

/// Raw `wgsl-tmpl` template source for the Berlin plaster/brick facade extension shader.
pub const BERLIN_FACADE_TEMPLATE_SRC: &str =
    include_str!("../../../../shaders/berlin_facade.tmpl.wgsl");

/// Raw `wgsl-tmpl` template source for the Berlin ground/road/sidewalk/apron extension shader.
pub const BERLIN_GROUND_TEMPLATE_SRC: &str =
    include_str!("../../../../shaders/berlin_ground.tmpl.wgsl");

/// Raw `wgsl-tmpl` template source for the 3D Interior Parallax Mapping window extension shader.
pub const BERLIN_WINDOW_TEMPLATE_SRC: &str =
    include_str!("../../../../shaders/berlin_window.tmpl.wgsl");

/// Stable embedded handle for the expanded `spree_water` shader.
pub const SPREE_WATER_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("be70901d-0001-4000-8000-000000000001");

/// Stable embedded handle for the expanded `berlin_facade` shader.
pub const BERLIN_FACADE_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("be70901d-0002-4000-8000-000000000002");

/// Stable embedded handle for the expanded `berlin_ground` shader.
pub const BERLIN_GROUND_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("be70901d-0003-4000-8000-000000000003");

/// Stable embedded handle for the expanded `berlin_window` shader.
pub const BERLIN_WINDOW_SHADER_HANDLE: Handle<Shader> =
    uuid_handle!("be70901d-0004-4000-8000-000000000004");

/// Compile-time invariant ensuring Bevy's material bind group matches `@group(3)` in all shaders.
const _: () = assert!(bevy::pbr::MATERIAL_BIND_GROUP_INDEX == 3);

/// Discrete quality tier passed into each `wgsl-tmpl` shader's `QUALITY_TIER` parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShaderQualityTier {
    /// Compact shader path for `WebGL2` fallback (2-wave water, 1-octave grain).
    Low,
    /// Balanced default path for `WebGPU` and native `software_lavapipe` (3-wave water, caustics).
    #[default]
    Balanced,
    /// High-detail path (4-wave water shimmer, full procedural micro-detail).
    High,
}

impl ShaderQualityTier {
    /// Returns the numeric `QUALITY_TIER` parameter value expected by `shaders/*.tmpl.wgsl`.
    #[must_use]
    pub const fn as_u32(self) -> u32 {
        match self {
            Self::Low => 0,
            Self::Balanced => 1,
            Self::High => 2,
        }
    }

    /// Selects the recommended [`ShaderQualityTier`] for a given [`RenderBackend`].
    #[must_use]
    pub const fn for_backend(backend: RenderBackend) -> Self {
        match backend {
            RenderBackend::WebGl2 => Self::Low,
            RenderBackend::WebGpu | RenderBackend::NativeVulkanLavapipe => Self::Balanced,
        }
    }
}

/// Expands a single `wgsl-tmpl` shader source for the requested `QUALITY_TIER` and target mode.
///
/// When `bevy_pbr` is `true`, lowers using [`TargetDialect::Wesl`] so Bevy `0.20.1` resolves
/// `import bevy_pbr::...` bindings. When `false`, emits pure standalone WGSL suitable for strict
/// `naga::front::wgsl` parsing and validation.
///
/// # Errors
/// Returns [`RenderError::ShaderExpansion`] if `wgsl-tmpl` rejects the template or parameters.
pub fn expand_shader_template(
    source: &'static str,
    shader_name: &'static str,
    tier: ShaderQualityTier,
    bevy_pbr: bool,
) -> Result<String, RenderError> {
    let dialect = if bevy_pbr {
        TargetDialect::Wesl
    } else {
        TargetDialect::WebGpu
    };
    let expanded = Template::new(source)
        .define_u32("QUALITY_TIER", tier.as_u32())
        .define_bool("BEVY_PBR", bevy_pbr)
        .expand_for(dialect)
        .map_err(|err| RenderError::ShaderExpansion {
            shader: shader_name,
            message: err.to_string(),
        })?;
    Ok(expanded.into_string())
}

/// Expands and inserts all three custom `BETONGOLD` shaders into Bevy's `Assets<Shader>`.
pub fn register_betongold_shaders(shaders: &mut Assets<Shader>, tier: ShaderQualityTier) {
    let specs = [
        ShaderRegistrationSpec {
            name: "spree_water",
            source: SPREE_WATER_TEMPLATE_SRC,
            handle: SPREE_WATER_SHADER_HANDLE,
            virtual_path: "bg_render/spree_water.wesl",
        },
        ShaderRegistrationSpec {
            name: "berlin_facade",
            source: BERLIN_FACADE_TEMPLATE_SRC,
            handle: BERLIN_FACADE_SHADER_HANDLE,
            virtual_path: "bg_render/berlin_facade.wesl",
        },
        ShaderRegistrationSpec {
            name: "berlin_ground",
            source: BERLIN_GROUND_TEMPLATE_SRC,
            handle: BERLIN_GROUND_SHADER_HANDLE,
            virtual_path: "bg_render/berlin_ground.wesl",
        },
        ShaderRegistrationSpec {
            name: "berlin_window",
            source: BERLIN_WINDOW_TEMPLATE_SRC,
            handle: BERLIN_WINDOW_SHADER_HANDLE,
            virtual_path: "bg_render/berlin_window.wesl",
        },
    ];

    for spec in specs {
        match expand_shader_template(spec.source, spec.name, tier, true) {
            Ok(wesl_src) => {
                let asset = Shader::from_wesl(wesl_src, spec.virtual_path);
                if let Err(err) = shaders.insert(&spec.handle, asset) {
                    tracing::error!(
                        shader = spec.name,
                        error = %err,
                        "failed to insert expanded shader asset"
                    );
                }
            }
            Err(err) => {
                tracing::error!(
                    shader = spec.name,
                    error = %err,
                    "failed to expand wgsl-tmpl shader template"
                );
            }
        }
    }
}

struct ShaderRegistrationSpec {
    name: &'static str,
    source: &'static str,
    handle: Handle<Shader>,
    virtual_path: &'static str,
}

/// 16-byte-aligned uniform block (`112` bytes = `7 × Vec4`) for [`SpreeWaterExtension`].
#[derive(Debug, Clone, Copy, PartialEq, ShaderType)]
pub struct SpreeWaterUniforms {
    /// `rgb`: deep olive-emerald linear tint, `w`: elapsed time (`s`).
    pub deep_color_time: Vec4,
    /// `rgb`: shallow warm-teal linear tint, `w`: shoreline foam intensity `[0, 1.5]`.
    pub shallow_color_foam: Vec4,
    /// `rgb`: reflected sky horizon linear tint, `w`: Fresnel reflection strength `[0, 1.6]`.
    pub sky_horizon_fresnel: Vec4,
    /// `rgb`: reflected sky zenith linear tint, `w`: rain ripple intensity `[0, 1]`.
    pub sky_zenith_rain: Vec4,
    /// `xyz`: normalized direction toward sun/moon, `w`: specular glint strength.
    pub sun_dir_glint: Vec4,
    /// `rgb`: sun/moon glint linear color, `w`: ambient reflection gain.
    pub sun_color_gain: Vec4,
    /// `rgb`: warm amber night/rain bridge & lamp reflection tint, `w`: shimmer ribbon strength `[0, 1.8]`.
    pub lamp_refl_color_gain: Vec4,
}

impl Default for SpreeWaterUniforms {
    fn default() -> Self {
        Self {
            deep_color_time: Vec4::new(0.028, 0.072, 0.062, 0.0),
            shallow_color_foam: Vec4::new(0.068, 0.132, 0.108, 0.72),
            sky_horizon_fresnel: Vec4::new(0.56, 0.66, 0.74, 0.78),
            sky_zenith_rain: Vec4::new(0.24, 0.42, 0.64, 0.0),
            sun_dir_glint: Vec4::new(0.48, 0.72, 0.50, 0.72),
            sun_color_gain: Vec4::new(1.0, 0.94, 0.80, 0.46),
            lamp_refl_color_gain: Vec4::new(1.0, 0.64, 0.22, 0.0),
        }
    }
}

/// Zero-extra-sampler [`MaterialExtension`] driving the Berlin Spree river shader.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct SpreeWaterExtension {
    /// Water uniform block at `@group(3) @binding(100)`.
    #[uniform(100)]
    pub uniforms: SpreeWaterUniforms,
}

impl MaterialExtension for SpreeWaterExtension {
    fn fragment_shader() -> ShaderRef {
        SPREE_WATER_SHADER_HANDLE.into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn enable_oit() -> bool {
        false
    }
}

/// Composite PBR material for the Berlin Spree river surface.
pub type SpreeWaterMaterial = ExtendedMaterial<StandardMaterial, SpreeWaterExtension>;

/// 16-byte-aligned uniform block (`80` bytes = `5 × Vec4`) for [`BerlinFacadeExtension`].
#[derive(Debug, Clone, Copy, PartialEq, ShaderType)]
pub struct BerlinFacadeUniforms {
    /// `x`: grime `[0, 1]`, `y`: vertical AO strength, `z`: AO reach height (`m`), `w`: wetness `[0, 1]`.
    pub weather_grime_ao: Vec4,
    /// `x`: plaster micro-grain, `y`: hemisphere tint strength, `z`: streak gain, `w`: extra darken `[0, 0.45]`.
    pub grain_tint_params: Vec4,
    /// `rgb`: warm sunlit key bounce tint, `w`: roughness floor override.
    pub warm_fill_color: Vec4,
    /// `rgb`: cool sky shadow bounce tint, `w`: selection highlight glow `[0, 1]`.
    pub cool_fill_color: Vec4,
    /// `x`: desaturate `[0, 1]` (`0.88` on neutral maquettes), `y`: saturation boost `[0.5, 1.5]`, `z/w`: reserved.
    pub style_params: Vec4,
}

impl Default for BerlinFacadeUniforms {
    fn default() -> Self {
        Self {
            weather_grime_ao: Vec4::new(0.08, 0.34, 2.3, 0.0),
            grain_tint_params: Vec4::new(0.11, 0.16, 0.72, 0.0),
            warm_fill_color: Vec4::new(1.06, 1.01, 0.94, 0.24),
            cool_fill_color: Vec4::new(0.90, 0.95, 1.04, 0.0),
            style_params: Vec4::new(0.0, 1.0, 0.0, 0.0),
        }
    }
}

/// Zero-extra-sampler [`MaterialExtension`] driving tactile Berlin plaster/brick facades.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct BerlinFacadeExtension {
    /// Facade uniform block at `@group(3) @binding(100)`.
    #[uniform(100)]
    pub uniforms: BerlinFacadeUniforms,
}

impl MaterialExtension for BerlinFacadeExtension {
    fn fragment_shader() -> ShaderRef {
        BERLIN_FACADE_SHADER_HANDLE.into()
    }

    fn enable_prepass() -> bool {
        true
    }

    fn enable_oit() -> bool {
        false
    }
}

/// Composite PBR material for weathered, AO-grounded Berlin plaster/brick/concrete facades.
pub type BerlinFacadeMaterial = ExtendedMaterial<StandardMaterial, BerlinFacadeExtension>;

/// Ground surface kind tag packed into [`BerlinGroundUniforms::weather_params`]` .z`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroundSurfaceKind {
    /// Medium-charcoal Berlin asphalt road with damp sheen and puddles.
    Asphalt,
    /// Pale warm granite sidewalk / plaza cobblestone with flagstone micro-relief.
    Sidewalk,
    /// Soft mowed architectural-maquette park turf.
    ParkGrass,
    /// Distant outer horizon ring apron with gentle urban block breakup and fog fade.
    HorizonApron,
}

impl GroundSurfaceKind {
    /// Encodes the surface tag scalar expected by `berlin_ground.tmpl.wgsl`.
    #[must_use]
    pub const fn as_flag(self) -> f32 {
        match self {
            Self::Asphalt => 0.0,
            Self::Sidewalk => 1.0,
            Self::ParkGrass => 2.0,
            Self::HorizonApron => 3.0,
        }
    }
}

/// 16-byte-aligned uniform block (`80` bytes = `5 × Vec4`) for [`BerlinGroundExtension`].
#[derive(Debug, Clone, Copy, PartialEq, ShaderType)]
pub struct BerlinGroundUniforms {
    /// `x`: wetness `[0, 1]`, `y`: puddle coverage `[0, 1]`, `z`: surface kind flag, `w`: time (`s`).
    pub weather_params: Vec4,
    /// `x`: micro-variation strength, `y`: curb edge darkening, `z`: tile size (`m`), `w`: map extent (`m`).
    pub detail_params: Vec4,
    /// `rgb`: global heatmap tint, `w`: heatmap tint blend `[0, 0.45]`.
    pub heatmap_tint: Vec4,
    /// `rgb`: reflected sky tint inside wet puddles, `w`: puddle sheen gain.
    pub puddle_sky_color: Vec4,
    /// `rgb`: horizon atmosphere fade color, `w`: distance fade start (`m`).
    pub fog_fade_color: Vec4,
}

impl BerlinGroundUniforms {
    /// Constructs calibrated defaults for a given [`GroundSurfaceKind`].
    #[must_use]
    pub const fn for_kind(kind: GroundSurfaceKind) -> Self {
        let (micro, curb) = match kind {
            GroundSurfaceKind::Asphalt => (0.14, 0.16),
            GroundSurfaceKind::Sidewalk => (0.18, 0.14),
            GroundSurfaceKind::ParkGrass => (0.16, 0.0),
            GroundSurfaceKind::HorizonApron => (0.18, 0.0),
        };
        Self {
            weather_params: Vec4::new(0.0, 0.0, kind.as_flag(), 0.0),
            detail_params: Vec4::new(micro, curb, bg_kernel::TILE_SIZE_M, bg_kernel::WORLD_SIZE_M),
            heatmap_tint: Vec4::ZERO,
            puddle_sky_color: Vec4::new(0.28, 0.36, 0.48, 0.0),
            fog_fade_color: Vec4::new(0.56, 0.65, 0.72, 108.0),
        }
    }
}

impl Default for BerlinGroundUniforms {
    fn default() -> Self {
        Self::for_kind(GroundSurfaceKind::Asphalt)
    }
}

/// Zero-extra-sampler [`MaterialExtension`] driving Berlin terrain, roads, sidewalks, and apron.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct BerlinGroundExtension {
    /// Ground uniform block at `@group(3) @binding(100)`.
    #[uniform(100)]
    pub uniforms: BerlinGroundUniforms,
}

impl MaterialExtension for BerlinGroundExtension {
    fn fragment_shader() -> ShaderRef {
        BERLIN_GROUND_SHADER_HANDLE.into()
    }

    fn enable_prepass() -> bool {
        true
    }

    fn enable_oit() -> bool {
        false
    }
}

/// Composite PBR material for Berlin roads, sidewalks, parks, and outer horizon terrain.
pub type BerlinGroundMaterial = ExtendedMaterial<StandardMaterial, BerlinGroundExtension>;

/// 16-byte-aligned uniform block (`96` bytes = `6 × Vec4`) for [`BerlinWindowExtension`].
#[derive(Debug, Clone, Copy, PartialEq, ShaderType)]
pub struct BerlinWindowUniforms {
    /// `x`: base lit flag `[0, 1]`, `y`: night factor `[0, 1]`, `z`: kind (`0=dark, 1=lit, 2=club, 3=crown`), `w`: time (`s`).
    pub lit_params: Vec4,
    /// `rgb`: warm honey-amber interior lamp post-exposure linear RGB, `w`: room depth ratio.
    pub warm_lamp_color: Vec4,
    /// `rgb`: reflected horizon sky linear tint, `w`: Fresnel strength.
    pub sky_horizon_color: Vec4,
    /// `rgb`: reflected zenith sky linear tint, `w`: sun glint strength.
    pub sky_zenith_color: Vec4,
    /// `xyz`: unit sun/moon direction, `w`: rain factor `[0, 1]`.
    pub sun_dir_rain: Vec4,
    /// `rgb`: club magenta-amber interior tint, `w`: TV-blue room fraction `[0, 0.35]`.
    pub club_tint_tv: Vec4,
}

impl Default for BerlinWindowUniforms {
    fn default() -> Self {
        Self {
            lit_params: Vec4::new(0.0, 0.0, 0.0, 0.0),
            warm_lamp_color: Vec4::new(4.2, 2.3, 0.78, 0.92),
            sky_horizon_color: Vec4::new(0.64, 0.74, 0.84, 0.92),
            sky_zenith_color: Vec4::new(0.28, 0.48, 0.76, 1.05),
            sun_dir_rain: Vec4::new(0.48, 0.74, 0.46, 0.0),
            club_tint_tv: Vec4::new(3.8, 0.95, 2.1, 0.16),
        }
    }
}

/// Zero-extra-sampler [`MaterialExtension`] driving 3D interior parallax mapping on windows.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct BerlinWindowExtension {
    /// Window uniform block at `@group(3) @binding(100)`.
    #[uniform(100)]
    pub uniforms: BerlinWindowUniforms,
}

impl MaterialExtension for BerlinWindowExtension {
    fn fragment_shader() -> ShaderRef {
        BERLIN_WINDOW_SHADER_HANDLE.into()
    }

    fn enable_prepass() -> bool {
        true
    }

    fn enable_oit() -> bool {
        false
    }
}

/// Composite PBR material for 3D interior parallax Berlin windows.
pub type BerlinWindowMaterial = ExtendedMaterial<StandardMaterial, BerlinWindowExtension>;

#[cfg(test)]
mod tests {
    use bevy::render::render_resource::encase;
    use naga::{
        front::wgsl,
        valid::{Capabilities, ValidationFlags, Validator},
    };

    use super::*;

    struct ShaderCase {
        name: &'static str,
        src: &'static str,
    }

    const ALL_SHADERS: [ShaderCase; 4] = [
        ShaderCase {
            name: "spree_water",
            src: SPREE_WATER_TEMPLATE_SRC,
        },
        ShaderCase {
            name: "berlin_facade",
            src: BERLIN_FACADE_TEMPLATE_SRC,
        },
        ShaderCase {
            name: "berlin_ground",
            src: BERLIN_GROUND_TEMPLATE_SRC,
        },
        ShaderCase {
            name: "berlin_window",
            src: BERLIN_WINDOW_TEMPLATE_SRC,
        },
    ];

    const ALL_TIERS: [ShaderQualityTier; 3] = [
        ShaderQualityTier::Low,
        ShaderQualityTier::Balanced,
        ShaderQualityTier::High,
    ];

    #[test]
    fn all_standalone_shader_tiers_validate_strictly_with_naga() {
        for case in ALL_SHADERS {
            for tier in ALL_TIERS {
                let wgsl_src = expand_shader_template(case.src, case.name, tier, false)
                    .unwrap_or_else(|err| {
                        panic!(
                            "{} tier {:?} standalone expansion failed: {err}",
                            case.name, tier
                        )
                    });
                assert!(
                    !wgsl_src.contains("//!"),
                    "{} tier {:?} left unresolved wgsl-tmpl directive",
                    case.name,
                    tier
                );
                let module = wgsl::parse_str(&wgsl_src).unwrap_or_else(|err| {
                    panic!(
                        "{} tier {:?} naga parse failed:\n{}",
                        case.name,
                        tier,
                        err.emit_to_string(&wgsl_src)
                    )
                });
                let mut validator = Validator::new(ValidationFlags::all(), Capabilities::default());
                let info = validator.validate(&module).unwrap_or_else(|err| {
                    panic!(
                        "{} tier {:?} naga validation failed:\n{}",
                        case.name,
                        tier,
                        err.emit_to_string(&wgsl_src)
                    )
                });
                assert_eq!(module.entry_points.len(), 1);
                assert_eq!(module.entry_points[0].name, "fragment");
                let allowed_req = naga::valid::UniformityRequirements::DERIVATIVE
                    | naga::valid::UniformityRequirements::IMPLICIT_LEVEL;
                assert!(
                    info.get_entry_point(0)
                        .uniformity
                        .requirements
                        .difference(allowed_req)
                        .is_empty(),
                    "{} tier {:?} has unexpected uniformity requirement: {:?}",
                    case.name,
                    tier,
                    info.get_entry_point(0).uniformity.requirements
                );
                let uniform_count = module
                    .global_variables
                    .iter()
                    .filter(|(_, gv)| gv.space == naga::AddressSpace::Uniform)
                    .count();
                let storage_count = module
                    .global_variables
                    .iter()
                    .filter(|(_, gv)| matches!(gv.space, naga::AddressSpace::Storage { .. }))
                    .count();
                assert_eq!(
                    uniform_count, 1,
                    "{} must bind exactly 1 uniform buffer",
                    case.name
                );
                assert_eq!(
                    storage_count, 0,
                    "{} must use zero storage buffers",
                    case.name
                );
            }
        }
    }

    #[test]
    fn all_bevy_pbr_shader_tiers_expand_cleanly_to_wesl() {
        for case in ALL_SHADERS {
            for tier in ALL_TIERS {
                let wesl_src = expand_shader_template(case.src, case.name, tier, true)
                    .unwrap_or_else(|err| {
                        panic!("{} tier {:?} wesl expansion failed: {err}", case.name, tier)
                    });
                assert!(!wesl_src.contains("//!"));
                assert!(wesl_src.contains("import bevy_pbr::render::"));
                assert!(wesl_src.contains("@fragment"));
                assert!(wesl_src.contains("@group(3) @binding(100)"));
            }
        }
    }

    #[test]
    fn uniform_buffer_byte_layouts_are_16_byte_aligned() {
        let mut water_buf = encase::UniformBuffer::new(Vec::<u8>::new());
        water_buf
            .write(&SpreeWaterUniforms::default())
            .expect("water uniforms write");
        assert_eq!(water_buf.as_ref().len(), 112);

        let mut facade_buf = encase::UniformBuffer::new(Vec::<u8>::new());
        facade_buf
            .write(&BerlinFacadeUniforms::default())
            .expect("facade uniforms write");
        assert_eq!(facade_buf.as_ref().len(), 80);

        let mut ground_buf = encase::UniformBuffer::new(Vec::<u8>::new());
        ground_buf
            .write(&BerlinGroundUniforms::default())
            .expect("ground uniforms write");
        assert_eq!(ground_buf.as_ref().len(), 80);

        let mut window_buf = encase::UniformBuffer::new(Vec::<u8>::new());
        window_buf
            .write(&BerlinWindowUniforms::default())
            .expect("window uniforms write");
        assert_eq!(window_buf.as_ref().len(), 96);
    }
}
