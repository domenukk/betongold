//! Smooth critically-damped `DioramaCamera` controller with `WASD`/arrow yaw-relative pan,
//! middle/right-drag orbit & pan (`> 5 px` threshold so short right-click still exits modal tool),
//! `Q`/`E` orbit, cursor-anchored scroll-wheel zoom (`12..115 m`), 3 camera presets, and exact
//! pose override for `betongold_capture` canonical `views.json` shots.

pub mod math;

use bevy::{
    anti_alias::smaa::{Smaa, SmaaPreset},
    camera::{
        Camera, Camera3d, ClearColorConfig, Exposure, Hdr, PerspectiveProjection, Projection,
        RenderTarget, ShadowLodOrigin,
    },
    core_pipeline::{
        prepass::{DepthPrepass, NormalPrepass},
        tonemapping::{DebandDither, Tonemapping},
    },
    ecs::system::SystemParam,
    image::Image,
    input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
    pbr::{
        DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion,
        ScreenSpaceAmbientOcclusionQualityLevel,
    },
    post_process::bloom::{Bloom, BloomPrefilter},
    prelude::*,
    render::{
        render_resource::{TextureFormat, TextureUsages},
        renderer::RenderDevice,
        settings::WgpuFeatures,
        view::{ColorGrading, Msaa, NoIndirectDrawing},
    },
    window::PrimaryWindow,
};
use bg_kernel::{CameraMode, GROUND_Y_M, LightingMood, WORLD_SIZE_M};

pub use math::{
    CAMERA_TARGET_MAX_XZ_M, CAMERA_TARGET_MIN_XZ_M, CameraModePreset, CameraPose,
    DEFAULT_CAMERA_FOV_DEG, DRAG_THRESHOLD_PX, ExactCameraPose, MAX_CAMERA_DISTANCE_M,
    MAX_CAMERA_PITCH_RAD, MIN_CAMERA_DISTANCE_M, MIN_CAMERA_PITCH_RAD, clamp_camera_target,
    shortest_angle_delta, transform_from_spherical, yaw_relative_pan_xz,
};

use crate::{
    config::{
        BetongoldRenderConfig, OffscreenRenderTarget, RenderBackend, exp_damp_alpha,
        u32_to_f32_clamped,
    },
    lighting::{LightingRuntimeState, preset_for_mood},
};

/// Margin (`px`) inside the window border that triggers desktop mouse edge-scrolling.
pub const EDGE_SCROLL_MARGIN_PX: f32 = 24.0;

/// Default hero camera target matching `views.json` `hero_kreuzkiez_day`.
const HERO_TARGET: Vec3 = Vec3::new(WORLD_SIZE_M * 0.5, 4.0, WORLD_SIZE_M * 0.5);

/// Marker component attached to the primary `Camera3d`.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct DioramaMainCamera;

/// Returns the canonical spherical framing preset for `mode`.
#[must_use]
pub const fn preset_for_camera_mode(mode: CameraMode) -> CameraModePreset {
    match mode {
        CameraMode::Tactical => CameraModePreset {
            yaw_rad: 0.695,
            pitch_rad: 0.885,
            distance_m: 49.0,
            fov_deg: 42.0,
            target_y_m: 4.0,
        },
        CameraMode::StreetDiorama => CameraModePreset {
            yaw_rad: 0.42,
            pitch_rad: 0.40,
            distance_m: 18.5,
            fov_deg: 38.0,
            target_y_m: 3.5,
        },
        CameraMode::Strategic => CameraModePreset {
            yaw_rad: 0.72,
            pitch_rad: 1.12,
            distance_m: 84.0,
            fov_deg: 46.0,
            target_y_m: 5.0,
        },
    }
}

/// Which mouse button currently drives camera pan/orbit drag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DragButton {
    /// No camera drag button held.
    #[default]
    None,
    /// Left mouse button held (pan if dragged `> 6 px` in non-paint modes, else select/act on release).
    Left,
    /// Middle mouse button held (pan).
    Middle,
    /// Right mouse button held (orbit if dragged `> 6 px`, else cancel tool on release).
    Right,
}

/// Active mouse drag tracking for distinguishing short clicks from camera orbit/pan.
#[derive(Debug, Clone, Copy, Default)]
pub struct DragTracker {
    /// Currently held drag button.
    pub button: DragButton,
    /// Accumulated pixel distance since the button was pressed.
    pub accumulated_px: f32,
    /// `true` once drag distance exceeded [`DRAG_THRESHOLD_PX`].
    pub engaged: bool,
    /// Set for one frame when the left mouse button was released without exceeding drag threshold.
    pub short_left_click: bool,
    /// Set for one frame when the right mouse button was released without exceeding drag threshold.
    pub short_right_click: bool,
}

/// Smooth critically-damped diorama camera controller resource.
#[derive(Resource, Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent orthogonal camera input, auto-zoom, and edge-scroll latch flags"
)]
pub struct DioramaCamera {
    /// Smoothed world-space look-at target (`m`).
    pub target: Vec3,
    /// Desired look-at target (`m`).
    pub desired_target: Vec3,
    /// Smoothed orbit yaw (`rad`).
    pub yaw: f32,
    /// Desired orbit yaw (`rad`).
    pub desired_yaw: f32,
    /// Smoothed pitch elevation (`rad`).
    pub pitch: f32,
    /// Desired pitch elevation (`rad`).
    pub desired_pitch: f32,
    /// Smoothed distance from target (`m`).
    pub distance: f32,
    /// Desired distance from target (`m`).
    pub desired_distance: f32,
    /// Smoothed vertical FOV (`deg`).
    pub fov_deg: f32,
    /// Desired vertical FOV (`deg`).
    pub desired_fov_deg: f32,
    /// Transient micro-shake amplitude (`m`, decays smoothly to `0.0`).
    pub shake_intensity: f32,
    /// Optional exact pose override (used by `betongold_capture` for `views.json` shots).
    pub exact_override: Option<ExactCameraPose>,
    /// Last applied preset mode.
    pub mode: CameraMode,
    /// Active mouse drag tracker.
    pub drag: DragTracker,
    /// Cached viewport width/height (`px`).
    pub viewport_px: Vec2,
    /// Cached aspect ratio (`width / height`).
    pub aspect_ratio: f32,
    /// When `true`, blocks keyboard/scroll camera input (e.g. during modal/loading curtain).
    pub input_blocked: bool,
    /// Set to `true` once the player manually scrolls the wheel (disables stage auto-zoom-out).
    pub manual_zoom_override: bool,
    /// Last observed `unlock_stage` used to trigger smooth auto-zoom-out on stage advancement.
    pub last_auto_zoom_stage: Option<u8>,
    /// Enables desktop mouse edge-scrolling near viewport borders (default `true`; web disables on touch).
    pub edge_scroll_enabled: bool,
    /// Armed once the cursor enters the safe interior (`>= 24 px` from all borders) while focused,
    /// preventing runaway scrolling when parked at `(0, 0)` on initial load or outside the window.
    pub cursor_seen_inside_safe_zone: bool,
}

impl Default for DioramaCamera {
    fn default() -> Self {
        let p = preset_for_camera_mode(CameraMode::Tactical);
        Self {
            target: HERO_TARGET,
            desired_target: HERO_TARGET,
            yaw: p.yaw_rad,
            desired_yaw: p.yaw_rad,
            pitch: p.pitch_rad,
            desired_pitch: p.pitch_rad,
            distance: p.distance_m,
            desired_distance: p.distance_m,
            fov_deg: p.fov_deg,
            desired_fov_deg: p.fov_deg,
            shake_intensity: 0.0,
            exact_override: None,
            mode: CameraMode::Tactical,
            drag: DragTracker::default(),
            viewport_px: Vec2::new(1280.0, 720.0),
            aspect_ratio: 1280.0 / 720.0,
            input_blocked: false,
            manual_zoom_override: false,
            last_auto_zoom_stage: None,
            edge_scroll_enabled: true,
            cursor_seen_inside_safe_zone: false,
        }
    }
}

impl DioramaCamera {
    /// Sets an exact camera position, look-at target, and vertical FOV (`deg`), bypassing damping.
    pub const fn set_exact_pose(&mut self, pos: Vec3, target: Vec3, fov_deg: f32) {
        self.exact_override = Some(ExactCameraPose::new(pos, target, fov_deg));
    }

    /// Clears any active exact pose override, returning to smooth interactive diorama framing.
    pub const fn clear_exact_pose(&mut self) {
        self.exact_override = None;
    }

    /// Transitions smoothly to the spherical framing preset for `mode`.
    pub fn apply_preset(&mut self, mode: CameraMode) {
        let p = preset_for_camera_mode(mode);
        self.mode = mode;
        self.exact_override = None;
        self.desired_yaw = p.yaw_rad;
        self.desired_pitch = p.pitch_rad;
        self.desired_distance = p.distance_m;
        self.desired_fov_deg = p.fov_deg;
        self.desired_target.y = p.target_y_m;
        self.desired_target = clamp_camera_target(self.desired_target);
    }

    /// Smoothly focuses the camera target on world coordinates `(world_x, world_z)`.
    pub fn focus_world(&mut self, world_x: f32, world_z: f32) {
        if world_x.is_finite() && world_z.is_finite() {
            self.exact_override = None;
            self.desired_target =
                clamp_camera_target(Vec3::new(world_x, self.desired_target.y, world_z));
        }
    }

    /// Sets a cozy, intimate Stage-1 framing centered on the starter house `(world_x, 2.5, world_z)`
    /// (`distance = 24.0 m`, `pitch = 0.72 rad`, `yaw = 0.62 rad`) and re-enables stage auto-zoom.
    pub fn focus_starter(&mut self, world_x: f32, world_z: f32) {
        if !world_x.is_finite() || !world_z.is_finite() {
            return;
        }
        self.mode = CameraMode::Tactical;
        self.exact_override = None;
        self.desired_target = clamp_camera_target(Vec3::new(world_x, 2.5, world_z));
        self.desired_distance = 24.0;
        self.desired_pitch = 0.72;
        self.desired_yaw = 0.62;
        self.desired_fov_deg = DEFAULT_CAMERA_FOV_DEG;
        self.manual_zoom_override = false;
        self.last_auto_zoom_stage = Some(1);
    }

    /// Smoothly nudges `desired_distance` outward as `unlock_stage` advances (`1 -> 2 -> 3 -> 4`)
    /// unless the player has manually zoomed with the scroll wheel or `exact_override` is active.
    pub fn sync_auto_zoom_for_stage(&mut self, unlock_stage: u8) {
        let Some(prev) = self.last_auto_zoom_stage else {
            self.last_auto_zoom_stage = Some(unlock_stage);
            return;
        };
        if unlock_stage <= prev {
            self.last_auto_zoom_stage = Some(unlock_stage);
            return;
        }
        self.last_auto_zoom_stage = Some(unlock_stage);
        if self.manual_zoom_override || self.exact_override.is_some() {
            return;
        }
        let target_dist = match unlock_stage {
            0 | 1 => 24.0,
            2 => 32.0,
            3 => 42.0,
            _ => 52.0,
        };
        self.desired_distance = self
            .desired_distance
            .max(target_dist)
            .clamp(MIN_CAMERA_DISTANCE_M, MAX_CAMERA_DISTANCE_M);
    }

    /// Pans the desired target horizontally relative to the current camera yaw.
    pub fn pan_relative(&mut self, right_m: f32, forward_m: f32) {
        if !right_m.is_finite() || !forward_m.is_finite() {
            return;
        }
        self.exact_override = None;
        let delta = yaw_relative_pan_xz(self.desired_yaw, right_m, forward_m);
        self.desired_target = clamp_camera_target(Vec3::new(
            self.desired_target.x + delta.x,
            self.desired_target.y,
            self.desired_target.z + delta.y,
        ));
    }

    /// Adjusts desired orbit yaw and pitch (`rad`).
    pub fn orbit_delta(&mut self, dyaw_rad: f32, dpitch_rad: f32) {
        if !dyaw_rad.is_finite() || !dpitch_rad.is_finite() {
            return;
        }
        self.exact_override = None;
        self.desired_yaw = (self.desired_yaw + dyaw_rad).rem_euclid(core::f32::consts::TAU);
        self.desired_pitch =
            (self.desired_pitch + dpitch_rad).clamp(MIN_CAMERA_PITCH_RAD, MAX_CAMERA_PITCH_RAD);
    }

    /// Zooms camera distance multiplicatively by `steps` (positive zooms in, negative zooms out).
    pub fn zoom_delta(&mut self, steps: f32) {
        if !steps.is_finite() || steps.abs() < 1.0e-5 {
            return;
        }
        self.exact_override = None;
        let factor = 0.88_f32.powf(steps.clamp(-6.0, 6.0));
        self.desired_distance =
            (self.desired_distance * factor).clamp(MIN_CAMERA_DISTANCE_M, MAX_CAMERA_DISTANCE_M);
    }

    /// Adds tactile transient camera shake (e.g. on `MergeBlock` or `Demolish`).
    pub fn add_shake(&mut self, amount: f32) {
        if amount.is_finite() && amount > 0.0 {
            self.shake_intensity = (self.shake_intensity + amount).clamp(0.0, 0.85);
        }
    }

    /// Resets the camera smoothly back to the establishing hero `Tactical` overview.
    pub fn reset(&mut self) {
        let p = preset_for_camera_mode(CameraMode::Tactical);
        self.mode = CameraMode::Tactical;
        self.exact_override = None;
        self.desired_target = HERO_TARGET;
        self.desired_yaw = p.yaw_rad;
        self.desired_pitch = p.pitch_rad;
        self.desired_distance = p.distance_m;
        self.desired_fov_deg = p.fov_deg;
    }

    /// Enables or disables desktop mouse edge-scrolling, disarming the safe-zone latch when off.
    pub const fn set_edge_scroll_enabled(&mut self, enabled: bool) {
        self.edge_scroll_enabled = enabled;
        if !enabled {
            self.cursor_seen_inside_safe_zone = false;
        }
    }

    /// Applies a named camera action dispatched from `bg_app::bg_camera_action`.
    pub fn apply_action(&mut self, action: &str, a: f32, b: f32) {
        match action {
            "pan" => self.pan_relative(a, b),
            "orbit" => self.orbit_delta(a, b),
            "zoom" => self.zoom_delta(a),
            "edge_scroll" => self.set_edge_scroll_enabled(a.is_finite() && a >= 0.5),
            "cycle_mode" => {
                let next = match self.mode {
                    CameraMode::Tactical => CameraMode::StreetDiorama,
                    CameraMode::StreetDiorama => CameraMode::Strategic,
                    CameraMode::Strategic => CameraMode::Tactical,
                };
                self.apply_preset(next);
            }
            "reset" => self.reset(),
            _ => {}
        }
    }
}

/// Returns `true` when the active [`RenderDevice`] supports `Rg11b10Ufloat` render attachments
/// required by Bevy `0.20` `Bloom`.
#[must_use]
pub fn supports_bloom_render_target(render_device: Option<&RenderDevice>) -> bool {
    render_device.is_some_and(|dev| {
        dev.features()
            .contains(WgpuFeatures::RG11B10UFLOAT_RENDERABLE)
    })
}

fn build_bloom_component(intensity: f32) -> Bloom {
    Bloom {
        intensity,
        low_frequency_boost: 0.42,
        low_frequency_boost_curvature: 0.72,
        high_pass_frequency: 0.85,
        prefilter: BloomPrefilter {
            threshold: 1.04,
            threshold_softness: 0.35,
        },
        ..Bloom::NATURAL
    }
}

/// Marker resource recording that the deferred async `RenderDevice` bloom capability check ran.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BloomCapabilityChecked(pub bool);

/// Spawns the primary [`DioramaMainCamera`] with `Msaa::Off`, `Tonemapping::AgX`, optional `Hdr`
/// + feature-gated `Bloom`, `DistanceFog`, and optional headless offscreen `RenderTarget::Image`.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
pub fn spawn_diorama_camera_system(
    mut commands: Commands<'_, '_>,
    config: Res<'_, BetongoldRenderConfig>,
    lighting: Res<'_, LightingRuntimeState>,
    render_device: Option<Res<'_, RenderDevice>>,
    mut rig: ResMut<'_, DioramaCamera>,
    mut images: ResMut<'_, Assets<Image>>,
) {
    let width = config.render_width.max(64);
    let height = config.render_height.max(64);
    let w_f = u32_to_f32_clamped(width);
    let h_f = u32_to_f32_clamped(height).max(1.0);
    rig.viewport_px = Vec2::new(w_f, h_f);
    rig.aspect_ratio = (w_f / h_f).clamp(0.35, 4.0);

    let preset = preset_for_mood(LightingMood::Midday, config.backend);
    let initial_tf =
        transform_from_spherical(rig.target, rig.yaw, rig.pitch, rig.distance, Vec3::ZERO);

    let projection = Projection::Perspective(PerspectiveProjection {
        fov: rig.fov_deg.to_radians(),
        aspect_ratio: rig.aspect_ratio,
        near: 0.25,
        far: 480.0,
        ..PerspectiveProjection::default()
    });

    let mut cam_cmd = commands.spawn((
        DioramaMainCamera,
        ShadowLodOrigin,
        Camera3d::default(),
        Camera {
            order: 0,
            clear_color: ClearColorConfig::Custom(preset.clear_color),
            ..Camera::default()
        },
        projection,
        initial_tf,
        Exposure {
            ev100: preset.exposure_ev100,
        },
        Tonemapping::AgX,
        DebandDither::Enabled,
        Msaa::Off,
        DistanceFog {
            color: preset.fog_color,
            falloff: FogFalloff::Linear {
                start: preset.fog_start_m,
                end: preset.fog_end_m,
            },
            ..DistanceFog::default()
        },
    ));

    if let Some(ibl) = &lighting.ibl {
        cam_cmd.insert(ibl.initial_env_light());
    }

    if config.backend.supports_hdr() {
        let mut grading = ColorGrading::default();
        grading.global.post_saturation = 1.08;
        grading.global.temperature = 0.015;
        grading.shadows.lift = 0.0;
        grading.highlights.gain = 1.02;
        cam_cmd.insert((
            Hdr,
            Smaa {
                preset: SmaaPreset::High,
            },
            grading,
        ));
        if config.enable_bloom && supports_bloom_render_target(render_device.as_deref()) {
            cam_cmd.insert(build_bloom_component(preset.bloom_intensity));
        }
    }

    // Bevy 0.20 SSAO requires storage textures unsupported on WebGL2 and WebGPU; enable on Vulkan.
    if config.backend == RenderBackend::NativeVulkanLavapipe {
        cam_cmd.insert((
            DepthPrepass,
            NormalPrepass,
            ScreenSpaceAmbientOcclusion {
                quality_level: ScreenSpaceAmbientOcclusionQualityLevel::Medium,
                radius: 1.05,
                constant_object_thickness: 0.35,
            },
        ));
    }

    if matches!(
        config.backend,
        RenderBackend::WebGpu | RenderBackend::WebGl2
    ) {
        cam_cmd.insert(NoIndirectDrawing);
    }

    if config.headless_offscreen {
        let mut target_image =
            Image::new_target_texture(width, height, TextureFormat::Rgba8UnormSrgb, None);
        target_image.texture_descriptor.usage |=
            TextureUsages::COPY_SRC | TextureUsages::TEXTURE_BINDING;
        let handle = images.add(target_image);
        cam_cmd.insert(RenderTarget::Image(handle.clone().into()));
        commands.insert_resource(OffscreenRenderTarget {
            image: handle,
            width,
            height,
        });
    }
    if render_device.is_some() {
        commands.insert_resource(BloomCapabilityChecked(true));
    }
}

/// Bundled system parameters for [`sync_bloom_capability_system`].
#[derive(SystemParam)]
pub struct BloomSyncParams<'w, 's> {
    /// ECS commands for attaching or removing `Bloom`.
    pub commands: Commands<'w, 's>,
    /// Render configuration.
    pub config: Res<'w, BetongoldRenderConfig>,
    /// Active lighting state providing preset bloom intensity.
    pub lighting: Res<'w, LightingRuntimeState>,
    /// Active GPU render device once initialized.
    pub render_device: Option<Res<'w, RenderDevice>>,
    /// One-shot check guard.
    pub checked: ResMut<'w, BloomCapabilityChecked>,
    /// Primary diorama camera query.
    pub cameras: Query<'w, 's, (Entity, Option<&'static Bloom>), With<DioramaMainCamera>>,
}

impl core::fmt::Debug for BloomSyncParams<'_, '_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("BloomSyncParams").finish_non_exhaustive()
    }
}

/// One-shot capability gate for async `WebGPU` renderers where [`RenderDevice`] becomes ready
/// after `Startup`: attaches `Bloom` only when `RG11B10UFLOAT_RENDERABLE` is actually supported.
pub fn sync_bloom_capability_system(mut params: BloomSyncParams<'_, '_>) {
    if params.checked.0 {
        return;
    }
    let Some(device) = params.render_device.as_deref() else {
        return;
    };
    params.checked.0 = true;
    let supported = params.config.backend.supports_hdr()
        && params.config.enable_bloom
        && supports_bloom_render_target(Some(device));
    if let Ok((entity, existing_bloom)) = params.cameras.single() {
        if supported && existing_bloom.is_none() {
            params.commands.entity(entity).insert(build_bloom_component(
                params.lighting.preset.bloom_intensity,
            ));
        } else if !supported && existing_bloom.is_some() {
            params.commands.entity(entity).remove::<Bloom>();
        }
    }
}

/// Bundled input parameters for [`handle_camera_input`] (`<= 7` system arguments).
#[derive(SystemParam)]
pub struct CameraInputParams<'w, 's> {
    /// Keyboard button state.
    pub keys: Option<Res<'w, ButtonInput<KeyCode>>>,
    /// Mouse button state.
    pub mouse_buttons: Option<Res<'w, ButtonInput<MouseButton>>>,
    /// Relative mouse motion message stream.
    pub mouse_motion: MessageReader<'w, 's, MouseMotion>,
    /// Mouse wheel scroll message stream.
    pub mouse_wheel: MessageReader<'w, 's, MouseWheel>,
    /// Primary window for cursor position queries.
    pub windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

impl core::fmt::Debug for CameraInputParams<'_, '_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("CameraInputParams").finish_non_exhaustive()
    }
}

/// Processes keyboard pan/orbit, left/middle/right drag (`> 6 px`), desktop mouse edge-scroll,
/// and cursor-anchored scroll zoom.
pub fn handle_camera_input(
    dt: f32,
    pointer_over_ui: bool,
    allow_left_drag_pan: bool,
    interactive: bool,
    rig: &mut DioramaCamera,
    input: &mut CameraInputParams<'_, '_>,
    cam_query: &Query<'_, '_, (&Camera, &GlobalTransform), With<DioramaMainCamera>>,
) {
    rig.drag.short_left_click = false;
    rig.drag.short_right_click = false;

    let mut motion = Vec2::ZERO;
    for ev in input.mouse_motion.read() {
        motion += ev.delta;
    }
    let mut scroll_steps = 0.0_f32;
    for ev in input.mouse_wheel.read() {
        scroll_steps += match ev.unit {
            MouseScrollUnit::Line => ev.y,
            MouseScrollUnit::Pixel => ev.y / 64.0,
        };
    }

    if rig.input_blocked {
        rig.drag = DragTracker::default();
        rig.cursor_seen_inside_safe_zone = false;
        return;
    }

    if let Some(keys) = &input.keys {
        apply_keyboard_pan_orbit(dt, keys, rig);
    }
    if let Some(buttons) = &input.mouse_buttons {
        update_drag_buttons(buttons, pointer_over_ui, &mut rig.drag);
    }
    apply_drag_motion(motion, allow_left_drag_pan, rig);
    if !interactive {
        rig.cursor_seen_inside_safe_zone = false;
    } else if let Ok(window) = input.windows.single() {
        apply_edge_scroll_sample(
            dt,
            window.focused,
            window.cursor_position(),
            Vec2::new(window.width(), window.height()),
            !pointer_over_ui && !rig.drag.engaged,
            rig,
        );
    } else {
        rig.cursor_seen_inside_safe_zone = false;
    }
    if !pointer_over_ui && scroll_steps.abs() > 1.0e-4 {
        apply_cursor_anchored_zoom(scroll_steps, rig, &input.windows, cam_query);
    }
}

fn apply_edge_scroll_sample(
    dt: f32,
    focused: bool,
    cursor: Option<Vec2>,
    viewport_size: Vec2,
    allow_scroll: bool,
    rig: &mut DioramaCamera,
) {
    if !focused || !rig.edge_scroll_enabled {
        rig.cursor_seen_inside_safe_zone = false;
        return;
    }
    let Some(pos) = cursor else {
        rig.cursor_seen_inside_safe_zone = false;
        return;
    };
    let w = viewport_size.x;
    let h = viewport_size.y;
    let margin = EDGE_SCROLL_MARGIN_PX;
    if !pos.is_finite()
        || !w.is_finite()
        || !h.is_finite()
        || w <= margin * 2.0
        || h <= margin * 2.0
        || pos.x < 0.0
        || pos.y < 0.0
        || pos.x > w
        || pos.y > h
    {
        rig.cursor_seen_inside_safe_zone = false;
        return;
    }

    let in_safe = pos.x >= margin && pos.x <= w - margin && pos.y >= margin && pos.y <= h - margin;
    if in_safe {
        rig.cursor_seen_inside_safe_zone = true;
        return;
    }
    if !rig.cursor_seen_inside_safe_zone || !allow_scroll || rig.exact_override.is_some() {
        return;
    }

    let right = if pos.x < margin {
        -((margin - pos.x) / margin)
    } else if pos.x > w - margin {
        (pos.x - (w - margin)) / margin
    } else {
        0.0
    };
    let forward = if pos.y < margin {
        (margin - pos.y) / margin
    } else if pos.y > h - margin {
        -((pos.y - (h - margin)) / margin)
    } else {
        0.0
    };
    let speed = (rig.desired_distance * 0.52).clamp(12.0, 48.0);
    rig.pan_relative(
        right.clamp(-1.0, 1.0) * speed * dt,
        forward.clamp(-1.0, 1.0) * speed * dt,
    );
}

fn apply_keyboard_pan_orbit(dt: f32, keys: &ButtonInput<KeyCode>, rig: &mut DioramaCamera) {
    let mut right = 0.0_f32;
    let mut forward = 0.0_f32;
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        right += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        right -= 1.0;
    }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        forward += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        forward -= 1.0;
    }
    let pan_len = right.hypot(forward);
    if pan_len > 1.0e-3 {
        let speed = (rig.desired_distance * 0.58).clamp(14.0, 56.0);
        rig.pan_relative(
            (right / pan_len) * speed * dt,
            (forward / pan_len) * speed * dt,
        );
    }

    let mut orbit = 0.0_f32;
    if keys.pressed(KeyCode::KeyQ) {
        orbit -= 1.0;
    }
    if keys.pressed(KeyCode::KeyE) {
        orbit += 1.0;
    }
    if orbit.abs() > 1.0e-3 {
        rig.orbit_delta(orbit * 1.35 * dt, 0.0);
    }
}

fn update_drag_buttons(
    buttons: &ButtonInput<MouseButton>,
    pointer_over_ui: bool,
    drag: &mut DragTracker,
) {
    if !pointer_over_ui
        && drag.button == DragButton::None
        && buttons.just_pressed(MouseButton::Left)
    {
        drag.button = DragButton::Left;
        drag.accumulated_px = 0.0;
        drag.engaged = false;
    }
    if !pointer_over_ui && buttons.just_pressed(MouseButton::Middle) {
        drag.button = DragButton::Middle;
        drag.accumulated_px = 0.0;
        drag.engaged = false;
    }
    if !pointer_over_ui && buttons.just_pressed(MouseButton::Right) {
        drag.button = DragButton::Right;
        drag.accumulated_px = 0.0;
        drag.engaged = false;
    }
    if buttons.just_released(MouseButton::Left) && drag.button == DragButton::Left {
        if !drag.engaged {
            drag.short_left_click = true;
        }
        drag.button = DragButton::None;
        drag.engaged = false;
    }
    if buttons.just_released(MouseButton::Middle) && drag.button == DragButton::Middle {
        drag.button = DragButton::None;
        drag.engaged = false;
    }
    if buttons.just_released(MouseButton::Right) && drag.button == DragButton::Right {
        if !drag.engaged {
            drag.short_right_click = true;
        }
        drag.button = DragButton::None;
        drag.engaged = false;
    }
}

fn apply_drag_motion(motion: Vec2, allow_left_drag_pan: bool, rig: &mut DioramaCamera) {
    if rig.drag.button == DragButton::None || motion.length_squared() <= 0.0 {
        return;
    }
    rig.drag.accumulated_px += motion.length();
    if rig.drag.accumulated_px > DRAG_THRESHOLD_PX {
        rig.drag.engaged = true;
    }
    if !rig.drag.engaged {
        return;
    }
    match rig.drag.button {
        DragButton::Right => rig.orbit_delta(-motion.x * 0.0062, motion.y * 0.0048),
        DragButton::Middle => {
            let scale = (rig.desired_distance * 0.0018).clamp(0.025, 0.16);
            rig.pan_relative(-motion.x * scale, motion.y * scale);
        }
        DragButton::Left if allow_left_drag_pan => {
            let scale = (rig.desired_distance * 0.0018).clamp(0.025, 0.16);
            rig.pan_relative(-motion.x * scale, motion.y * scale);
        }
        DragButton::Left | DragButton::None => {}
    }
}

fn apply_cursor_anchored_zoom(
    scroll_steps: f32,
    rig: &mut DioramaCamera,
    windows: &Query<'_, '_, &Window, With<PrimaryWindow>>,
    cam_query: &Query<'_, '_, (&Camera, &GlobalTransform), With<DioramaMainCamera>>,
) {
    let prev_dist = rig.desired_distance;
    rig.manual_zoom_override = true;
    rig.zoom_delta(scroll_steps);
    let zoom_ratio = 1.0 - (rig.desired_distance / prev_dist.max(1.0));
    if scroll_steps > 0.0
        && zoom_ratio.abs() > 1.0e-3
        && let Ok(window) = windows.single()
        && let Some(cursor) = window.cursor_position()
        && let Ok((camera, global_tf)) = cam_query.single()
        && let Ok(ray) = camera.viewport_to_world(global_tf, cursor)
        && ray.direction.y.abs() > 1.0e-4
    {
        let t = (GROUND_Y_M - ray.origin.y) / ray.direction.y;
        if t > 0.5 && t < 320.0 {
            let hit = ray.origin + ray.direction * t;
            let pull = (hit - rig.desired_target) * (zoom_ratio * 0.55);
            rig.desired_target = clamp_camera_target(Vec3::new(
                rig.desired_target.x + pull.x,
                rig.desired_target.y,
                rig.desired_target.z + pull.z,
            ));
        }
    }
}

/// Integrates critically-damped smoothing and writes the final transform/projection to [`DioramaMainCamera`].
pub fn update_diorama_camera(
    dt: f32,
    time_secs: f32,
    config: &BetongoldRenderConfig,
    rig: &mut DioramaCamera,
    cameras: &mut Query<
        '_,
        '_,
        (&mut Transform, &mut Projection, &Camera),
        With<DioramaMainCamera>,
    >,
) {
    rig.shake_intensity = (rig.shake_intensity - dt * 2.8).max(0.0);

    let Ok((mut transform, mut projection, camera)) = cameras.single_mut() else {
        return;
    };

    if let Some(vp) = camera.physical_viewport_size() {
        let w = u32_to_f32_clamped(vp.x.max(1));
        let h = u32_to_f32_clamped(vp.y.max(1)).max(1.0);
        rig.viewport_px = Vec2::new(w, h);
        rig.aspect_ratio = (w / h).clamp(0.35, 4.0);
    } else {
        let w = u32_to_f32_clamped(config.render_width.max(64));
        let h = u32_to_f32_clamped(config.render_height.max(64)).max(1.0);
        rig.viewport_px = Vec2::new(w, h);
        rig.aspect_ratio = (w / h).clamp(0.35, 4.0);
    }

    if let Some(exact) = rig.exact_override {
        let pose = exact.to_pose();
        *transform = pose.transform;
        rig.fov_deg = pose.fov_rad.to_degrees();
        if let Projection::Perspective(ref mut persp) = *projection {
            persp.fov = pose.fov_rad;
            persp.aspect_ratio = rig.aspect_ratio;
        }
        return;
    }

    let alpha = exp_damp_alpha(10.5, dt);
    rig.desired_target = clamp_camera_target(rig.desired_target);
    rig.target = rig.target.lerp(rig.desired_target, alpha);
    rig.yaw = (rig.yaw + shortest_angle_delta(rig.yaw, rig.desired_yaw) * alpha)
        .rem_euclid(core::f32::consts::TAU);
    rig.pitch += (rig.desired_pitch - rig.pitch) * alpha;
    rig.distance += (rig.desired_distance - rig.distance) * alpha;
    rig.fov_deg += (rig.desired_fov_deg - rig.fov_deg) * alpha;

    let shake_offset = if rig.shake_intensity > 1.0e-4 {
        Vec3::new(
            (time_secs * 43.0).sin() * rig.shake_intensity,
            (time_secs * 57.0).cos() * rig.shake_intensity * 0.65,
            (time_secs * 37.0).sin() * rig.shake_intensity,
        )
    } else {
        Vec3::ZERO
    };

    *transform =
        transform_from_spherical(rig.target, rig.yaw, rig.pitch, rig.distance, shake_offset);
    if let Projection::Perspective(ref mut persp) = *projection {
        persp.fov = rig.fov_deg.clamp(22.0, 95.0).to_radians();
        persp.aspect_ratio = rig.aspect_ratio;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_target_clamps_and_exact_pose_overrides() {
        let mut cam = DioramaCamera::default();
        cam.focus_world(-500.0, 999.0);
        assert!((cam.desired_target.x - CAMERA_TARGET_MIN_XZ_M).abs() < 1.0e-4);
        assert!((cam.desired_target.z - CAMERA_TARGET_MAX_XZ_M).abs() < 1.0e-4);

        cam.zoom_delta(500.0);
        assert!((cam.desired_distance - MIN_CAMERA_DISTANCE_M).abs() >= 0.0);
        assert!(cam.desired_distance <= MAX_CAMERA_DISTANCE_M);

        cam.set_exact_pose(
            Vec3::new(52.0, 42.0, 56.0),
            Vec3::new(32.0, 4.0, 32.0),
            42.0,
        );
        let pose = cam.exact_override.expect("exact pose set").to_pose();
        assert!((pose.transform.translation - Vec3::new(52.0, 42.0, 56.0)).length() < 1.0e-4);
        assert!((pose.fov_rad.to_degrees() - 42.0).abs() < 1.0e-4);
    }

    #[test]
    fn yaw_relative_pan_moves_forward_toward_negative_z_at_zero_yaw() {
        let delta = yaw_relative_pan_xz(0.0, 1.0, 1.0);
        assert!((delta.x - 1.0).abs() < 1.0e-5);
        assert!((delta.y + 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn focus_starter_and_stage_auto_zoom_respect_manual_override_and_exact_pose() {
        let mut cam = DioramaCamera {
            manual_zoom_override: true,
            ..DioramaCamera::default()
        };
        cam.focus_starter(26.0, 26.0);
        assert!((cam.desired_target - Vec3::new(26.0, 2.5, 26.0)).length() < 1.0e-4);
        assert!((cam.desired_distance - 24.0).abs() < 1.0e-4);
        assert!((cam.desired_pitch - 0.72).abs() < 1.0e-4);
        assert!((cam.desired_yaw - 0.62).abs() < 1.0e-4);
        assert!(!cam.manual_zoom_override);

        cam.sync_auto_zoom_for_stage(2);
        assert!((cam.desired_distance - 32.0).abs() < 1.0e-4);
        cam.sync_auto_zoom_for_stage(3);
        assert!((cam.desired_distance - 42.0).abs() < 1.0e-4);

        // Manual scroll disables auto-zoom on subsequent stage advance.
        cam.manual_zoom_override = true;
        cam.sync_auto_zoom_for_stage(4);
        assert!((cam.desired_distance - 42.0).abs() < 1.0e-4);

        // Exact pose override is never clobbered by stage auto-zoom.
        cam.focus_starter(26.0, 26.0);
        cam.set_exact_pose(
            Vec3::new(50.0, 40.0, 50.0),
            Vec3::new(32.0, 4.0, 32.0),
            42.0,
        );
        cam.sync_auto_zoom_for_stage(4);
        assert!(cam.exact_override.is_some());
        assert!((cam.desired_distance - 24.0).abs() < 1.0e-4);
    }

    #[test]
    fn left_drag_distinguishes_short_click_from_pan_threshold() {
        let mut cam = DioramaCamera::default();
        let mut buttons = ButtonInput::<MouseButton>::default();

        // Short left click (<= 6 px): fires short_left_click and does not pan.
        let start_target = cam.desired_target;
        buttons.press(MouseButton::Left);
        update_drag_buttons(&buttons, false, &mut cam.drag);
        apply_drag_motion(Vec2::new(3.0, 2.0), true, &mut cam);
        assert!(!cam.drag.engaged);
        assert!((cam.desired_target - start_target).length() < 1.0e-5);
        buttons.clear_just_pressed(MouseButton::Left);
        buttons.release(MouseButton::Left);
        update_drag_buttons(&buttons, false, &mut cam.drag);
        assert!(cam.drag.short_left_click);

        // Long left drag (> 6 px) in non-paint mode: pans and suppresses short_left_click.
        cam.drag.short_left_click = false;
        buttons.clear_just_released(MouseButton::Left);
        buttons.press(MouseButton::Left);
        update_drag_buttons(&buttons, false, &mut cam.drag);
        apply_drag_motion(Vec2::new(14.0, 0.0), true, &mut cam);
        assert!(cam.drag.engaged);
        assert!((cam.desired_target - start_target).length() > 0.01);
        buttons.clear_just_pressed(MouseButton::Left);
        buttons.release(MouseButton::Left);
        update_drag_buttons(&buttons, false, &mut cam.drag);
        assert!(!cam.drag.short_left_click);

        // Long left drag in paint mode: does NOT pan camera, still suppresses short_left_click.
        let paint_start = cam.desired_target;
        buttons.clear_just_released(MouseButton::Left);
        buttons.press(MouseButton::Left);
        update_drag_buttons(&buttons, false, &mut cam.drag);
        apply_drag_motion(Vec2::new(18.0, 0.0), false, &mut cam);
        assert!(cam.drag.engaged);
        assert!((cam.desired_target - paint_start).length() < 1.0e-5);
        buttons.clear_just_pressed(MouseButton::Left);
        buttons.release(MouseButton::Left);
        update_drag_buttons(&buttons, false, &mut cam.drag);
        assert!(!cam.drag.short_left_click);
    }

    #[test]
    fn edge_scroll_requires_safe_zone_latch_and_resets_on_unfocus() {
        let vp = Vec2::new(1280.0, 720.0);
        let mut cam = DioramaCamera {
            desired_yaw: 0.0,
            yaw: 0.0,
            ..DioramaCamera::default()
        };
        assert!(cam.edge_scroll_enabled);
        assert!(!cam.cursor_seen_inside_safe_zone);

        // Cursor parked at (0, 0) on initial load must NOT scroll.
        let origin = cam.desired_target;
        apply_edge_scroll_sample(0.1, true, Some(Vec2::ZERO), vp, true, &mut cam);
        assert!((cam.desired_target - origin).length() < 1.0e-5);
        assert!(!cam.cursor_seen_inside_safe_zone);

        // Moving inside safe interior arms the latch without scrolling.
        apply_edge_scroll_sample(0.1, true, Some(Vec2::new(640.0, 360.0)), vp, true, &mut cam);
        assert!(cam.cursor_seen_inside_safe_zone);
        assert!((cam.desired_target - origin).length() < 1.0e-5);

        // Left & top edge scroll moves -X (left) and -Z (forward at yaw = 0).
        apply_edge_scroll_sample(0.1, true, Some(Vec2::new(4.0, 4.0)), vp, true, &mut cam);
        assert!(cam.desired_target.x < origin.x - 0.1);
        assert!(cam.desired_target.z < origin.z - 0.1);

        // Pointer over UI / active drag pauses scrolling without dropping latch.
        let paused = cam.desired_target;
        apply_edge_scroll_sample(
            0.1,
            true,
            Some(Vec2::new(1276.0, 716.0)),
            vp,
            false,
            &mut cam,
        );
        assert!((cam.desired_target - paused).length() < 1.0e-5);
        assert!(cam.cursor_seen_inside_safe_zone);

        // Window blur disarms latch so re-entering at (0, 0) cannot runaway-scroll.
        apply_edge_scroll_sample(0.1, false, Some(Vec2::new(4.0, 4.0)), vp, true, &mut cam);
        assert!(!cam.cursor_seen_inside_safe_zone);
        apply_edge_scroll_sample(0.1, true, Some(Vec2::ZERO), vp, true, &mut cam);
        assert!((cam.desired_target - paused).length() < 1.0e-5);

        // Re-arm then toggle off via action.
        apply_edge_scroll_sample(0.1, true, Some(Vec2::new(640.0, 360.0)), vp, true, &mut cam);
        assert!(cam.cursor_seen_inside_safe_zone);
        cam.apply_action("edge_scroll", 0.0, 0.0);
        assert!(!cam.edge_scroll_enabled);
        assert!(!cam.cursor_seen_inside_safe_zone);
        cam.apply_action("edge_scroll", 1.0, 0.0);
        assert!(cam.edge_scroll_enabled);
    }
}
