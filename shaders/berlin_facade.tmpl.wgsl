/*! ---
name: berlin_facade
description: Tactile matte-plaster and brick Berlin facade MaterialExtension with world-space stucco mottling, per-building tonal jitter, under-eave runoff streaks, grounding AO, Mikkelsen screen-space micro-bump normal perturbation, and rain wetness sheen (WebGPU + WebGL2 + Lavapipe safe)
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

// 16-byte-aligned uniform block (80 bytes = 5 x vec4<f32>). Zero extra textures/samplers.
struct BerlinFacadeUniforms {
    // x: grime factor [0, 1], y: vertical grounding AO strength, z: vertical AO reach height (m), w: rain wetness [0, 1]
    weather_grime_ao: vec4<f32>,
    // x: procedural plaster micro-grain strength, y: warm/cool hemisphere tint strength, z: streak contrast, w: extra darkening [0, 0.45]
    grain_tint_params: vec4<f32>,
    // rgb: warm sunlit key bounce tint (linear), w: roughness floor override
    warm_fill_color: vec4<f32>,
    // rgb: cool sky shadow bounce tint (linear), w: selection highlight glow [0, 1]
    cool_fill_color: vec4<f32>,
    // x: desaturate factor [0, 1] (0.88 for neutral maquette), y: saturation boost [0.5, 1.5], z/w: reserved
    style_params: vec4<f32>,
};

@group(3) @binding(100)
var<uniform> facade: BerlinFacadeUniforms;

struct FacadeMod {
    albedo_mul: vec3<f32>,
    ao_mul: f32,
    roughness_target: f32,
    emissive_add: vec3<f32>,
    height: f32,
    bump_weight: f32,
    desaturate: f32,
    sat_boost: f32,
};

fn facade_hash21(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn facade_noise2d(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = facade_hash21(i);
    let b = facade_hash21(i + vec2<f32>(1.0, 0.0));
    let c = facade_hash21(i + vec2<f32>(0.0, 1.0));
    let d = facade_hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn facade_safe_normalize(v: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    let len_sq = dot(v, v);
    let safe_len = select(1.0, sqrt(len_sq), len_sq > 1.0e-6);
    return select(fallback, v / safe_len, len_sq > 1.0e-6);
}

fn facade_perturb_normal(
    n: vec3<f32>,
    dpdx_p: vec3<f32>,
    dpdy_p: vec3<f32>,
    dh_dx: f32,
    dh_dy: f32,
    scale: f32,
) -> vec3<f32> {
    let r1 = cross(dpdy_p, n);
    let r2 = cross(n, dpdx_p);
    let det = dot(dpdx_p, r1);
    let abs_det = abs(det);
    let valid = abs_det > 1.0e-8;
    let surf_grad = sign(det) * (dh_dx * r1 + dh_dy * r2);
    let clamped_grad = surf_grad / max(abs_det, 1.0e-6);
    let perturbed = facade_safe_normalize(n - clamp(clamped_grad * scale, vec3<f32>(-0.35), vec3<f32>(0.35)), n);
    return select(n, perturbed, valid);
}

fn facade_eval(world_pos: vec3<f32>, world_normal: vec3<f32>, base_roughness: f32, footprint_m: f32) -> FacadeMod {
    let n = facade_safe_normalize(world_normal, vec3<f32>(0.0, 1.0, 0.0));
    let grime = clamp(facade.weather_grime_ao.x, 0.0, 1.0);
    let ao_strength = clamp(facade.weather_grime_ao.y, 0.0, 0.72);
    let ao_height = max(facade.weather_grime_ao.z, 0.25);
    let wetness = clamp(facade.weather_grime_ao.w, 0.0, 1.0);
    let grain_strength = clamp(facade.grain_tint_params.x, 0.0, 0.42);
    let hemi_strength = clamp(facade.grain_tint_params.y, 0.0, 0.45);
    let streak_gain = clamp(facade.grain_tint_params.z, 0.0, 1.0);
    let extra_dark = clamp(facade.grain_tint_params.w, 0.0, 0.45);
    let rough_floor = clamp(facade.warm_fill_color.w, 0.08, 0.96);
    let sel_glow = clamp(facade.cool_fill_color.w, 0.0, 1.0);

    // Subtle per-building / per-lot tonal jitter (+-9% warm/cool brightness) so rows never clone.
    let lot_id = floor(world_pos.xz / 4.0);
    let lot_rnd_a = facade_hash21(lot_id + vec2<f32>(11.7, 23.3));
    let lot_rnd_b = facade_hash21(lot_id + vec2<f32>(37.1, 5.9));
    let lot_lum = 1.0 + (lot_rnd_a - 0.5) * 0.16;
    let lot_hue = mix(vec3<f32>(0.96, 0.98, 1.02), vec3<f32>(1.03, 1.00, 0.96), lot_rnd_b);

    let wall_u = select(world_pos.z, world_pos.x, abs(n.z) >= abs(n.x));
    let wall_v = world_pos.y;
    let wall_p = vec2<f32>(wall_u, wall_v);

    // Crisp tactile triplanar stucco mottling + horizontal masonry courses (tight fwidth anti-aliasing).
    let aa_grain = 1.0 - smoothstep(0.14, 0.65, footprint_m);
    let mottle_broad = facade_noise2d(wall_p * 0.48 + vec2<f32>(4.7, 19.3)) - 0.5;
    let grain_coarse = facade_noise2d(wall_p * 1.95) - 0.5;
    var height = mottle_broad * 0.42 + grain_coarse * 0.36;
    var grain = mottle_broad * 0.56 + grain_coarse * 0.44;
//!if QUALITY_TIER >= 1
    let grain_fine = facade_noise2d(wall_p * 6.2 + vec2<f32>(13.1, 7.4)) - 0.5;
    let course_wave = sin(wall_v * 6.8 + mottle_broad * 1.2);
    let course_groove = (smoothstep(-0.85, -0.45, course_wave) - 1.0) * 0.22;
    grain = grain + grain_fine * 0.40 + course_groove;
    height = height + grain_fine * 0.22 + course_groove * 0.65;
//!endif
    let grain_mul = 1.0 + grain * grain_strength * aa_grain;
    let mottle_hue = mix(
        vec3<f32>(0.93, 0.90, 0.86),
        vec3<f32>(1.06, 1.03, 0.98),
        clamp(mottle_broad + 0.5, 0.0, 1.0),
    );

    // Strong grounding vertical AO near y = 0.0 (down to 0.58) plus under-eave rain-runoff streaks.
    let h_above = max(world_pos.y, 0.0);
    let wall_weight = 1.0 - smoothstep(0.62, 0.94, abs(n.y));
    let ground_band = 1.0 - smoothstep(0.0, ao_height, h_above);
    let eave_runoff = smoothstep(3.6, 5.5, h_above) * (1.0 - smoothstep(5.5, 6.4, h_above)) * wall_weight;
    let streak_n = facade_noise2d(vec2<f32>(wall_u * 2.85, wall_v * 0.34 + 3.7));
    let blotch_n = facade_noise2d(wall_p * 0.62 + vec2<f32>(29.2, 11.8));
    let eave_ao = 1.0 - eave_runoff * smoothstep(0.32, 0.82, streak_n) * 0.20 * aa_grain;
    // Subtle asymmetric top-of-story / under-cornice & window-sill horizontal crevice AO (~1.15 m cadence).
    let story_angle = wall_v * (3.14159265 / 1.15);
    let story_s = sin(story_angle);
    let story_c = cos(story_angle);
    let inv_story = 1.0 - abs(story_s);
    let under_ledge = inv_story * inv_story * (1.0 - smoothstep(-0.55, 0.15, story_s * story_c));
    let cornice_ao = 1.0 - under_ledge * 0.15 * wall_weight * smoothstep(0.45, 0.95, h_above) * aa_grain;
    let ao_ground = clamp((1.0 - ground_band * ao_strength * (0.38 + 0.62 * wall_weight)) * eave_ao, 0.58, 1.0);

    // Gentle maintenance-driven weathering & vertical rain-runoff streaks.
    let lower_grime = (1.0 - smoothstep(0.0, 3.8, h_above)) * 0.58 + 0.42;
    let streak_mask = smoothstep(0.38, 0.84, streak_n * 0.62 + blotch_n * 0.38) * wall_weight;
    let grime_amt = clamp(grime * lower_grime * (0.38 + 0.62 * streak_mask * streak_gain), 0.0, 0.52);

    // Subtle warm-key / cool-fill directional hemisphere bias.
    let warm_dir = normalize(vec3<f32>(0.55, 0.68, 0.48));
    let hemi_t = clamp(dot(n, warm_dir) * 0.5 + 0.5, 0.0, 1.0);
    let warm_rgb = max(facade.warm_fill_color.rgb, vec3<f32>(0.5));
    let cool_rgb = max(facade.cool_fill_color.rgb, vec3<f32>(0.5));
    let hemi_tint = mix(vec3<f32>(1.0, 1.0, 1.0), mix(cool_rgb, warm_rgb, hemi_t), hemi_strength);

    // Rain wetness darkens porous plaster/brick and lowers roughness for crisp wet sheen.
    let up_exposure = clamp(n.y * 0.68 + 0.48, 0.22, 1.0);
    let wet_patch = smoothstep(0.24, 0.76, streak_n * 0.55 + (1.0 - blotch_n) * 0.45);
    let wet_local = wetness * up_exposure * (0.55 + 0.45 * wet_patch);
    let wet_darken = 1.0 - wet_local * 0.28;

    // Slight warm-ochre weathering / soft moss patina on upward-facing flat ledges (n.y > 0.75).
    let ledge_mask = smoothstep(0.75, 0.94, n.y);
    let patina_n = facade_noise2d(world_pos.xz * 2.15 + vec2<f32>(7.3, 41.9));
    let patina_col = mix(
        vec3<f32>(0.92, 0.86, 0.72),
        vec3<f32>(0.80, 0.84, 0.70),
        smoothstep(0.55, 0.88, patina_n),
    );
    let patina_tint = mix(vec3<f32>(1.0, 1.0, 1.0), patina_col, ledge_mask * (0.28 + 0.34 * patina_n) * aa_grain);

    let grime_tint = mix(vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(0.60, 0.58, 0.54), grime_amt);
    let albedo_mul = hemi_tint * mottle_hue * lot_hue * grime_tint * patina_tint * (grain_mul * lot_lum * wet_darken * (1.0 - extra_dark));

    let rough_var = (mottle_broad * 0.36 + grain * 0.14) * aa_grain;
    let rough_grime = clamp(base_roughness + grime_amt * 0.10 - rough_var, max(rough_floor, 0.44), 0.96);
    let rough_wet = mix(rough_grime, max(rough_floor * 0.72, 0.16), wet_local * 0.86);

    let sel_emissive = vec3<f32>(0.24, 0.18, 0.04) * sel_glow;

    var out: FacadeMod;
    out.albedo_mul = clamp(albedo_mul, vec3<f32>(0.32, 0.32, 0.32), vec3<f32>(1.28, 1.28, 1.28));
    out.ao_mul = clamp(ao_ground * cornice_ao * (1.0 - grime_amt * 0.22), 0.42, 1.0);
    out.roughness_target = clamp(rough_wet, 0.08, 0.98);
    out.emissive_add = sel_emissive;
    out.height = height;
    // Gentle micro-bump complement so 512x512 Scharr normal maps carry crisp brick/stucco relief.
    out.bump_weight = 0.068 * aa_grain * wall_weight;
    out.desaturate = clamp(facade.style_params.x, 0.0, 1.0);
    out.sat_boost = clamp(facade.style_params.y, 0.5, 1.5);
    return out;
}

//!if BEVY_PBR
@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    let wp = vertex_output.world_position.xyz;
    let dpdx_p = dpdx(wp);
    let dpdy_p = dpdy(wp);
    let fw = max(max(fwidth(wp.x), fwidth(wp.y)), fwidth(wp.z));
    var pbr_input = pbr_input_from_standard_material(vertex_output, is_front);
    let mod_out = facade_eval(wp, pbr_input.world_normal, pbr_input.material.perceptual_roughness, fw);
    let dh_dx = dpdx(mod_out.height);
    let dh_dy = dpdy(mod_out.height);
    pbr_input.N = facade_perturb_normal(pbr_input.N, dpdx_p, dpdy_p, dh_dx, dh_dy, mod_out.bump_weight);
    var rgb = pbr_input.material.base_color.rgb * mod_out.albedo_mul;
    let luma_pre = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
    rgb = max(mix(vec3<f32>(luma_pre), rgb, mod_out.sat_boost), vec3<f32>(0.0));
    let luma = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
    rgb = mix(rgb, vec3<f32>(luma) * vec3<f32>(0.97, 0.96, 0.98), mod_out.desaturate);
    pbr_input.material.base_color = vec4<f32>(rgb, pbr_input.material.base_color.a);
    pbr_input.diffuse_occlusion = pbr_input.diffuse_occlusion * mod_out.ao_mul;
    pbr_input.material.perceptual_roughness = mod_out.roughness_target;
    pbr_input.material.emissive = vec4<f32>(
        pbr_input.material.emissive.rgb + mod_out.emissive_add,
        pbr_input.material.emissive.a,
    );

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
//!else
@fragment
fn fragment(vertex_output: VertexOutput) -> FragmentOutput {
    let wp = vertex_output.world_position.xyz;
    let dpdx_p = dpdx(wp);
    let dpdy_p = dpdy(wp);
    let fw = max(max(fwidth(wp.x), fwidth(wp.y)), fwidth(wp.z));
    let mod_out = facade_eval(wp, vertex_output.world_normal, 0.85, fw);
    let dh_dx = dpdx(mod_out.height);
    let dh_dy = dpdy(mod_out.height);
    let n = facade_perturb_normal(
        facade_safe_normalize(vertex_output.world_normal, vec3<f32>(0.0, 1.0, 0.0)),
        dpdx_p,
        dpdy_p,
        dh_dx,
        dh_dy,
        mod_out.bump_weight,
    );
    let sun_dir = normalize(vec3<f32>(0.55, 0.72, 0.42));
    let ndotl = max(dot(n, sun_dir), 0.0);
    let base_plaster = vec3<f32>(0.76, 0.62, 0.44);
    var rgb = base_plaster * mod_out.albedo_mul;
    let luma_pre = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
    rgb = max(mix(vec3<f32>(luma_pre), rgb, mod_out.sat_boost), vec3<f32>(0.0));
    let luma = dot(rgb, vec3<f32>(0.299, 0.587, 0.114));
    rgb = mix(rgb, vec3<f32>(luma) * vec3<f32>(0.97, 0.96, 0.98), mod_out.desaturate);
    let lit = rgb * (0.30 * mod_out.ao_mul + 0.70 * ndotl) + mod_out.emissive_add;
    var out: FragmentOutput;
    out.color = vec4<f32>(max(lit, vec3<f32>(0.0)), 1.0);
    return out;
}
//!endif
