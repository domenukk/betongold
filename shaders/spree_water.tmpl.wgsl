/*! ---
name: spree_water
description: Berlin Spree river emerald-slate depth-tinted water with multi-octave scrolling ripples, raindrop rings, sharpened Schlick Fresnel sky reflection, sun glint, warm amber night/rain shimmer reflection ribbons under bridges and waterfront lamps, and soft organic shoreline foam (WebGPU + WebGL2 + Lavapipe safe)
params:
  - QUALITY_TIER = u32 := 1
  - BEVY_PBR = bool := true
test-matrix:
  - { QUALITY_TIER: 0, BEVY_PBR: false }
  - { QUALITY_TIER: 1, BEVY_PBR: false }
  - { QUALITY_TIER: 2, BEVY_PBR: false }
  - { QUALITY_TIER: 0, BEVY_PBR: true }
  - { QUALITY_TIER: 1, BEVY_PBR: true }
  - { QUALITY_TIER: 2, BEVY_PBR: true }
--- */

//!if BEVY_PBR
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
//!else
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct FragmentOutput {
    @location(0) color: vec4<f32>,
};
//!endif

// 16-byte-aligned uniform block (112 bytes = 7 x vec4<f32>). Zero extra textures/samplers.
struct SpreeWaterUniforms {
    // rgb: deep olive-emerald linear tint, w: elapsed time (seconds)
    deep_color_time: vec4<f32>,
    // rgb: shallow warm-teal linear tint, w: shoreline foam intensity [0, 1.5]
    shallow_color_foam: vec4<f32>,
    // rgb: reflected sky horizon linear tint, w: Fresnel reflection strength [0, 1.5]
    sky_horizon_fresnel: vec4<f32>,
    // rgb: reflected sky zenith linear tint, w: rain ripple intensity [0, 1]
    sky_zenith_rain: vec4<f32>,
    // xyz: normalized direction toward sun/moon, w: specular glint strength
    sun_dir_glint: vec4<f32>,
    // rgb: sun/moon glint linear color, w: ambient reflection gain
    sun_color_gain: vec4<f32>,
    // rgb: warm amber night/rain lamp reflection tint, w: night shimmer ribbon strength [0, 1.5]
    lamp_refl_color_gain: vec4<f32>,
};

@group(3) @binding(100)
var<uniform> water: SpreeWaterUniforms;

struct WaterEval {
    normal: vec3<f32>,
    albedo: vec3<f32>,
    emissive: vec3<f32>,
    roughness: f32,
};

fn spree_hash21(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn spree_noise2d(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = spree_hash21(i);
    let b = spree_hash21(i + vec2<f32>(1.0, 0.0));
    let c = spree_hash21(i + vec2<f32>(0.0, 1.0));
    let d = spree_hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn spree_safe_normalize(v: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    let len_sq = dot(v, v);
    let safe_len = select(1.0, sqrt(len_sq), len_sq > 1.0e-6);
    return select(fallback, v / safe_len, len_sq > 1.0e-6);
}

fn spree_rain_ring_grad(xz: vec2<f32>, time_s: f32) -> vec2<f32> {
    let p = xz * 0.78;
    let cell = floor(p);
    let local = fract(p) - vec2<f32>(0.5, 0.5);
    let seed = spree_hash21(cell + vec2<f32>(17.3, 41.7));
    let phase = fract(time_s * 1.05 + seed);
    let offset = vec2<f32>(
        spree_hash21(cell + vec2<f32>(3.1, 9.7)) - 0.5,
        spree_hash21(cell + vec2<f32>(11.4, 5.2)) - 0.5,
    ) * 0.44;
    let d_vec = local - offset;
    let dist = length(d_vec);
    let radius = phase * 0.42;
    let ring_env = exp(-pow((dist - radius) * 26.0, 2.0)) * (1.0 - phase) * smoothstep(0.0, 0.08, phase);
    let ripple = sin((dist - radius) * 48.0) * ring_env;
    let dir = select(vec2<f32>(0.0, 0.0), d_vec / max(dist, 1.0e-4), dist > 1.0e-4);
    return dir * (ripple * 0.09);
}

// Crisp shimmering liquid water reflection bands under the twin-tower bridge (x=22),
// tram bridge (x=50), and waterfront lamps at night/rain (neither blurry blobs nor spiky combs!).
fn spree_eval_lamp_ribbons(world_xz: vec2<f32>, shore_depth: f32, gx: f32, time_s: f32) -> f32 {
    let in_playable = smoothstep(-8.0, 4.0, world_xz.x) * (1.0 - smoothstep(60.0, 72.0, world_xz.x));
    let n_soft = spree_noise2d(vec2<f32>(world_xz.x * 0.72, world_xz.y * 2.35 - time_s * 0.95));
    let n_fine = spree_noise2d(vec2<f32>(world_xz.x * 2.15 + 7.2, world_xz.y * 5.8 - time_s * 1.85));
    let wobble = gx * 7.8 + (n_soft - 0.5) * 0.85 + (n_fine - 0.5) * 0.32;
    // Smooth horizontal-dominant ripple bands breaking amber light into liquid shimmering bars.
    let band_a = 0.5 + 0.5 * sin(world_xz.y * 6.8 - time_s * 2.6 + n_soft * 4.2);
    let band_b = 0.5 + 0.5 * sin(world_xz.y * 11.4 - time_s * 3.4 - n_fine * 3.6);
    let bands = smoothstep(0.24, 0.82, band_a * 0.62 + band_b * 0.38);

    // Twin arch ribbons under hero bridge (x=22) & single under tram bridge (x=50).
    let d_hero_a = abs((world_xz.x - 21.15) + wobble * 0.88);
    let d_hero_b = abs((world_xz.x - 22.85) + wobble * 0.88);
    let hero_ribbon = (exp(-d_hero_a * d_hero_a * 1.45) + exp(-d_hero_b * d_hero_b * 1.45))
        * (0.32 + 0.88 * bands) * 1.22;
    let d_tram = abs((world_xz.x - 50.0) + wobble * 0.88);
    let tram_ribbon = exp(-d_tram * d_tram * 1.25) * (0.28 + 0.82 * bands) * 0.98;

    // Gentle shimmering waterfront streetlamp reflections tucked near both embankments.
    let lamp_phase = fract((world_xz.x + 2.0) / 8.0) - 0.5;
    let d_lamp = abs(lamp_phase * 8.0 + wobble * 0.65);
    let near_bank = 1.0 - smoothstep(0.05, 0.62, shore_depth);
    let lamp_pool = exp(-d_lamp * d_lamp * 2.15) * near_bank * (0.26 + 0.86 * bands) * 0.84;

    return clamp((hero_ribbon + tram_ribbon + lamp_pool) * in_playable, 0.0, 1.48);
}

fn spree_eval_surface(world_xz: vec2<f32>, uv: vec2<f32>, view_dir: vec3<f32>, footprint_m: f32) -> WaterEval {
    let time_s = water.deep_color_time.w;
    let foam_gain = clamp(water.shallow_color_foam.w, 0.0, 1.5);
    let fresnel_gain = clamp(water.sky_horizon_fresnel.w, 0.0, 1.6);
    let rain_amt = clamp(water.sky_zenith_rain.w, 0.0, 1.0);
    let glint_gain = clamp(water.sun_dir_glint.w, 0.0, 2.0);
    let refl_gain = clamp(water.sun_color_gain.w, 0.0, 2.0);
    let lamp_gain = clamp(water.lamp_refl_color_gain.w, 0.0, 1.8);

    // Crisp animated multi-octave horizontal-dominant wave ripples (0.055-0.075 normal amplitude)
    // across 3 non-aligned directions (sparkles gently in day, shimmering bands at night/rain!).
    let d1 = vec2<f32>(0.24, 0.9708);
    let d2 = vec2<f32>(0.4267, 0.9044);
    let d3 = vec2<f32>(-0.56, 0.8285);
    let ph1 = dot(world_xz, d1) * 1.45 - time_s * 0.92;
    let ph2 = dot(world_xz, d2) * 2.25 + time_s * 0.68;
    let ph3 = dot(world_xz, d3) * 3.45 - time_s * 0.52;
    let g1 = d1 * (cos(ph1) * 0.038);
    let g2 = d2 * (cos(ph2) * 0.026);
    let g3 = d3 * (cos(ph3) * 0.018);
    var gx = g1.x + g2.x + g3.x;
    var gz = g1.y + g2.y + g3.y;

//!if QUALITY_TIER >= 1
    let p3 = world_xz * vec2<f32>(1.85, 3.25) + vec2<f32>(-time_s * 0.44, time_s * 0.28);
    let n_a = spree_noise2d(p3);
    let n_bx = spree_noise2d(p3 + vec2<f32>(0.20, 0.0));
    let n_bz = spree_noise2d(p3 + vec2<f32>(0.0, 0.20));
    gx = gx + (n_bx - n_a) * 0.14;
    gz = gz + (n_bz - n_a) * 0.18;
//!endif

//!if QUALITY_TIER >= 2
    let p4 = world_xz * vec2<f32>(3.6, 5.8) + vec2<f32>(-time_s * 0.62, -time_s * 0.34);
    gx = gx + sin(p4.x * 1.9 + p4.y * 2.4) * 0.012;
    gz = gz + cos(p4.x * 2.5 - p4.y * 1.7) * 0.014;
//!endif

    if (rain_amt > 0.02) {
        let rg_a = spree_rain_ring_grad(world_xz, time_s);
        let rg_b = spree_rain_ring_grad(world_xz * 1.37 + vec2<f32>(19.4, -13.2), time_s + 0.53);
        let rg = (rg_a + rg_b) * rain_amt;
        gx = gx + rg.x;
        gz = gz + rg.y;
    }

    let aa = 1.0 - smoothstep(0.18, 0.85, footprint_m) * 0.62;
    let dist_from_center = length(world_xz - vec2<f32>(32.0, 44.0));
    let ripple_atten = (1.0 - smoothstep(56.0, 155.0, dist_from_center) * 0.62) * aa;
    let water_n = spree_safe_normalize(
        vec3<f32>(-gx * ripple_atten, 1.0, -gz * ripple_atten),
        vec3<f32>(0.0, 1.0, 0.0),
    );

    let shore_depth = clamp(uv.y, 0.0, 1.0);
    let depth_t = smoothstep(0.0, 0.64, shore_depth);
    let deep_rgb = max(water.deep_color_time.rgb, vec3<f32>(0.0));
    let shallow_rgb = max(water.shallow_color_foam.rgb, vec3<f32>(0.0));
    // Deep wet waterline algae/AO contact band along stone embankments & bridge piers.
    let bank_ao = mix(0.28, 1.0, smoothstep(0.0, 0.34, shore_depth));
    let algae_tint = mix(vec3<f32>(0.54, 0.72, 0.58), vec3<f32>(1.0, 1.0, 1.0), smoothstep(0.0, 0.26, shore_depth));
    let bank_refl_ao = mix(0.45, 1.0, smoothstep(0.0, 0.22, shore_depth));
    var base_rgb = mix(shallow_rgb, deep_rgb, depth_t) * bank_ao * algae_tint;

//!if QUALITY_TIER >= 1
    let caustic_n = spree_noise2d(world_xz * 1.15 + vec2<f32>(-time_s * 0.30, time_s * 0.18));
    let caustic_band = smoothstep(0.58, 0.88, caustic_n) * (1.0 - depth_t) * 0.14 * ripple_atten;
    base_rgb = base_rgb + shallow_rgb * caustic_band;
//!endif

    // Soft organic feathered shoreline foam along embankments and bridge piers.
    let foam_n1 = spree_noise2d(vec2<f32>(uv.x * 1.25 - time_s * 0.32, shore_depth * 6.5 + time_s * 0.16));
    let foam_n2 = spree_noise2d(vec2<f32>(uv.x * 2.8 + time_s * 0.20, shore_depth * 11.0));
    let foam_n = foam_n1 * 0.65 + foam_n2 * 0.35;
    let edge_contact = (1.0 - smoothstep(0.0, 0.09 + foam_n * 0.075, shore_depth)) * smoothstep(0.28, 0.72, foam_n + 0.22);
    let lap_wave = 0.5 + 0.5 * sin(shore_depth * 30.0 - time_s * 2.0 + foam_n * 5.8);
    let lap_line = (1.0 - smoothstep(0.06, 0.25, shore_depth)) * smoothstep(0.68, 0.92, lap_wave) * foam_n * 0.48;
    let foam_mask = clamp((edge_contact + lap_line) * foam_gain * ripple_atten, 0.0, 0.82);
    let foam_rgb = vec3<f32>(0.76, 0.81, 0.80);

    // Sharpened Schlick Fresnel reflection of sky gradient (mood-calibrated).
    let ndotv = clamp(dot(water_n, view_dir), 0.0, 1.0);
    let fresnel = (0.04 + 0.96 * pow(1.0 - ndotv, 3.6)) * fresnel_gain;
    let refl_dir = reflect(-view_dir, water_n);
    let sky_t = clamp(refl_dir.y * 1.55, 0.0, 1.0);
    let sky_refl = mix(
        max(water.sky_horizon_fresnel.rgb, vec3<f32>(0.0)),
        max(water.sky_zenith_rain.rgb, vec3<f32>(0.0)),
        sky_t,
    );

    // Multi-directional analytical dual-octave ripple specular + crisp glint.
    let sun_dir = spree_safe_normalize(water.sun_dir_glint.xyz, vec3<f32>(0.4, 0.75, 0.4));
    let half_v = spree_safe_normalize(sun_dir + view_dir, vec3<f32>(0.0, 1.0, 0.0));
    let ndoth = clamp(dot(water_n, half_v), 0.0, 1.0);
    let sky_dir = spree_safe_normalize(vec3<f32>(-sun_dir.x * 0.5, 0.85, -sun_dir.z * 0.5), vec3<f32>(0.0, 1.0, 0.0));
    let half_sky = spree_safe_normalize(sky_dir + view_dir, vec3<f32>(0.0, 1.0, 0.0));
    let ndoth_sky = clamp(dot(water_n, half_sky), 0.0, 1.0);
    let sun_rgb = max(water.sun_color_gain.rgb, vec3<f32>(0.0));
    let spec_sharp = pow(ndoth, 190.0) * 0.72 * aa;
    let spec_broad = pow(ndoth, 38.0) * 0.09;
    let spec_sky = pow(ndoth_sky, 78.0) * 0.14 * aa;
    // Perceptual soft-knee rolloff on direct sun glint + warm liquid champagne-gold shift
    // (preserves cool silver-blue moonlight at night/rain while killing clipped white patches).
    let sun_spec_raw = (spec_sharp + spec_broad) * glint_gain;
    let sun_spec = sun_spec_raw / (1.0 + sun_spec_raw * 0.85);
    let sun_warmth = clamp((sun_rgb.r - sun_rgb.b) * 2.5, 0.0, 1.0);
    let sun_glint_tint = mix(sun_rgb, vec3<f32>(1.0, 0.82, 0.50), sun_warmth * 0.85);
    let sky_spec = sky_refl * spec_sky * refl_gain;
    let glint_rgb = (sun_glint_tint * sun_spec * 0.72 + sky_spec * 0.65)
        * (1.0 - foam_mask * 0.85) * bank_refl_ao;

    // Warm amber vertical shimmer reflections under bridges & waterfront streetlamps (night/rain).
    var lamp_rgb = vec3<f32>(0.0, 0.0, 0.0);
    if (lamp_gain > 0.02) {
        let ribbon = spree_eval_lamp_ribbons(world_xz, shore_depth, gx, time_s);
        lamp_rgb = max(water.lamp_refl_color_gain.rgb, vec3<f32>(0.0)) * (ribbon * lamp_gain * (1.0 - foam_mask * 0.7));
    }

    let albedo = mix(base_rgb, foam_rgb, foam_mask);
    // Zero flat milky ambient lift — deep midnight-teal water + crisp Fresnel + shimmering lamp bands.
    let emissive = sky_refl * fresnel * (1.0 - foam_mask * 0.75) * refl_gain * bank_refl_ao + glint_rgb + lamp_rgb;
    let grazing = smoothstep(0.15, 0.55, 1.0 - ndotv);
    let clear_rough = mix(0.14, 0.16, grazing);
    let roughness = mix(mix(clear_rough, 0.24, rain_amt), 0.56, foam_mask);

    var out: WaterEval;
    out.normal = water_n;
    out.albedo = albedo;
    out.emissive = min(emissive, vec3<f32>(2.4, 2.4, 2.4));
    out.roughness = roughness;
    return out;
}

//!if BEVY_PBR
@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    let fw = max(fwidth(vertex_output.world_position.x), fwidth(vertex_output.world_position.z));
    var pbr_input = pbr_input_from_standard_material(vertex_output, is_front);
    let view_dir = spree_safe_normalize(pbr_input.V, vec3<f32>(0.0, 1.0, 0.0));
    var uv = vec2<f32>(vertex_output.world_position.x, 0.5);
    @if(VERTEX_UVS_A) {
        uv = vertex_output.uv;
    }
    let eval = spree_eval_surface(vertex_output.world_position.xz, uv, view_dir, fw);
    pbr_input.N = eval.normal;
    pbr_input.material.base_color = vec4<f32>(eval.albedo, 1.0);
    pbr_input.material.perceptual_roughness = eval.roughness;
    pbr_input.material.metallic = 0.0;
    // Keep Bevy's directional GGX restrained (custom rippled glint & Fresnel drive highlights)
    // so grazing golden-hour sun stays shadow-masked silky gold instead of clipping pure white under AgX.
    pbr_input.material.reflectance = vec3<f32>(0.05, 0.05, 0.05);
    pbr_input.material.emissive = vec4<f32>(eval.emissive, 0.0);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    let peak = max(out.color.r, max(out.color.g, out.color.b));
    let excess = max(peak - 0.50, 0.0);
    let target_peak = 0.50 + excess / (1.0 + excess * 0.85);
    let roll_scale = select(1.0, target_peak / max(peak, 1.0e-4), peak > 0.50);
    out.color = vec4<f32>(out.color.rgb * roll_scale, out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
//!else
@fragment
fn fragment(vertex_output: VertexOutput) -> FragmentOutput {
    let fw = max(fwidth(vertex_output.world_position.x), fwidth(vertex_output.world_position.z));
    let view_dir = spree_safe_normalize(
        vec3<f32>(52.0, 42.0, 56.0) - vertex_output.world_position.xyz,
        vec3<f32>(0.0, 1.0, 0.0),
    );
    let eval = spree_eval_surface(vertex_output.world_position.xz, vertex_output.uv, view_dir, fw);
    let sun_dir = spree_safe_normalize(water.sun_dir_glint.xyz, vec3<f32>(0.4, 0.75, 0.4));
    let ndotl = max(dot(eval.normal, sun_dir), 0.0);
    let lit = eval.albedo * (0.28 + 0.72 * ndotl) + eval.emissive;
    var out: FragmentOutput;
    out.color = vec4<f32>(max(lit, vec3<f32>(0.0)), 1.0);
    return out;
}
//!endif
