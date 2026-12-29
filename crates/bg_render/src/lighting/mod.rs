//! Four Berlin architectural diorama lighting moods (`Midday`, `Golden`, `Night`, `Rain`),
//! directional PCF shadows, cool-fill ambient (zero crushed `#000000`), `ClearColor`,
//! `DistanceFog`, `Exposure`, `Bloom`, sky dome, and budgeted local `PointLight` pools.

pub mod ibl;
pub mod presets;

use bevy::{
    camera::Exposure,
    ecs::system::SystemParam,
    image::Image,
    light::{
        CascadeShadowConfigBuilder, DirectionalLight, DirectionalLightShadowMap,
        EnvironmentMapLight, GlobalAmbientLight, NotShadowCaster, ShadowFilteringMethod,
    },
    pbr::{DistanceFog, FogFalloff},
    post_process::bloom::Bloom,
    prelude::*,
    render::view::{ColorGrading, NoIndirectDrawing},
};
use bg_kernel::{LightingMood, WORLD_SIZE_M};

pub use ibl::{BerlinIblLibrary, BerlinIblPair};
pub use presets::{MoodLightingPreset, build_sky_dome_mesh};

use crate::{
    camera::DioramaMainCamera,
    config::{BetongoldRenderConfig, RenderBackend},
};

/// World center of the `16×16` playable Berlin district (`(32, 0, 32)` m).
const DISTRICT_CENTER: Vec3 = Vec3::new(WORLD_SIZE_M * 0.5, 0.0, WORLD_SIZE_M * 0.5);

/// Distance (`m`) from district center at which directional lights are positioned before `looking_at`.
const SUN_ORBIT_DISTANCE_M: f32 = 95.0;

/// Marker component for the primary shadow-casting directional sun/moon key light.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct SunKeyLight;

/// Marker component for the secondary cool sky-fill directional light (non-WebGL2 only).
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct SkyFillLight;

/// Marker component for the tertiary warm architectural bounce light (non-WebGL2 only).
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct WarmBounceLight;

/// Marker component for the inverted-gradient exterior Berlin sky dome.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct BerlinSkyDome;

/// Marker component for local warm/beacon `PointLight` pools (streetlamps, Spätis, Klangwerk-Club,
/// Rathaus plaza, Spree-Brücke arches, and police vans).
#[derive(Component, Debug, Clone, Copy)]
pub struct LocalMoodLight {
    /// Peak luminous flux (`lumens`) when the active mood scale is `1.0`.
    pub base_intensity_lm: f32,
    /// When `true`, flashes crisp cobalt-blue like a Berlin police patrol beacon.
    pub is_beacon: bool,
    /// When `true`, pulses gently magenta-amber for `KlangwerkClub`.
    pub is_club: bool,
    /// Per-light phase offset (`rad`).
    pub phase_rad: f32,
}

/// Runtime lighting state tracking the last applied [`LightingMood`] and sky dome mesh handle.
#[derive(Resource, Debug)]
pub struct LightingRuntimeState {
    /// Currently applied [`LightingMood`].
    pub applied_mood: Option<LightingMood>,
    /// Active [`MoodLightingPreset`].
    pub preset: MoodLightingPreset,
    /// Sky dome mesh handle regenerated on mood change.
    pub sky_dome_mesh: Option<Handle<Mesh>>,
    /// Immutable pre-baked studio HDR IBL cubemap pairs for all 4 lighting moods.
    pub ibl: Option<BerlinIblLibrary>,
}

impl Default for LightingRuntimeState {
    fn default() -> Self {
        Self {
            applied_mood: None,
            preset: MoodLightingPreset::midday(false),
            sky_dome_mesh: None,
            ibl: None,
        }
    }
}

/// Returns the calibrated [`MoodLightingPreset`] for `mood` and backend capability.
#[must_use]
pub fn preset_for_mood(mood: LightingMood, backend: RenderBackend) -> MoodLightingPreset {
    let is_webgl2 = backend == RenderBackend::WebGl2;
    match mood {
        LightingMood::Midday => MoodLightingPreset::midday(is_webgl2),
        LightingMood::Golden => MoodLightingPreset::golden(is_webgl2),
        LightingMood::Night => MoodLightingPreset::night(is_webgl2),
        LightingMood::Rain => MoodLightingPreset::rain(is_webgl2),
    }
}

/// Startup system spawning directional lights, shadow cascade bounds, `GlobalAmbientLight`,
/// `ClearColor`, and the gradient Berlin sky dome.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
pub fn setup_lighting_system(
    mut commands: Commands<'_, '_>,
    config: Res<'_, BetongoldRenderConfig>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<StandardMaterial>>,
    mut images: ResMut<'_, Assets<Image>>,
    mut state: ResMut<'_, LightingRuntimeState>,
) {
    let preset = preset_for_mood(LightingMood::Midday, config.backend);
    commands.insert_resource(DirectionalLightShadowMap {
        size: config.shadow_map_size.clamp(1024, 4096),
    });
    commands.insert_resource(GlobalAmbientLight {
        color: preset.ambient_color,
        brightness: preset.ambient_brightness,
        affects_lightmapped_meshes: true,
    });
    commands.insert_resource(ClearColor(preset.clear_color));

    let cascades = match config.backend {
        RenderBackend::WebGl2 => CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 1.5,
            maximum_distance: 145.0,
            ..CascadeShadowConfigBuilder::default()
        }
        .build(),
        RenderBackend::WebGpu => CascadeShadowConfigBuilder {
            num_cascades: 3,
            minimum_distance: 1.5,
            first_cascade_far_bound: 32.0,
            maximum_distance: 200.0,
            overlap_proportion: 0.25,
        }
        .build(),
        RenderBackend::NativeVulkanLavapipe => CascadeShadowConfigBuilder {
            num_cascades: 4,
            minimum_distance: 1.5,
            first_cascade_far_bound: 28.0,
            maximum_distance: 220.0,
            overlap_proportion: 0.30,
        }
        .build(),
    };

    // Hardware2x2 + 4096 shadow maps + tighter 28 m near cascade eliminates blocky close-up shadow texels.
    let shadow_filter = ShadowFilteringMethod::Hardware2x2;

    commands.spawn((
        SunKeyLight,
        DirectionalLight {
            color: preset.sun_color,
            illuminance: preset.sun_illuminance,
            shadow_maps_enabled: config.enable_shadows,
            shadow_depth_bias: 0.055,
            shadow_normal_bias: 1.25,
            ..DirectionalLight::default()
        },
        cascades,
        shadow_filter,
        Transform::from_translation(DISTRICT_CENTER + preset.sun_dir * SUN_ORBIT_DISTANCE_M)
            .looking_at(DISTRICT_CENTER, Vec3::Y),
    ));

    // WebGL2 supports strictly 1 DirectionalLight in Bevy 0.20.1; add cool sky fill & warm bounce on WebGPU/Vulkan.
    if config.backend != RenderBackend::WebGl2 {
        commands.spawn((
            SkyFillLight,
            DirectionalLight {
                color: preset.fill_color,
                illuminance: preset.fill_illuminance,
                shadow_maps_enabled: false,
                ..DirectionalLight::default()
            },
            Transform::from_translation(DISTRICT_CENTER + Vec3::new(-48.0, 56.0, -52.0))
                .looking_at(DISTRICT_CENTER, Vec3::Y),
        ));
        commands.spawn((
            WarmBounceLight,
            DirectionalLight {
                color: preset.bounce_color,
                illuminance: preset.bounce_illuminance,
                shadow_maps_enabled: false,
                ..DirectionalLight::default()
            },
            Transform::from_translation(DISTRICT_CENTER + Vec3::new(-36.0, 18.0, 58.0))
                .looking_at(DISTRICT_CENTER, Vec3::Y),
        ));
    }

    let sky_mesh = meshes.add(build_sky_dome_mesh(340.0, &preset));
    let sky_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        cull_mode: None,
        fog_enabled: false,
        ..StandardMaterial::default()
    });
    let mut sky_cmd = commands.spawn((
        BerlinSkyDome,
        Mesh3d(sky_mesh.clone()),
        MeshMaterial3d(sky_mat),
        Transform::from_xyz(DISTRICT_CENTER.x, -4.0, DISTRICT_CENTER.z),
        NotShadowCaster,
    ));
    if config.backend == RenderBackend::WebGl2 {
        sky_cmd.insert(NoIndirectDrawing);
    }

    state.preset = preset;
    state.sky_dome_mesh = Some(sky_mesh);
    state.ibl = Some(BerlinIblLibrary::build(&mut images));
    state.applied_mood = Some(LightingMood::Midday);
}

type SkyFillQueryFilter = (
    With<SkyFillLight>,
    Without<SunKeyLight>,
    Without<WarmBounceLight>,
);

type WarmBounceQueryFilter = (
    With<WarmBounceLight>,
    Without<SunKeyLight>,
    Without<SkyFillLight>,
);

type MainCameraLightingItem = (
    &'static mut Exposure,
    &'static mut DistanceFog,
    &'static mut Camera,
    Option<&'static mut Bloom>,
    Option<&'static mut ColorGrading>,
    Option<&'static mut EnvironmentMapLight>,
);

/// Bundled lighting queries for [`sync_lighting_for_mood`] (`<= 7` system arguments).
#[derive(SystemParam)]
pub struct LightingQueries<'w, 's> {
    /// Primary directional sun/moon key light.
    pub sun:
        Query<'w, 's, (&'static mut DirectionalLight, &'static mut Transform), With<SunKeyLight>>,
    /// Secondary cool sky-fill directional light.
    pub fill: Query<'w, 's, &'static mut DirectionalLight, SkyFillQueryFilter>,
    /// Tertiary warm architectural bounce directional light.
    pub bounce: Query<'w, 's, &'static mut DirectionalLight, WarmBounceQueryFilter>,
    /// Main diorama camera exposure, fog, clear color, grading, and optional bloom.
    pub camera: Query<'w, 's, MainCameraLightingItem, With<DioramaMainCamera>>,
    /// Dynamic local `PointLight` pools.
    pub local_lights: Query<'w, 's, (&'static mut PointLight, &'static LocalMoodLight)>,
}

impl core::fmt::Debug for LightingQueries<'_, '_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LightingQueries").finish_non_exhaustive()
    }
}

/// Bundled global lighting resources updated when `LightingMood` changes.
#[derive(SystemParam)]
pub struct LightingGlobals<'w> {
    /// Active render configuration.
    pub config: Res<'w, BetongoldRenderConfig>,
    /// Runtime lighting state.
    pub state: ResMut<'w, LightingRuntimeState>,
    /// Global hemisphere ambient light.
    pub ambient: ResMut<'w, GlobalAmbientLight>,
    /// Global clear color.
    pub clear: ResMut<'w, ClearColor>,
    /// Mesh asset storage (for updating sky dome gradient on mood change).
    pub meshes: ResMut<'w, Assets<Mesh>>,
}

impl core::fmt::Debug for LightingGlobals<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("LightingGlobals").finish_non_exhaustive()
    }
}

/// Applies `mood` immediately whenever it changes and animates dynamic local `PointLight`s.
pub fn sync_lighting_for_mood(
    mood: LightingMood,
    time_secs: f32,
    globals: &mut LightingGlobals<'_>,
    queries: &mut LightingQueries<'_, '_>,
) {
    if globals.state.applied_mood != Some(mood) {
        let preset = preset_for_mood(mood, globals.config.backend);
        globals.state.preset = preset;
        globals.state.applied_mood = Some(mood);

        globals.ambient.color = preset.ambient_color;
        globals.ambient.brightness = preset.ambient_brightness;
        globals.clear.0 = preset.clear_color;

        if let Ok((mut light, mut tf)) = queries.sun.single_mut() {
            light.color = preset.sun_color;
            light.illuminance = preset.sun_illuminance;
            *tf = Transform::from_translation(
                DISTRICT_CENTER + preset.sun_dir * SUN_ORBIT_DISTANCE_M,
            )
            .looking_at(DISTRICT_CENTER, Vec3::Y);
        }
        if let Ok(mut fill) = queries.fill.single_mut() {
            fill.color = preset.fill_color;
            fill.illuminance = preset.fill_illuminance;
        }
        if let Ok(mut bounce) = queries.bounce.single_mut() {
            bounce.color = preset.bounce_color;
            bounce.illuminance = preset.bounce_illuminance;
        }
        if let Ok((mut exposure, mut fog, mut cam, bloom, grading, env_light)) =
            queries.camera.single_mut()
        {
            exposure.ev100 = preset.exposure_ev100;
            fog.color = preset.fog_color;
            fog.falloff = FogFalloff::Linear {
                start: preset.fog_start_m,
                end: preset.fog_end_m,
            };
            cam.clear_color = ClearColorConfig::Custom(preset.clear_color);
            if let Some(mut b) = bloom {
                b.intensity = preset.bloom_intensity;
            }
            if let Some(mut g) = grading {
                g.shadows.lift = 0.0;
            }
            if let Some(mut env) = env_light
                && let Some(ibl) = &globals.state.ibl
            {
                let pair = ibl.for_mood(mood);
                env.diffuse_map = pair.diffuse_map.clone();
                env.specular_map = pair.specular_map.clone();
                env.intensity = pair.intensity;
            }
        }
        if let Some(handle) = &globals.state.sky_dome_mesh
            && let Some(mut mesh_asset) = globals.meshes.get_mut(handle)
        {
            *mesh_asset = build_sky_dome_mesh(340.0, &preset);
        }
    }

    let lamp_scale = globals.state.preset.local_lamp_scale;
    let beacon_scale = globals.state.preset.beacon_light_scale;
    for (mut point, meta) in &mut queries.local_lights {
        if meta.is_beacon {
            let flash = if (time_secs * 9.0 + meta.phase_rad).sin() >= 0.0 {
                1.0_f32
            } else {
                0.08_f32
            };
            point.intensity = meta.base_intensity_lm * beacon_scale * flash;
        } else if meta.is_club {
            let pulse = (time_secs * 3.4 + meta.phase_rad).sin().mul_add(0.22, 1.0);
            point.intensity = meta.base_intensity_lm * lamp_scale * pulse;
        } else {
            let flicker = (time_secs * 2.1 + meta.phase_rad).sin().mul_add(0.03, 1.0);
            point.intensity = meta.base_intensity_lm * lamp_scale * flicker;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_moods_are_finite_distinct_and_non_crushed() {
        let moods = [
            LightingMood::Midday,
            LightingMood::Golden,
            LightingMood::Night,
            LightingMood::Rain,
        ];
        let presets: Vec<MoodLightingPreset> = moods
            .into_iter()
            .map(|m| preset_for_mood(m, RenderBackend::NativeVulkanLavapipe))
            .collect();

        for p in &presets {
            assert!(p.sun_dir.is_finite());
            assert!(p.sun_illuminance > 500.0);
            assert!(
                p.ambient_brightness >= 45.0,
                "ambient must prevent crushed #000 voids"
            );
            assert!(p.exposure_ev100.is_finite());
            assert!(p.fog_end_m > p.fog_start_m);
        }
        assert!(presets[0].sun_illuminance > presets[2].sun_illuminance * 4.0);
        assert!(presets[3].rain_intensity > 0.7);
        assert!(presets[3].wetness > 0.7);
        assert!(presets[2].local_lamp_scale > 0.8);
    }
}
