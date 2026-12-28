/*! ---
name: berlin_ground
description: Berlin diorama terrain, sidewalk, asphalt road, park turf, and outer horizon apron MaterialExtension with pure fwidth analytical anti-aliasing (no dist_center cutoff), Mikkelsen screen-space micro-bump perturbation, rich warm/cool analytical rain puddle reflections (zero white O-rings), soft heatmap tint, and luminous horizon fade (WebGPU + WebGL2 + Lavapipe safe)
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
struct BerlinGroundUniforms {
    // x: rain wetness [0, 1], y: puddle coverage [0, 1],
    // z: surface kind (0=asphalt, 1=sidewalk/sandstone, 2=park grass, 3=horizon apron), w: elapsed time (s)
    weather_params: vec4<f32>,
    // x: micro-variation strength, y: curb relief edge darkening, z: tile size (m), w: playable extent (m)
    detail_params: vec4<f32>,
    // rgb: global subtle heatmap tint (linear), w: heatmap tint blend [0, 0.5]
    heatmap_tint: vec4<f32>,
    // rgb: reflected sky tint inside wet puddles (linear), w: puddle sheen gain
    puddle_sky_color: vec4<f32>,
    // rgb: horizon atmosphere fade color (linear), w: distance fade start (m)
    fog_fade_color: vec4<f32>,
};

@group(3) @binding(100)
var<uniform> ground: BerlinGroundUniforms;

struct GroundMod {
    albedo_mul: vec3<f32>,
    roughness_target: f32,
    emissive_add: vec3<f32>,
    heatmap_mix: f32,
    heatmap_rgb: vec3<f32>,
    horizon_fade: f32,
    horizon_rgb: vec3<f32>,
    height: f32,
    bump_weight: f32,
    puddle_mask: f32,
    ripple_normal: vec3<f32>,
};

fn ground_hash21(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn ground_noise2d(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = ground_hash21(i);
    let b = ground_hash21(i + vec2<f32>(1.0, 0.0));
    let c = ground_hash21(i + vec2<f32>(0.0, 1.0));
    let d = ground_hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn ground_safe_normalize(v: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    let len_sq = dot(v, v);
    let safe_len = select(1.0, sqrt(len_sq), len_sq > 1.0e-6);
    return select(fallback, v / safe_len, len_sq > 1.0e-6);
}

fn ground_perturb_normal(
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
    let surf_grad = sign(det) * (dh_dx * r1 + dh_dy * r2) / max(abs_det, 1.0e-6);
    let perturbed = ground_safe_normalize(n - clamp(surf_grad * scale, vec3<f32>(-0.28), vec3<f32>(0.28)), n);
    return select(n, perturbed, abs_det > 1.0e-8);
}

struct FlagstoneSample {
    albedo_delta: f32,
    height: f32,
};

fn ground_eval_flagstone(xz: vec2<f32>) -> FlagstoneSample {
    // Classic Berlin granite sidewalk flagging (~0.85 m slabs) with crisp mortar joint darkening.
    let scaled = xz * 1.18;
    let row = floor(scaled.y);
    let stagger = (row - floor(row * 0.5) * 2.0) * 0.5;
    let cell = vec2<f32>(floor(scaled.x + stagger), row);
    let local = vec2<f32>(fract(scaled.x + stagger), fract(scaled.y));
    let edge = min(min(local.x, 1.0 - local.x), min(local.y, 1.0 - local.y));
    let joint = smoothstep(0.02, 0.095, edge);
    let stone_var = ground_hash21(cell + vec2<f32>(5.3, 12.1)) - 0.5;
    var s: FlagstoneSample;
    s.albedo_delta = mix(-0.22, stone_var * 0.22, joint);
    s.height = mix(0.0, 0.85 + stone_var * 0.15, joint);
    return s;
}

fn ground_eval(world_pos: vec3<f32>, view_dir: vec3<f32>, base_roughness: f32, footprint_m: f32) -> GroundMod {
    let xz = world_pos.xz;
    let wetness = clamp(ground.weather_params.x, 0.0, 1.0);
    let puddle_cov = clamp(ground.weather_params.y, 0.0, 1.0);
    let kind = ground.weather_params.z;
    let time_s = ground.weather_params.w;
    let micro_gain = clamp(ground.detail_params.x, 0.0, 0.42);
    let tile_size = max(ground.detail_params.z, 1.0);
    let map_extent = max(ground.detail_params.w, 16.0);
    let center = vec2<f32>(map_extent * 0.5, map_extent * 0.5);
    let dist_center = length(xz - center);

    // Subtle macro tonal variation so real 512x512 cobble/asphalt/grass PBR plates are the hero!
    let fine_w = 1.0 - smoothstep(0.14, 0.68, footprint_m);
    let mid_w = 1.0 - smoothstep(0.28, 1.25, footprint_m);

    let n_macro = ground_noise2d(xz * 0.08 + vec2<f32>(2.3, 6.7)) - 0.5;
    let n_broad = ground_noise2d(xz * 0.24 + vec2<f32>(11.4, -4.2)) - 0.5;
    let n_mid = ground_noise2d(xz * 1.15 + vec2<f32>(7.1, 15.3)) - 0.5;
    var micro = (n_macro * 0.42 + n_broad * 0.36) * micro_gain * mid_w;
    var height = n_mid * 0.35 + n_broad * 0.25;
    var bump_w = 0.014 * fine_w;
    var tint_mul = vec3<f32>(1.0, 1.0, 1.0);

    if (kind < 0.5) {
        // Tactile asphalt wear patches + subtle tire-track lane polish.
        let lane_u = abs(fract(xz.x / tile_size) - 0.5);
        let lane_v = abs(fract(xz.y / tile_size) - 0.5);
        let rut = (1.0 - smoothstep(0.08, 0.22, abs(lane_u - 0.18)))
            + (1.0 - smoothstep(0.08, 0.22, abs(lane_v - 0.18)));
        micro = micro + n_broad * 0.10 - rut * 0.045 * mid_w;
        bump_w = 0.048 * fine_w;
    } else if (kind > 0.5 && kind < 1.5) {
        // Crisp Berlin granite Kleinsteinpflaster sidewalk relief & joint darkening.
        let fs = ground_eval_flagstone(xz);
        micro = micro + fs.albedo_delta * 0.36 * fine_w + n_broad * 0.08;
        height = fs.height * 0.65;
        bump_w = 0.056 * fine_w;
    } else if (kind > 1.5 && kind < 2.5) {
        // Soft sunlit moss/clover macro variation atop 512x512 tex_grass.
        let moss = ground_noise2d(xz * 0.16 + vec2<f32>(6.4, -12.1));
        micro = micro + (moss - 0.5) * 0.16;
        tint_mul = mix(vec3<f32>(0.88, 0.96, 0.86), vec3<f32>(1.10, 1.05, 0.88), smoothstep(0.24, 0.80, moss));
        bump_w = 0.010 * fine_w;
    } else if (kind >= 2.5) {
        // Seamless outer Berlin sandstone/cobble apron with gentle macro urban tone drift.
        let block_var = ground_noise2d(xz * 0.055 + vec2<f32>(19.1, 8.4)) - 0.5;
        micro = micro + block_var * 0.09;
        bump_w = 0.012 * fine_w;
    }

    let tile_uv = fract(xz / tile_size);
    let tile_edge = min(min(tile_uv.x, 1.0 - tile_uv.x), min(tile_uv.y, 1.0 - tile_uv.y));
    let in_grid = step(0.0, xz.x) * step(xz.x, map_extent) * step(0.0, xz.y) * step(xz.y, map_extent);
    let road_seam = (1.0 - smoothstep(0.0, 0.028, tile_edge)) * 0.06 * fine_w * select(0.0, 1.0, kind < 0.5);

    // Bold organic FBM standing rain puddles (zero cartoon white O-rings — subtle normal micro-ripple only!).
    let p_warp = vec2<f32>(
        ground_noise2d(xz * 0.22 + vec2<f32>(3.1, 9.4)) - 0.5,
        ground_noise2d(xz * 0.22 + vec2<f32>(-7.6, 5.2)) - 0.5,
    ) * 1.9;
    let puddle_noise = ground_noise2d((xz + p_warp) * 0.30 + vec2<f32>(21.4, -8.9)) * 0.62
        + ground_noise2d(xz * 0.78 + vec2<f32>(-5.2, 17.6)) * 0.38;
    let puddle_thresh = mix(0.92, 0.42, puddle_cov);
    let paved_weight = select(0.08, 1.0, kind < 1.5 || kind >= 2.5);
    let puddle_mask = smoothstep(puddle_thresh, puddle_thresh + 0.085, puddle_noise)
        * smoothstep(0.18, 0.45, wetness)
        * paved_weight;

    // Subtle rain-damp darkening: 0.66x damp, 0.46x in standing puddles.
    let wet_gate = smoothstep(0.15, 0.55, wetness) * paved_weight;
    let damp_mul = mix(1.0, 0.66, wet_gate);
    let puddle_mul = mix(damp_mul, 0.46, puddle_mask);

    let rough_dry = clamp(base_roughness - micro * 0.18, 0.44, 0.96);
    let rough_damp = mix(rough_dry, 0.28, wet_gate * 0.80);
    let rough_final = mix(rough_damp, 0.04, puddle_mask);

    // Ultra-subtle normal-only rain tremor inside mirror-flat puddles (no additive white rings!).
    var rx = 0.0;
    var rz = 0.0;
//!if QUALITY_TIER >= 1
    rx = (ground_noise2d(xz * 5.2 + vec2<f32>(time_s * 1.9, 1.3)) - 0.5) * 0.018;
    rz = (ground_noise2d(xz * 5.2 + vec2<f32>(-2.1, -time_s * 1.7)) - 0.5) * 0.018;
//!endif
    let ripple_n = ground_safe_normalize(vec3<f32>(rx, 1.0, rz), vec3<f32>(0.0, 1.0, 0.0));

    // Rich analytical puddle reflections: cool slate-blue twilight sky + warm amber streetlamp streaks.
    let ndotv = clamp(dot(ripple_n, view_dir), 0.0, 1.0);
    let puddle_fresnel = 0.07 + 0.93 * pow(1.0 - ndotv, 3.0);
    let refl_dir = reflect(-view_dir, ripple_n);
    let sky_tint = max(ground.puddle_sky_color.rgb, vec3<f32>(0.0));
    let sky_grad = mix(sky_tint * 1.25, sky_tint * 0.45, clamp(refl_dir.y * 1.8, 0.0, 1.0));
    let sheen_gain = clamp(ground.puddle_sky_color.w, 0.0, 2.2);

    // Warm golden vertical streak reflections from adjacent Berlin facades & streetlamps.
    let streak_a = ground_noise2d(vec2<f32>(xz.x * 0.45 + rx * 4.0, xz.y * 1.85));
    let streak_b = ground_noise2d(vec2<f32>(xz.x * 1.85, xz.y * 0.45 + rz * 4.0));
    let streak = smoothstep(0.52, 0.90, max(streak_a, streak_b));
    let warm_refl = vec3<f32>(1.00, 0.58, 0.18) * (streak * puddle_mask * (0.50 + 0.55 * puddle_fresnel));
    let puddle_raw = (sky_grad * puddle_mask * puddle_fresnel * 0.72 + warm_refl * 0.68) * sheen_gain;
    let puddle_emissive = puddle_raw / (vec3<f32>(1.0) + puddle_raw * 0.95);

    let fade_start = max(ground.fog_fade_color.w, 95.0);
    let horizon_fade = smoothstep(fade_start, fade_start + 180.0, dist_center);

    var out: GroundMod;
    out.albedo_mul = clamp(
        tint_mul * ((1.0 + micro - road_seam) * puddle_mul),
        vec3<f32>(0.24, 0.24, 0.24),
        vec3<f32>(1.26, 1.26, 1.26),
    );
    out.roughness_target = clamp(rough_final, 0.04, 0.98);
    out.emissive_add = puddle_emissive;
    out.heatmap_mix = clamp(ground.heatmap_tint.w, 0.0, 0.45) * in_grid;
    out.heatmap_rgb = max(ground.heatmap_tint.rgb, vec3<f32>(0.0));
    out.horizon_fade = horizon_fade;
    out.horizon_rgb = max(ground.fog_fade_color.rgb, vec3<f32>(0.0));
    out.height = height;
    out.bump_weight = bump_w * (1.0 - puddle_mask);
    out.puddle_mask = puddle_mask;
    out.ripple_normal = ripple_n;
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
    let fw = max(fwidth(wp.x), fwidth(wp.z));
    var pbr_input = pbr_input_from_standard_material(vertex_output, is_front);
    let view_dir = ground_safe_normalize(pbr_input.V, vec3<f32>(0.0, 1.0, 0.0));
    let mod_out = ground_eval(wp, view_dir, pbr_input.material.perceptual_roughness, fw);
    let dh_dx = dpdx(mod_out.height);
    let dh_dy = dpdy(mod_out.height);
    let dry_n = ground_perturb_normal(pbr_input.N, dpdx_p, dpdy_p, dh_dx, dh_dy, mod_out.bump_weight);
    pbr_input.N = ground_safe_normalize(mix(dry_n, mod_out.ripple_normal, mod_out.puddle_mask), dry_n);

    var base_rgb = pbr_input.material.base_color.rgb * mod_out.albedo_mul;
    base_rgb = mix(base_rgb, mod_out.heatmap_rgb, mod_out.heatmap_mix);
    pbr_input.material.base_color = vec4<f32>(base_rgb, pbr_input.material.base_color.a);
    pbr_input.material.perceptual_roughness = mod_out.roughness_target;
    pbr_input.material.emissive = vec4<f32>(
        pbr_input.material.emissive.rgb + mod_out.emissive_add,
        0.0,
    );

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    out.color = vec4<f32>(
        mix(out.color.rgb, mod_out.horizon_rgb, mod_out.horizon_fade * 0.42),
        out.color.a,
    );
    return out;
}
//!else
@fragment
fn fragment(vertex_output: VertexOutput) -> FragmentOutput {
    let wp = vertex_output.world_position.xyz;
    let dpdx_p = dpdx(wp);
    let dpdy_p = dpdy(wp);
    let fw = max(fwidth(wp.x), fwidth(wp.z));
    let view_dir = ground_safe_normalize(vec3<f32>(52.0, 42.0, 56.0) - wp, vec3<f32>(0.0, 1.0, 0.0));
    let mod_out = ground_eval(wp, view_dir, 0.86, fw);
    let dh_dx = dpdx(mod_out.height);
    let dh_dy = dpdy(mod_out.height);
    let n = ground_perturb_normal(
        ground_safe_normalize(vertex_output.world_normal, vec3<f32>(0.0, 1.0, 0.0)),
        dpdx_p,
        dpdy_p,
        dh_dx,
        dh_dy,
        mod_out.bump_weight,
    );
    let sun_dir = normalize(vec3<f32>(0.55, 0.72, 0.42));
    let ndotl = max(dot(n, sun_dir), 0.0);
    let base_rgb = mix(vec3<f32>(0.24, 0.25, 0.27) * mod_out.albedo_mul, mod_out.heatmap_rgb, mod_out.heatmap_mix);
    let lit = base_rgb * (0.32 + 0.68 * ndotl) + mod_out.emissive_add;
    let final_rgb = mix(lit, mod_out.horizon_rgb, mod_out.horizon_fade * 0.42);
    var out: FragmentOutput;
    out.color = vec4<f32>(max(final_rgb, vec3<f32>(0.0)), 1.0);
    return out;
}
//!endif
