//! Pure-Rust lookdev-calibrated lighting presets and sky-dome geometry builder.

use bevy::{
    asset::RenderAssetUsages,
    color::{Color, ColorToComponents, LinearRgba},
    math::{FloatExt, Vec3, Vec4},
    mesh::{Indices, Mesh, PrimitiveTopology},
};

use crate::{
    config::usize_to_f32_clamped,
    shaders::{BerlinWindowUniforms, SpreeWaterUniforms},
};

/// Complete lighting, atmosphere, sky-dome, water, and emissive calibration for one Berlin mood.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoodLightingPreset {
    /// Unit vector pointing **toward** the primary directional sun/moon light.
    pub sun_dir: Vec3,
    /// Primary directional key light color.
    pub sun_color: Color,
    /// Primary directional key light illuminance (`lux`).
    pub sun_illuminance: f32,
    /// Secondary cool sky-fill directional light color (non-WebGL2 only).
    pub fill_color: Color,
    /// Secondary cool sky-fill directional light illuminance (`lux`).
    pub fill_illuminance: f32,
    /// Tertiary warm architectural bounce directional light color (non-WebGL2 only).
    pub bounce_color: Color,
    /// Tertiary warm bounce illuminance (`lux`).
    pub bounce_illuminance: f32,
    /// Global hemisphere ambient color (guarantees zero crushed `#000000` shadows).
    pub ambient_color: Color,
    /// Global hemisphere ambient brightness (`cd/m²`).
    pub ambient_brightness: f32,
    /// Camera physical exposure (`EV100`).
    pub exposure_ev100: f32,
    /// Clear color matching luminous horizon sky haze.
    pub clear_color: Color,
    /// Distance fog color.
    pub fog_color: Color,
    /// Linear fog onset distance (`m`).
    pub fog_start_m: f32,
    /// Linear fog full-density distance (`m`).
    pub fog_end_m: f32,
    /// Subtle `Bloom` intensity (`0.0..0.3`).
    pub bloom_intensity: f32,
    /// Post-exposure linear warm amber emissive RGB for `WindowLit`.
    pub window_lit_emissive: LinearRgba,
    /// Post-exposure linear lantern/streetlamp bulb emissive RGB.
    pub lamp_bulb_emissive: LinearRgba,
    /// Multiplier for local warm streetlamp/Späti/bridge `PointLight`s (`0.0..2.0`).
    pub local_lamp_scale: f32,
    /// Opacity/intensity multiplier for additive ground light-pool decals (`0.0..1.5`).
    pub light_pool_scale: f32,
    /// Multiplier for blue police beacon `PointLight`s and ground pool (`0.0..2.0`).
    pub beacon_light_scale: f32,
    /// Surface rain wetness `[0, 1]`.
    pub wetness: f32,
    /// Standing rain puddle coverage `[0, 1]`.
    pub puddle_coverage: f32,
    /// Reflected sky tint inside wet puddles (linear RGB).
    pub puddle_sky_linear: Vec3,
    /// Puddle sheen gain `[0, 1.5]`.
    pub puddle_sheen_gain: f32,
    /// Facade warm key bounce tint (linear RGB).
    pub facade_warm_tint: Vec3,
    /// Facade cool fill bounce tint (linear RGB).
    pub facade_cool_tint: Vec3,
    /// Sky dome zenith color (linear).
    pub sky_zenith: LinearRgba,
    /// Sky dome mid-altitude color (linear).
    pub sky_mid: LinearRgba,
    /// Sky dome horizon color (linear).
    pub sky_horizon: LinearRgba,
    /// Deep Spree water linear RGB.
    pub water_deep_linear: Vec3,
    /// Shallow Spree water linear RGB.
    pub water_shallow_linear: Vec3,
    /// Spree shoreline foam gain `[0, 1.2]`.
    pub water_foam_gain: f32,
    /// Spree Fresnel reflection strength `[0, 1.5]`.
    pub water_fresnel_gain: f32,
    /// Spree sun/moon glint strength `[0, 1.8]`.
    pub water_glint_gain: f32,
    /// Spree sun/moon glint linear RGB.
    pub water_glint_color: Vec3,
    /// Spree ambient sky reflection gain `[0, 1.2]`.
    pub water_refl_gain: f32,
    /// Spree night/rain warm amber bridge & lamp shimmer reflection gain `[0, 1.6]`.
    pub water_lamp_refl_gain: f32,
    /// Rain intensity `[0, 1]` driving raindrop ripples, splashes & falling streaks.
    pub rain_intensity: f32,
}

impl MoodLightingPreset {
    /// Builds a [`SpreeWaterUniforms`] block for this preset at `time_secs`.
    #[must_use]
    pub fn to_water_uniforms(&self, time_secs: f32) -> SpreeWaterUniforms {
        let horizon = self.sky_horizon.to_vec3();
        let zenith = self.sky_zenith.to_vec3();
        let dir = self.sun_dir.normalize_or(Vec3::new(0.45, 0.72, 0.52));
        SpreeWaterUniforms {
            deep_color_time: self.water_deep_linear.extend(time_secs),
            shallow_color_foam: self.water_shallow_linear.extend(self.water_foam_gain),
            sky_horizon_fresnel: horizon.extend(self.water_fresnel_gain),
            sky_zenith_rain: zenith.extend(self.rain_intensity),
            sun_dir_glint: dir.extend(self.water_glint_gain),
            sun_color_gain: self.water_glint_color.extend(self.water_refl_gain),
            lamp_refl_color_gain: Vec4::new(1.0, 0.62, 0.20, self.water_lamp_refl_gain),
        }
    }

    /// Builds a [`BerlinWindowUniforms`] block for 3D interior parallax mapping.
    #[must_use]
    pub fn to_window_uniforms(
        &self,
        kind: f32,
        base_lit: f32,
        time_secs: f32,
    ) -> BerlinWindowUniforms {
        let night_f = (self.local_lamp_scale * 0.85).clamp(0.0, 1.0);
        let dir = self.sun_dir.normalize_or(Vec3::new(0.45, 0.72, 0.52));
        BerlinWindowUniforms {
            lit_params: Vec4::new(base_lit, night_f, kind, time_secs),
            warm_lamp_color: self.window_lit_emissive.to_vec3().extend(0.92),
            sky_horizon_color: self.sky_horizon.to_vec3().extend(0.92),
            sky_zenith_color: self.sky_zenith.to_vec3().extend(1.15),
            sun_dir_rain: dir.extend(self.rain_intensity),
            club_tint_tv: Vec4::new(3.8, 0.92, 2.05, 0.16),
        }
    }

    /// Returns the horizon fog color in linear RGB for `berlin_ground.tmpl.wgsl`.
    #[must_use]
    pub fn fog_linear_rgb(&self) -> Vec3 {
        self.fog_color.to_linear().to_vec3()
    }

    /// Warm sunlit afternoon Berlin diorama preset with crisp golden key, rich colors, and cool shadow fill.
    #[must_use]
    pub fn midday(is_webgl2: bool) -> Self {
        let ambient_boost = if is_webgl2 { 1.06 } else { 1.0 };
        Self {
            sun_dir: Vec3::new(0.48, 0.72, 0.48).normalize(),
            sun_color: Color::srgb(1.0, 0.93, 0.78),
            sun_illuminance: 33_500.0,
            fill_color: Color::srgb(0.54, 0.76, 1.0),
            fill_illuminance: 3_400.0,
            bounce_color: Color::srgb(1.0, 0.84, 0.62),
            bounce_illuminance: 2_800.0,
            ambient_color: Color::srgb(0.58, 0.75, 0.96),
            ambient_brightness: 545.0 * ambient_boost,
            exposure_ev100: 11.60,
            clear_color: Color::srgb(0.68, 0.82, 0.96),
            fog_color: Color::srgba(0.76, 0.86, 0.95, 1.0),
            fog_start_m: 150.0,
            fog_end_m: 365.0,
            bloom_intensity: 0.08,
            window_lit_emissive: LinearRgba::rgb(0.36, 0.26, 0.14),
            lamp_bulb_emissive: LinearRgba::rgb(0.35, 0.30, 0.22),
            local_lamp_scale: 0.0,
            light_pool_scale: 0.0,
            beacon_light_scale: 0.35,
            wetness: 0.0,
            puddle_coverage: 0.0,
            puddle_sky_linear: Vec3::new(0.38, 0.48, 0.56),
            puddle_sheen_gain: 0.0,
            facade_warm_tint: Vec3::new(1.09, 1.01, 0.92),
            facade_cool_tint: Vec3::new(0.84, 0.92, 1.08),
            sky_zenith: Color::srgb(0.18, 0.46, 0.84).to_linear(),
            sky_mid: Color::srgb(0.46, 0.72, 0.92).to_linear(),
            sky_horizon: Color::srgb(0.86, 0.90, 0.92).to_linear(),
            water_deep_linear: Color::srgb(0.05, 0.17, 0.21).to_linear().to_vec3(),
            water_shallow_linear: Color::srgb(0.11, 0.30, 0.30).to_linear().to_vec3(),
            water_foam_gain: 0.22,
            water_fresnel_gain: 1.28,
            water_glint_gain: 1.65,
            water_glint_color: Vec3::new(1.0, 0.95, 0.82),
            water_refl_gain: 0.96,
            water_lamp_refl_gain: 0.0,
            rain_intensity: 0.0,
        }
    }

    /// Crisp golden-hour Berlin apricot-sun preset with warm sunlit key and cool indigo-blue shadow fill.
    #[must_use]
    pub fn golden(is_webgl2: bool) -> Self {
        let ambient_boost = if is_webgl2 { 1.06 } else { 1.0 };
        Self {
            sun_dir: Vec3::new(0.62, 0.50, 0.60).normalize(),
            sun_color: Color::srgb(1.0, 0.76, 0.46),
            sun_illuminance: 27_500.0,
            fill_color: Color::srgb(0.48, 0.66, 0.96),
            fill_illuminance: 3_400.0,
            bounce_color: Color::srgb(1.0, 0.76, 0.48),
            bounce_illuminance: 2_800.0,
            ambient_color: Color::srgb(0.54, 0.68, 0.92),
            ambient_brightness: 455.0 * ambient_boost,
            exposure_ev100: 10.95,
            clear_color: Color::srgb(0.84, 0.84, 0.88),
            fog_color: Color::srgba(0.86, 0.84, 0.84, 1.0),
            fog_start_m: 158.0,
            fog_end_m: 380.0,
            bloom_intensity: 0.11,
            window_lit_emissive: LinearRgba::rgb(2.05, 1.22, 0.42),
            lamp_bulb_emissive: LinearRgba::rgb(2.15, 1.38, 0.52),
            local_lamp_scale: 0.28,
            light_pool_scale: 0.08,
            beacon_light_scale: 0.65,
            wetness: 0.0,
            puddle_coverage: 0.0,
            puddle_sky_linear: Vec3::new(0.52, 0.38, 0.28),
            puddle_sheen_gain: 0.0,
            facade_warm_tint: Vec3::new(1.15, 0.99, 0.84),
            facade_cool_tint: Vec3::new(0.78, 0.87, 1.09),
            sky_zenith: Color::srgb(0.24, 0.38, 0.74).to_linear(),
            sky_mid: Color::srgb(0.66, 0.62, 0.74).to_linear(),
            sky_horizon: Color::srgb(0.98, 0.82, 0.62).to_linear(),
            water_deep_linear: Color::srgb(0.08, 0.19, 0.24).to_linear().to_vec3(),
            water_shallow_linear: Color::srgb(0.18, 0.31, 0.32).to_linear().to_vec3(),
            water_foam_gain: 0.22,
            water_fresnel_gain: 1.28,
            water_glint_gain: 1.72,
            water_glint_color: Vec3::new(1.0, 0.78, 0.42),
            water_refl_gain: 0.92,
            water_lamp_refl_gain: 0.30,
            rain_intensity: 0.0,
        }
    }

    /// Cozy blue-hour twilight / night preset with punchy warm amber windows, glowing golden
    /// streetlamp pools, warm Spree reflections, and readable indigo-slate shadow fill.
    #[must_use]
    pub fn night(is_webgl2: bool) -> Self {
        let ambient_boost = if is_webgl2 { 1.20 } else { 1.0 };
        Self {
            sun_dir: Vec3::new(-0.42, 0.72, 0.55).normalize(),
            sun_color: Color::srgb(0.42, 0.58, 0.92),
            sun_illuminance: 880.0,
            fill_color: Color::srgb(0.28, 0.42, 0.72),
            fill_illuminance: 340.0,
            bounce_color: Color::srgb(0.46, 0.32, 0.18),
            bounce_illuminance: 135.0,
            ambient_color: Color::srgb(0.16, 0.28, 0.46),
            ambient_brightness: 108.0 * ambient_boost,
            exposure_ev100: 8.52,
            clear_color: Color::srgb(0.05, 0.08, 0.16),
            fog_color: Color::srgba(0.05, 0.08, 0.16, 1.0),
            fog_start_m: 98.0,
            fog_end_m: 280.0,
            bloom_intensity: 0.18,
            window_lit_emissive: LinearRgba::rgb(6.2, 3.35, 1.12),
            lamp_bulb_emissive: LinearRgba::rgb(4.6, 2.8, 1.0),
            local_lamp_scale: 0.92,
            light_pool_scale: 0.16,
            beacon_light_scale: 1.45,
            wetness: 0.32,
            puddle_coverage: 0.26,
            puddle_sky_linear: Vec3::new(0.12, 0.19, 0.34),
            puddle_sheen_gain: 0.42,
            facade_warm_tint: Vec3::new(1.06, 0.96, 0.86),
            facade_cool_tint: Vec3::new(0.76, 0.86, 1.10),
            sky_zenith: Color::srgb(0.06, 0.10, 0.20).to_linear(),
            sky_mid: Color::srgb(0.11, 0.17, 0.29).to_linear(),
            sky_horizon: Color::srgb(0.22, 0.31, 0.46).to_linear(),
            water_deep_linear: Vec3::new(0.012, 0.022, 0.032),
            water_shallow_linear: Vec3::new(0.020, 0.034, 0.048),
            water_foam_gain: 0.14,
            water_fresnel_gain: 0.88,
            water_glint_gain: 0.72,
            water_glint_color: Vec3::new(0.62, 0.74, 0.96),
            water_refl_gain: 0.62,
            water_lamp_refl_gain: 1.65,
            rain_intensity: 0.0,
        }
    }

    /// Atmospheric cool slate-indigo Berlin rain twilight preset with glossy dark puddles,
    /// warm golden lamp pools, blue police glow, and raindrop ripples.
    #[must_use]
    pub fn rain(is_webgl2: bool) -> Self {
        let ambient_boost = if is_webgl2 { 1.20 } else { 1.0 };
        Self {
            sun_dir: Vec3::new(0.35, 0.78, 0.52).normalize(),
            sun_color: Color::srgb(0.46, 0.58, 0.78),
            sun_illuminance: 1_950.0,
            fill_color: Color::srgb(0.28, 0.40, 0.62),
            fill_illuminance: 620.0,
            bounce_color: Color::srgb(0.48, 0.34, 0.22),
            bounce_illuminance: 240.0,
            ambient_color: Color::srgb(0.24, 0.35, 0.54),
            ambient_brightness: 185.0 * ambient_boost,
            exposure_ev100: 9.0,
            clear_color: Color::srgb(0.12, 0.18, 0.28),
            fog_color: Color::srgba(0.12, 0.18, 0.28, 1.0),
            fog_start_m: 92.0,
            fog_end_m: 265.0,
            bloom_intensity: 0.18,
            window_lit_emissive: LinearRgba::rgb(5.8, 3.15, 1.05),
            lamp_bulb_emissive: LinearRgba::rgb(4.6, 2.8, 1.0),
            local_lamp_scale: 0.96,
            light_pool_scale: 0.20,
            beacon_light_scale: 1.35,
            wetness: 0.96,
            puddle_coverage: 0.82,
            puddle_sky_linear: Vec3::new(0.24, 0.36, 0.58),
            puddle_sheen_gain: 1.05,
            facade_warm_tint: Vec3::new(1.04, 0.96, 0.88),
            facade_cool_tint: Vec3::new(0.78, 0.88, 1.08),
            sky_zenith: Color::srgb(0.10, 0.16, 0.26).to_linear(),
            sky_mid: Color::srgb(0.17, 0.23, 0.34).to_linear(),
            sky_horizon: Color::srgb(0.29, 0.37, 0.49).to_linear(),
            water_deep_linear: Vec3::new(0.014, 0.024, 0.036),
            water_shallow_linear: Vec3::new(0.022, 0.036, 0.052),
            water_foam_gain: 0.16,
            water_fresnel_gain: 0.88,
            water_glint_gain: 0.58,
            water_glint_color: Vec3::new(0.72, 0.80, 0.92),
            water_refl_gain: 0.62,
            water_lamp_refl_gain: 1.75,
            rain_intensity: 0.95,
        }
    }
}

/// Builds a smooth inverted-gradient sky dome sphere with vertex colors encoding elevation bands.
#[must_use]
pub fn build_sky_dome_mesh(radius: f32, preset: &MoodLightingPreset) -> Mesh {
    let rings: usize = 16;
    let sectors: usize = 32;
    let vert_count = (rings + 1) * (sectors + 1);
    let mut positions = Vec::with_capacity(vert_count);
    let mut normals = Vec::with_capacity(vert_count);
    let mut uvs = Vec::with_capacity(vert_count);
    let mut colors = Vec::with_capacity(vert_count);
    let mut indices = Vec::with_capacity(rings * sectors * 6);

    let r = radius.clamp(120.0, 500.0);
    let rings_f = usize_to_f32_clamped(rings);
    let sectors_f = usize_to_f32_clamped(sectors);
    let zenith = preset.sky_zenith.to_vec3();
    let mid = preset.sky_mid.to_vec3();
    let horizon = preset.sky_horizon.to_vec3();
    let sun_dir = preset.sun_dir.normalize_or(Vec3::Y);

    for ring in 0..=rings {
        let v = usize_to_f32_clamped(ring) / rings_f;
        let elev = (-0.22_f32).lerp(core::f32::consts::FRAC_PI_2, v);
        let sin_e = elev.sin();
        let cos_e = elev.cos();
        let up_t = sin_e.clamp(0.0, 1.0);
        let band_rgb = if up_t < 0.35 {
            horizon.lerp(mid, up_t / 0.35)
        } else {
            mid.lerp(zenith, (up_t - 0.35) / 0.65)
        };

        for sector in 0..=sectors {
            let u = usize_to_f32_clamped(sector) / sectors_f;
            let az = u * core::f32::consts::TAU;
            let dir = Vec3::new(cos_e * az.cos(), sin_e, cos_e * az.sin());
            let sun_glow = dir.dot(sun_dir).clamp(0.0, 1.0).powi(10) * 0.22;
            let rgb = (band_rgb + preset.water_glint_color * sun_glow).clamp(Vec3::ZERO, Vec3::ONE);
            positions.push((dir * r).to_array());
            normals.push((-dir).to_array());
            uvs.push([u, v]);
            colors.push([rgb.x, rgb.y, rgb.z, 1.0]);
        }
    }

    let stride = u32::try_from(sectors + 1).unwrap_or(33);
    for ring in 0..rings {
        for sector in 0..sectors {
            let r0 = u32::try_from(ring).unwrap_or(0) * stride;
            let r1 = u32::try_from(ring + 1).unwrap_or(1) * stride;
            let s0 = u32::try_from(sector).unwrap_or(0);
            let s1 = s0 + 1;
            indices.extend_from_slice(&[r0 + s0, r1 + s0, r0 + s1, r0 + s1, r1 + s0, r1 + s1]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
