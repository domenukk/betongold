/*! ---
name: berlin_window
description: Real 3D Interior Parallax Mapping (ray-box room) MaterialExtension for Berlin apartment, club, and penthouse windows with curtains, Venetian blinds, pendant ceiling lamps, TV flicker, per-room palette variation, and Fresnel sky/sun glass reflection (WebGPU + WebGL2 + Lavapipe safe, 1 uniform buffer, 0 extra textures)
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

// 16-byte-aligned uniform block (96 bytes = 6 x vec4<f32>). Zero extra textures/samplers.
struct BerlinWindowUniforms {
    // x: base lit flag [0, 1], y: night factor [0, 1], z: kind (0=dark, 1=lit, 2=club, 3=glass_crown), w: elapsed time (s)
    lit_params: vec4<f32>,
    // rgb: warm honey-amber interior lamp post-exposure linear RGB, w: room depth ratio (~0.9)
    warm_lamp_color: vec4<f32>,
    // rgb: reflected horizon sky linear tint, w: Fresnel strength
    sky_horizon_color: vec4<f32>,
    // rgb: reflected zenith sky linear tint, w: sun specular glint strength
    sky_zenith_color: vec4<f32>,
    // xyz: unit sun/moon direction, w: rain wetness/streak factor [0, 1]
    sun_dir_rain: vec4<f32>,
    // rgb: club magenta-amber interior tint, w: TV-blue room fraction [0, 0.35]
    club_tint_tv: vec4<f32>,
};

@group(3) @binding(100)
var<uniform> win: BerlinWindowUniforms;

struct WindowEval {
    albedo: vec3<f32>,
    emissive: vec3<f32>,
    roughness: f32,
};

fn win_hash21(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(0.1031, 0.1030));
    let r = q + dot(q, q.yx + 33.33);
    return fract((r.x + r.y) * r.x);
}

fn win_hash31(p: vec3<f32>) -> f32 {
    let q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yxz + 33.33);
    return fract((r.x + r.y) * r.z);
}

fn win_safe_normalize(v: vec3<f32>, fallback: vec3<f32>) -> vec3<f32> {
    let len_sq = dot(v, v);
    let safe_len = select(1.0, sqrt(len_sq), len_sq > 1.0e-6);
    return select(fallback, v / safe_len, len_sq > 1.0e-6);
}

fn win_eval(
    world_pos: vec3<f32>,
    world_normal: vec3<f32>,
    raw_uv: vec2<f32>,
    view_dir: vec3<f32>,
    footprint_m: f32,
) -> WindowEval {
    let n = win_safe_normalize(world_normal, vec3<f32>(0.0, 0.0, 1.0));
    let aa_detail = 1.0 - smoothstep(0.06, 0.24, footprint_m);
    let aa_mullion = 1.0 - smoothstep(0.04, 0.18, footprint_m);
    let base_lit = clamp(win.lit_params.x, 0.0, 1.0);
    let night_f = clamp(win.lit_params.y, 0.0, 1.0);
    let kind = win.lit_params.z;
    let time_s = win.lit_params.w;
    let depth = clamp(win.warm_lamp_color.w, 0.35, 1.6);
    let fresnel_gain = clamp(win.sky_horizon_color.w, 0.0, 1.8);
    let glint_gain = clamp(win.sky_zenith_color.w, 0.0, 2.0);
    let tv_frac = clamp(win.club_tint_tv.w, 0.0, 0.35);

    // Orthonormal window-pane basis (zero vertex tangent requirement).
    let ref_up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(n.y) > 0.92);
    let tangent = win_safe_normalize(cross(ref_up, n), vec3<f32>(1.0, 0.0, 0.0));
    let bitangent = win_safe_normalize(cross(n, tangent), vec3<f32>(0.0, 1.0, 0.0));

    // Per-pane room seed from world coordinates so adjacent panes vary organically.
    let room_cell = floor(world_pos * vec3<f32>(1.25, 0.92, 1.25) + vec3<f32>(0.13, 0.07, 0.29));
    let r1 = win_hash31(room_cell);
    let r2 = win_hash31(room_cell + vec3<f32>(17.1, 3.7, 9.2));
    let r3 = win_hash31(room_cell + vec3<f32>(5.4, 23.8, 14.6));
    let r4 = win_hash31(room_cell + vec3<f32>(31.2, 11.3, 2.5));

    // Local pane UV in [0, 1].
    let uv = clamp(fract(raw_uv), vec2<f32>(0.002), vec2<f32>(0.998));

    // Ray pointing INTO the room from the camera in pane-local tangent space (+z = into room).
    let ray_w = -view_dir;
    let vx = dot(ray_w, tangent);
    let vy = dot(ray_w, bitangent);
    let vz = max(dot(ray_w, -n), 0.14);

    let safe_vx = select(vx, select(-1.0e-4, 1.0e-4, vx >= 0.0), abs(vx) < 1.0e-4);
    let safe_vy = select(vy, select(-1.0e-4, 1.0e-4, vy >= 0.0), abs(vy) < 1.0e-4);
    let px = uv.x - 0.5;
    let py = uv.y - 0.5;
    let tx = (select(-0.5, 0.5, vx >= 0.0) - px) / safe_vx;
    let ty = (select(-0.5, 0.5, vy >= 0.0) - py) / safe_vy;
    let tz = depth / vz;
    let t_hit = min(min(tx, ty), tz);

    let hit_x = clamp(px + vx * t_hit, -0.5, 0.5);
    let hit_y = clamp(py + vy * t_hit, -0.5, 0.5);
    let hit_z = clamp(vz * t_hit / depth, 0.0, 1.0);

    let is_back = tz <= min(tx, ty) + 0.002;
    let is_ceil = !is_back && ty <= tx && vy > 0.0;
    let is_floor = !is_back && ty <= tx && vy <= 0.0;

    // Distinct warm European apartment interior wall & floor palettes.
    let wall_a = vec3<f32>(0.74, 0.68, 0.58); // warm cream plaster
    let wall_b = vec3<f32>(0.62, 0.67, 0.60); // muted sage Altbau wall
    let wall_c = vec3<f32>(0.76, 0.64, 0.50); // warm ochre plaster
    let wall_d = vec3<f32>(0.58, 0.54, 0.56); // soft dove-mauve
    let wall_base = mix(mix(wall_a, wall_b, r1), mix(wall_c, wall_d, r2), step(0.5, r3));
    let ceil_base = vec3<f32>(0.84, 0.80, 0.72);
    let floor_base = mix(vec3<f32>(0.34, 0.24, 0.16), vec3<f32>(0.46, 0.34, 0.22), r4);

    // Subtle interior furniture/bookshelf/picture silhouette on back & side walls.
    var surf_col = wall_base * 0.78;
    var lamp_glow = 0.0;
    if (is_back) {
        let bx = hit_x + 0.5;
        let by = hit_y + 0.5;
        let shelf = step(0.18, by) * step(by, 0.76) * step(0.08, fract(by * 5.0));
        let books = step(0.55, r1) * shelf * (0.68 + 0.32 * win_hash21(vec2<f32>(floor(bx * 12.0), floor(by * 5.0))));
        let frame_m = smoothstep(0.32, 0.35, bx) * (1.0 - smoothstep(0.65, 0.68, bx))
            * smoothstep(0.46, 0.49, by) * (1.0 - smoothstep(0.76, 0.79, by)) * step(r1, 0.55);
        surf_col = wall_base * mix(1.0, 0.74, books) * mix(1.0, 0.56, frame_m);
        // Warm glow pool on back wall from recessed interior lamp.
        let d_lamp = length(vec2<f32>(hit_x, hit_y - 0.18));
        lamp_glow = exp(-d_lamp * d_lamp * 3.2) * 0.45;
    } else if (is_ceil) {
        let dc = length(vec2<f32>(hit_x, hit_z - 0.48));
        let pendant = exp(-dc * dc * 22.0);
        surf_col = ceil_base;
        lamp_glow = pendant * 1.45;
        // Modern linear ceiling strip on GlassCrown lofts/offices.
        if (kind > 2.5) {
            let strip = smoothstep(0.12, 0.02, abs(hit_z - 0.45)) * smoothstep(0.42, 0.20, abs(hit_x));
            lamp_glow = max(lamp_glow, strip * 1.35);
        }
    } else if (is_floor) {
        surf_col = floor_base;
    } else {
        // Side wall subtle baseboard & height gradient.
        surf_col = wall_base * mix(0.62, 0.92, hit_y + 0.5);
    }

    // Soft room-depth & corner AO (makes the room genuinely read as deep 3D space!).
    let corner_x = 1.0 - smoothstep(0.28, 0.50, abs(hit_x)) * 0.36;
    let corner_y = 1.0 - smoothstep(0.28, 0.50, abs(hit_y)) * 0.32;
    let depth_ao = mix(1.0, 0.58, hit_z);
    let room_ao = corner_x * corner_y * depth_ao;

    // Determine effective lit intensity per room (organic variation across WindowLit & WindowDark).
    var is_club = kind > 1.5 && kind < 2.5;
    var is_crown = kind > 2.5;
    var room_lit = 0.0;
    if (is_club) {
        room_lit = mix(0.32, 1.15, night_f);
    } else if (is_crown) {
        let office_on = smoothstep(0.38, 0.52, r2 + night_f * 0.22);
        room_lit = office_on * mix(0.14, 0.78, night_f) * (0.65 + 0.35 * r3);
    } else if (base_lit > 0.5) {
        let occ = smoothstep(0.08, 0.22, r4);
        room_lit = occ * mix(0.20, 1.08, night_f) * (0.62 + 0.48 * r2);
    } else {
        // WindowDark: subtle ~24% softly lit occupied rooms at night for living city realism.
        let cozy_on = step(0.76, r2) * night_f;
        room_lit = cozy_on * (0.42 + 0.42 * r3);
    }

    // Warm honey-amber lamp color vs ~16% cool TV-blue flicker tint at night vs club magenta.
    let is_tv = step(1.0 - tv_frac, r3) * step(0.5, night_f) * select(0.0, 1.0, !is_club);
    let tv_flicker = 0.85 + 0.15 * sin(time_s * 6.4 + r1 * 21.0) * cos(time_s * 3.7 + r4 * 13.0);
    let warm_tint = mix(
        win.warm_lamp_color.rgb * vec3<f32>(1.05, 0.88, 0.72),
        win.warm_lamp_color.rgb * vec3<f32>(0.96, 1.08, 1.18),
        r1,
    );
    let tv_tint = vec3<f32>(0.52, 0.86, 1.55) * tv_flicker * 0.65;
    let club_pulse = 0.82 + 0.18 * sin(time_s * 3.8 + r2 * 9.0);
    let light_col = select(
        mix(warm_tint, tv_tint, is_tv),
        win.club_tint_tv.rgb * club_pulse,
        is_club,
    );

    let unlit_interior = surf_col * room_ao * mix(0.028, 0.010, night_f) * (0.25 + 0.75 * aa_detail);
    let lit_interior = surf_col * room_ao * light_col * (0.42 + lamp_glow) * room_lit;

    // Sheer pleated curtains along left/right edges or subtle Venetian blinds near top.
    var interior_emissive = lit_interior;
    var interior_base = unlit_interior;
//!if QUALITY_TIER >= 1
    let edge_x = min(uv.x, 1.0 - uv.x);
    let curtain_w = mix(0.06, 0.22, r4) * select(1.0, 0.25, is_crown || is_club);
    let pleat = 0.78 + 0.22 * sin(uv.x * 58.0 + r1 * 12.0);
    let curtain_m = (1.0 - smoothstep(curtain_w * 0.7, curtain_w, edge_x)) * 0.68;
    let blind_m = step(0.76, r1) * smoothstep(0.58, 0.66, uv.y) * (0.5 + 0.5 * sin(uv.y * 85.0)) * 0.50;
    let drape_m = clamp(max(curtain_m, blind_m) * aa_detail, 0.0, 0.74);
    let curtain_col = mix(vec3<f32>(0.68, 0.65, 0.58), vec3<f32>(0.56, 0.46, 0.40), r2) * pleat;
    // Keep daytime unlit curtains deep inside shaded glass so windows never read milky gray-beige!
    interior_base = mix(interior_base, curtain_col * mix(0.045, 0.018, night_f), drape_m);
    interior_emissive = mix(interior_emissive, curtain_col * light_col * room_lit * 0.52, drape_m * 0.68);
//!endif

    // Subtle thin dark-iron window sash mullion rim + classic Berlin Sprossenfenster crossbars.
    let edge_uv = min(min(uv.x, 1.0 - uv.x), min(uv.y, 1.0 - uv.y));
    let rim_mask = 1.0 - smoothstep(0.015, 0.045, edge_uv);
    let mid_x = 1.0 - smoothstep(0.014, 0.032, abs(uv.x - 0.5));
    let transom_y = 1.0 - smoothstep(0.014, 0.032, abs(uv.y - 0.68));
    let is_res = select(0.0, 1.0, kind < 1.5);
    let frame_mask = clamp(max(rim_mask * (0.35 + 0.65 * aa_detail), max(mid_x, transom_y) * is_res * 0.82 * aa_mullion), 0.0, 1.0);

    // Crisp outer glass Schlick Fresnel reflecting deep navy-slate sky gradient (glossy architectural glass!).
    let ndotv = clamp(dot(n, view_dir), 0.0, 1.0);
    let f0 = select(0.045, 0.095, is_crown);
    let fresnel_raw = f0 + (1.0 - f0) * pow(1.0 - ndotv, 3.6);
    let fresnel = fresnel_raw * fresnel_gain;
    let refl_dir = reflect(-view_dir, n);
    let sky_t = clamp(refl_dir.y * 1.45, 0.0, 1.0);
    let day_navy_lo = vec3<f32>(0.028, 0.062, 0.12);
    let day_navy_hi = vec3<f32>(0.26, 0.38, 0.56);
    let day_sky_refl = mix(day_navy_lo, day_navy_hi, smoothstep(0.0, 0.85, fresnel_raw + sky_t * 0.35));
    let night_sky_refl = vec3<f32>(0.02, 0.04, 0.08);
    let env_refl = mix(day_sky_refl, night_sky_refl, night_f);

    let sun_dir = win_safe_normalize(win.sun_dir_rain.xyz, vec3<f32>(0.45, 0.72, 0.5));
    let half_v = win_safe_normalize(sun_dir + view_dir, n);
    let ndoth = clamp(dot(n, half_v), 0.0, 1.0);
    let sun_spec = pow(ndoth, 180.0) * glint_gain * 0.88 * (1.0 - night_f * 0.75);

    let glass_tint = select(vec3<f32>(0.018, 0.032, 0.052), vec3<f32>(0.022, 0.052, 0.078), is_crown);
    let glass_refl = (env_refl * (0.55 + fresnel * 1.15) + vec3<f32>(1.0, 0.96, 0.88) * sun_spec) * (1.0 - frame_mask * 0.85);
    let final_emissive = mix(interior_emissive * (1.0 - fresnel * 0.35) + glass_refl, vec3<f32>(0.0), frame_mask * 0.80);
    let final_albedo = mix(glass_tint + interior_base, vec3<f32>(0.025, 0.030, 0.038), frame_mask);

    var out: WindowEval;
    out.albedo = clamp(final_albedo, vec3<f32>(0.02), vec3<f32>(0.90));
    out.emissive = min(max(final_emissive, vec3<f32>(0.0)), vec3<f32>(5.8));
    out.roughness = mix(select(0.07, 0.04, is_crown), 0.45, frame_mask);
    return out;
}

//!if BEVY_PBR
@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(vertex_output, is_front);
    let view_dir = win_safe_normalize(pbr_input.V, vec3<f32>(0.0, 0.0, 1.0));
    var uv = fract(vertex_output.world_position.xy * 1.15);
    @if(VERTEX_UVS_A) {
        uv = vertex_output.uv;
    }
    let wp = vertex_output.world_position.xyz;
    let fw = max(max(fwidth(wp.x), fwidth(wp.y)), fwidth(wp.z));
    let eval = win_eval(wp, pbr_input.world_normal, uv, view_dir, fw);
    pbr_input.material.base_color = vec4<f32>(eval.albedo, 1.0);
    pbr_input.material.perceptual_roughness = eval.roughness;
    pbr_input.material.metallic = 0.08;
    pbr_input.material.reflectance = vec3<f32>(0.72);
    // alpha = 0.0 keeps emissive in predictable post-exposure linear HDR space.
    pbr_input.material.emissive = vec4<f32>(eval.emissive, 0.0);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
//!else
@fragment
fn fragment(vertex_output: VertexOutput) -> FragmentOutput {
    let wp = vertex_output.world_position.xyz;
    let view_dir = win_safe_normalize(
        vec3<f32>(29.0, 10.5, 42.0) - wp,
        vec3<f32>(0.0, 0.0, 1.0),
    );
    let fw = max(max(fwidth(wp.x), fwidth(wp.y)), fwidth(wp.z));
    let eval = win_eval(wp, vertex_output.world_normal, vertex_output.uv, view_dir, fw);
    let lit = eval.albedo * 0.25 + eval.emissive;
    var out: FragmentOutput;
    out.color = vec4<f32>(max(lit, vec3<f32>(0.0)), 1.0);
    return out;
}
//!endif
