//! Ring-3 `WASM` and native entrypoint crate for `BETONGOLD`.

#![forbid(unsafe_code)]

#[cfg(not(target_arch = "wasm32"))]
pub mod bench;
pub mod bridge;
#[cfg(not(target_arch = "wasm32"))]
pub mod capture;
mod overlay_mirror;
#[cfg(not(target_arch = "wasm32"))]
pub mod readback;
pub mod views;

use bevy::{
    app::{App, Last, Plugin, PreUpdate},
    ecs::{
        resource::Resource,
        system::{Res, ResMut},
    },
    math::Vec2,
    time::Time,
};
use bg_kernel::{
    CameraMode, GamePhase, HeatmapMode, LightingMood, SIM_DT, SimCommand, SimState, TileCoord,
    WorldPinSnapshot, load_preset,
};
use bg_render::{
    BetongoldRenderConfig, DioramaCamera, RenderBackend, RenderViewState, SimWorldResource,
};

use crate::{
    bridge::{
        CameraAction, drain_inbound, publish_overlay_json, publish_snapshot, push_audio_cues,
        update_save_cache,
    },
    overlay_mirror::OverlayMirrorState,
};

/// Default seed used when constructing the live title-screen diorama state.
pub const DEFAULT_TITLE_SEED: u64 = 2_027;

/// Maximum fixed-timestep base steps executed in a single frame (prevents spiral of death).
pub const MAX_SIM_STEPS_PER_FRAME: u32 = 4;

/// Maximum rendered frames between `HudSnapshot` publishes even when `revision` is unchanged.
pub const SNAPSHOT_HEARTBEAT_FRAMES: u32 = 4;

/// Minimum scalar delta triggering a per-frame overlay lockstep update.
pub const OVERLAY_CHANGE_EPSILON: f32 = 1.0e-4;

/// Minimum settled frames before `HudSnapshot::ready` turns `true` on `WebGPU` and native `Vulkan`.
pub const READY_FRAMES_DEFAULT: u64 = 2;

/// Minimum settled frames before `HudSnapshot::ready` turns `true` on `WebGL2` so the browser
/// never flashes an uncompiled ground shader behind the loading curtain.
pub const READY_FRAMES_WEBGL2: u64 = 6;

/// Returns the required settled frame count before `HudSnapshot::ready` becomes `true`.
#[must_use]
pub const fn ready_frame_threshold(backend: RenderBackend) -> u64 {
    match backend {
        RenderBackend::WebGl2 => READY_FRAMES_WEBGL2,
        RenderBackend::WebGpu | RenderBackend::NativeVulkanLavapipe => READY_FRAMES_DEFAULT,
    }
}

/// Returns the procedural audio synthesizer sample rate in Hz (`48_000`).
#[must_use]
pub const fn audio_sample_rate() -> u32 {
    bg_audio::SAMPLE_RATE_HZ
}

/// Returns the compile-time graphics backend label mirrored into `HudSnapshot::renderer_backend`.
#[must_use]
pub const fn active_renderer_backend_tag() -> &'static str {
    #[cfg(all(target_arch = "wasm32", feature = "webgpu"))]
    {
        "webgpu"
    }
    #[cfg(all(target_arch = "wasm32", feature = "webgl2", not(feature = "webgpu")))]
    {
        "webgl2"
    }
    #[cfg(all(
        target_arch = "wasm32",
        not(feature = "webgpu"),
        not(feature = "webgl2")
    ))]
    {
        "wasm"
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "vulkan"
    }
}

/// Builds the initial live title-screen diorama [`SimState`] (prefers `title_diorama` preset).
#[must_use]
pub fn build_initial_title_state() -> SimState {
    load_preset("title_diorama").unwrap_or_else(|_| SimState::new_title(DEFAULT_TITLE_SEED))
}

/// Tracks the last published snapshot signature so unchanged frames avoid redundant serialization.
#[derive(Resource, Debug, Default)]
struct SnapshotMirrorState {
    published_once: bool,
    last_revision: u64,
    last_phase: GamePhase,
    last_unlock_stage: u8,
    last_beacon_building_id: Option<u32>,
    last_ready: bool,
    last_camera_mode: CameraMode,
    last_mood: LightingMood,
    last_heatmap: HeatmapMode,
    last_hover: Option<TileCoord>,
    last_pins: Vec<WorldPinSnapshot>,
    last_popups_len: usize,
    last_camera_yaw_rad: f32,
    last_camera_target_x: f32,
    last_camera_target_z: f32,
    frames_since_publish: u32,
    last_save_revision: u64,
    last_save_building_revision: u64,
    last_save_cash_eur: i64,
    last_save_months: u32,
    last_save_phase: GamePhase,
    last_save_stage: u8,
    frames_since_save: u32,
}

/// Bevy plugin wiring the synchronized [`bridge`] queue and `60 Hz` fixed-timestep simulation loop.
#[derive(Debug, Default, Clone, Copy)]
pub struct BetongoldAppPlugin;

impl Plugin for BetongoldAppPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<SimWorldResource>() {
            app.insert_resource(SimWorldResource::new(build_initial_title_state()));
        }
        app.init_resource::<SnapshotMirrorState>()
            .init_resource::<OverlayMirrorState>()
            .add_systems(PreUpdate, drain_bridge_and_step_sim_system)
            .add_systems(
                Last,
                (publish_overlay_frame_system, publish_hud_snapshot_system),
            );
    }
}

fn is_renderer_ready(view: &RenderViewState, config: Option<&BetongoldRenderConfig>) -> bool {
    let threshold = match config {
        Some(cfg) => ready_frame_threshold(cfg.backend),
        None if view.renderer_backend == "webgl2" => READY_FRAMES_WEBGL2,
        None => READY_FRAMES_DEFAULT,
    };
    view.frame_count >= threshold
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn drain_bridge_and_step_sim_system(
    time: Res<'_, Time>,
    config: Option<Res<'_, BetongoldRenderConfig>>,
    mut sim_res: ResMut<'_, SimWorldResource>,
    mut view: ResMut<'_, RenderViewState>,
    mut rig: ResMut<'_, DioramaCamera>,
) {
    let inbound = drain_inbound();

    if let Some(next_sim) = inbound.replace_state {
        sim_res.replace(next_sim);
    }

    for cmd in inbound.commands {
        let prev_phase = sim_res.sim.phase;
        let is_world_reset = matches!(
            cmd,
            SimCommand::StartGame { .. } | SimCommand::Restart | SimCommand::ExpandToBorough { .. }
        );
        let is_non_sandbox_start = matches!(
            cmd,
            SimCommand::StartGame { sandbox: false, .. } | SimCommand::ExpandToBorough { .. }
        );
        if let Err(err) = sim_res.sim.apply_command(cmd) {
            tracing::debug!(error = %err, "simulation command rejected");
            continue;
        }
        if is_world_reset {
            sim_res.accumulator_secs = 0.0;
            sim_res.needs_visual_reset = true;
        }
        if is_non_sandbox_start
            && prev_phase == GamePhase::Title
            && sim_res.sim.phase == GamePhase::Playing
        {
            rig.focus_starter(sim_res.sim.starter_focus_x(), sim_res.sim.starter_focus_z());
        }
    }

    if let Some(opts) = inbound.view_options {
        if let Some(cam_mode) = opts.camera_mode {
            view.camera_mode = cam_mode;
        }
        if let Some(mood) = opts.mood {
            view.mood = mood;
        }
        if let Some(heatmap) = opts.heatmap {
            view.heatmap = heatmap;
        }
    }
    if let Some(clean_hud) = inbound.clean_hud {
        view.clean_hud = clean_hud;
    }
    if let Some(pointer_over_ui) = inbound.pointer_over_ui {
        view.pointer_over_ui = pointer_over_ui;
    }
    if let Some(tap) = inbound.canvas_tap {
        view.pending_canvas_tap = Some(Vec2::new(tap.x, tap.y));
    }
    if inbound.clear_preview {
        view.clear_preview_requested = true;
    }
    if let Some(preview) = inbound.canvas_preview {
        view.pending_canvas_preview = Some(Vec2::new(preview.x, preview.y));
    }
    if let Some(focus) = inbound.camera_focus {
        rig.focus_world(focus.world_x, focus.world_z);
    }
    for action in inbound.camera_actions {
        apply_camera_action(action, &mut rig, &mut view);
    }

    // Keep behind-curtain and title-screen keyboard camera controls cleanly gated.
    view.ready = is_renderer_ready(&view, config.as_deref());
    rig.input_blocked = !view.ready || sim_res.sim.phase == GamePhase::Title;

    let dt = time.delta_secs().clamp(0.0, 0.1);
    step_fixed_simulation(&mut sim_res, dt, inbound.step_ticks);

    // Keep pending_audio preserved even before the next snapshot heartbeat.
    if !sim_res.sim.pending_audio.is_empty() {
        let cues = sim_res.sim.drain_audio();
        push_audio_cues(cues);
    }
}

fn apply_camera_action(action: CameraAction, rig: &mut DioramaCamera, view: &mut RenderViewState) {
    match action {
        CameraAction::Pan { dx, dy } => rig.pan_relative(dx, dy),
        CameraAction::Orbit { yaw, pitch } => rig.orbit_delta(yaw, pitch),
        CameraAction::Zoom { delta } => rig.zoom_delta(delta),
        CameraAction::CycleMode => {
            rig.apply_action("cycle_mode", 0.0, 0.0);
            view.camera_mode = rig.mode;
        }
        CameraAction::Reset => {
            rig.reset();
            view.camera_mode = rig.mode;
        }
        CameraAction::EdgeScroll { enabled } => rig.set_edge_scroll_enabled(enabled),
    }
}

/// Advances `sim_res` using a `60 Hz` fixed timestep capped at [`MAX_SIM_STEPS_PER_FRAME`] base
/// steps per frame (speed `0` paused, `1` = `1×`, `2` = `2×`, `3` = `4×`), plus any explicit
/// `extra_step_ticks`.
pub fn step_fixed_simulation(sim_res: &mut SimWorldResource, dt_secs: f32, extra_step_ticks: u32) {
    let ticks_per_step = match sim_res.sim.speed {
        0 => 0_u32,
        1 => 1_u32,
        2 => 2_u32,
        _ => 4_u32,
    };
    if ticks_per_step > 0 && dt_secs.is_finite() && dt_secs > 0.0 {
        sim_res.accumulator_secs += dt_secs;
        let mut steps = 0_u32;
        while sim_res.accumulator_secs >= SIM_DT && steps < MAX_SIM_STEPS_PER_FRAME {
            sim_res.accumulator_secs -= SIM_DT;
            for _ in 0..ticks_per_step {
                sim_res.sim.step_tick();
            }
            steps = steps.saturating_add(1);
        }
        if steps == MAX_SIM_STEPS_PER_FRAME && sim_res.accumulator_secs >= SIM_DT {
            sim_res.accumulator_secs = 0.0;
        }
    } else if ticks_per_step == 0 {
        sim_res.accumulator_secs = 0.0;
    }

    for _ in 0..extra_step_ticks {
        sim_res.sim.step_tick();
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn publish_overlay_frame_system(
    sim_res: Res<'_, SimWorldResource>,
    view: Res<'_, RenderViewState>,
    mut mirror: ResMut<'_, OverlayMirrorState>,
) {
    if !mirror.has_changed(&sim_res.sim, &view) {
        return;
    }
    let payload = OverlayMirrorState::build_payload(&sim_res.sim, &view);
    mirror.record(&sim_res.sim, &view);
    let Ok(json) = serde_json::to_string(&payload) else {
        tracing::error!("failed to serialize OverlayFramePayload");
        return;
    };
    #[cfg(target_arch = "wasm32")]
    wasm_exports::notify_overlay_listeners(&json);
    publish_overlay_json(json);
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn publish_hud_snapshot_system(
    config: Option<Res<'_, BetongoldRenderConfig>>,
    mut sim_res: ResMut<'_, SimWorldResource>,
    mut view: ResMut<'_, RenderViewState>,
    mut mirror: ResMut<'_, SnapshotMirrorState>,
) {
    // Enforce readiness gate (`>= 6` frames on WebGL2, `>= 2` on WebGPU/Native).
    view.ready = is_renderer_ready(&view, config.as_deref());

    if !sim_res.sim.pending_audio.is_empty() {
        let cues = sim_res.sim.drain_audio();
        push_audio_cues(cues);
    }

    let rev_changed = !mirror.published_once || sim_res.sim.revision != mirror.last_revision;
    let progression_changed = sim_res.sim.phase != mirror.last_phase
        || sim_res.sim.unlock_stage != mirror.last_unlock_stage
        || sim_res.sim.beacon_building_id != mirror.last_beacon_building_id;
    let save_material_changed = !mirror.published_once
        || sim_res.sim.building_revision != mirror.last_save_building_revision
        || sim_res.sim.cash_eur != mirror.last_save_cash_eur
        || sim_res.sim.elapsed_months != mirror.last_save_months
        || sim_res.sim.phase != mirror.last_save_phase
        || sim_res.sim.unlock_stage != mirror.last_save_stage;
    let save_periodic_dirty =
        sim_res.sim.revision != mirror.last_save_revision && mirror.frames_since_save >= 90;
    if (save_material_changed || save_periodic_dirty)
        && let Ok(save_json) = sim_res.sim.export_save_json()
    {
        update_save_cache(save_json);
        mirror.last_save_revision = sim_res.sim.revision;
        mirror.last_save_building_revision = sim_res.sim.building_revision;
        mirror.last_save_cash_eur = sim_res.sim.cash_eur;
        mirror.last_save_months = sim_res.sim.elapsed_months;
        mirror.last_save_phase = sim_res.sim.phase;
        mirror.last_save_stage = sim_res.sim.unlock_stage;
        mirror.frames_since_save = 0;
    } else {
        mirror.frames_since_save = mirror.frames_since_save.saturating_add(1);
    }

    let meta_changed = view.ready != mirror.last_ready
        || view.camera_mode != mirror.last_camera_mode
        || view.mood != mirror.last_mood
        || view.heatmap != mirror.last_heatmap
        || view.hovered_tile != mirror.last_hover;
    let camera_moved = (view.camera_yaw_rad - mirror.last_camera_yaw_rad).abs() > 0.015
        || (view.camera_target_x - mirror.last_camera_target_x).abs() > 0.1
        || (view.camera_target_z - mirror.last_camera_target_z).abs() > 0.1;
    let popups_changed =
        !view.floating_popups.is_empty() || view.floating_popups.len() != mirror.last_popups_len;
    let pins_changed = view.world_pins != mirror.last_pins;
    let heartbeat = mirror.frames_since_publish >= SNAPSHOT_HEARTBEAT_FRAMES;

    if !rev_changed
        && !progression_changed
        && !meta_changed
        && !camera_moved
        && !popups_changed
        && !pins_changed
        && !heartbeat
    {
        mirror.frames_since_publish = mirror.frames_since_publish.saturating_add(1);
        return;
    }

    let meta = view.to_snapshot_meta();
    let snapshot = sim_res.sim.build_hud_snapshot(meta);
    publish_snapshot(snapshot);

    mirror.published_once = true;
    mirror.last_revision = sim_res.sim.revision;
    mirror.last_phase = sim_res.sim.phase;
    mirror.last_unlock_stage = sim_res.sim.unlock_stage;
    mirror.last_beacon_building_id = sim_res.sim.beacon_building_id;
    mirror.last_ready = view.ready;
    mirror.last_camera_mode = view.camera_mode;
    mirror.last_mood = view.mood;
    mirror.last_heatmap = view.heatmap;
    mirror.last_hover = view.hovered_tile;
    mirror.last_pins.clone_from(&view.world_pins);
    mirror.last_popups_len = view.floating_popups.len();
    mirror.last_camera_yaw_rad = view.camera_yaw_rad;
    mirror.last_camera_target_x = view.camera_target_x;
    mirror.last_camera_target_z = view.camera_target_z;
    mirror.frames_since_publish = 0;
}

#[cfg(target_arch = "wasm32")]
mod wasm_exports {
    use core::{cell::RefCell, time::Duration};

    use bevy::{
        app::{App, AppExit, PanicHandlerPlugin, PluginGroup},
        asset::{AssetMetaCheck, AssetPlugin},
        prelude::DefaultPlugins,
        render::{
            RenderPlugin,
            settings::{Backends, PowerPreference, RenderCreation, WgpuSettings},
        },
        time::{Time, Virtual},
        window::{Window, WindowPlugin, WindowResolution},
    };
    use bg_render::{
        BetongoldRenderConfig, BetongoldRenderPlugin, DEFAULT_RENDER_HEIGHT_PX,
        DEFAULT_RENDER_WIDTH_PX,
    };
    use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};

    use crate::{BetongoldAppPlugin, bridge};

    const CANVAS_SELECTOR: &str = "#betongold-canvas";
    const WINDOW_TITLE: &str = "BETONGOLD — Berlin Landlord Tycoon";
    const WASM_VIRTUAL_MAX_DELTA_MS: u64 = 100;
    const GLOBAL_OVERLAY_HOOK: &str = "__BG_SYNC_OVERLAYS__";

    thread_local! {
        static OVERLAY_CALLBACK: RefCell<Option<js_sys::Function>> = const { RefCell::new(None) };
    }

    fn wasm_is_mobile_viewport() -> bool {
        let Some(win) = web_sys::window() else {
            return false;
        };
        let width_px = win
            .inner_width()
            .ok()
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.0);
        let dpr = win.device_pixel_ratio();
        width_px <= 900.0 || dpr >= 2.5
    }

    fn wasm_render_config() -> BetongoldRenderConfig {
        let mobile = wasm_is_mobile_viewport();
        #[cfg(feature = "webgpu")]
        {
            let mut cfg = BetongoldRenderConfig::webgpu();
            if mobile {
                cfg.shadow_map_size = 1024;
                cfg.enable_bloom = false;
                cfg.device_tier = bg_render::DeviceTier::Mobile;
            }
            cfg
        }
        #[cfg(all(feature = "webgl2", not(feature = "webgpu")))]
        {
            if mobile {
                BetongoldRenderConfig::webgl2_mobile()
            } else {
                BetongoldRenderConfig::webgl2()
            }
        }
        #[cfg(all(not(feature = "webgpu"), not(feature = "webgl2")))]
        {
            if mobile {
                BetongoldRenderConfig::webgl2_mobile()
            } else {
                BetongoldRenderConfig::webgl2()
            }
        }
    }

    const fn wasm_wgpu_backends() -> Option<Backends> {
        #[cfg(feature = "webgpu")]
        {
            Some(Backends::BROWSER_WEBGPU)
        }
        #[cfg(all(feature = "webgl2", not(feature = "webgpu")))]
        {
            Some(Backends::GL)
        }
        #[cfg(all(not(feature = "webgpu"), not(feature = "webgl2")))]
        {
            None
        }
    }

    /// Boots the `BETONGOLD` Bevy `0.20.1` application bound to `#betongold-canvas`.
    #[wasm_bindgen]
    pub fn boot_betongold() {
        console_error_panic_hook::set_once();
        if web_sys::window().is_none() || !bridge::claim_boot_once() {
            return;
        }

        let render_config = wasm_render_config();
        let wgpu_settings = WgpuSettings {
            backends: wasm_wgpu_backends(),
            power_preference: PowerPreference::HighPerformance,
            ..WgpuSettings::default()
        };

        let resolution = WindowResolution::new(DEFAULT_RENDER_WIDTH_PX, DEFAULT_RENDER_HEIGHT_PX);

        let mut app = App::new();
        app.add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..AssetPlugin::default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: String::from(WINDOW_TITLE),
                        resolution,
                        canvas: Some(String::from(CANVAS_SELECTOR)),
                        // Canvas sizing is driven by CSS (`--bg-canvas-w/h/scale`) so mobile DPR
                        // capping shrinks the real DevicePixelContentBox backing store cleanly.
                        fit_canvas_to_parent: false,
                        prevent_default_event_handling: true,
                        focused: true,
                        ..Window::default()
                    }),
                    ..WindowPlugin::default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(Box::new(wgpu_settings)),
                    synchronous_pipeline_compilation: false,
                    ..RenderPlugin::default()
                })
                .disable::<PanicHandlerPlugin>(),
        )
        .add_plugins(BetongoldRenderPlugin::new(render_config))
        .add_plugins(BetongoldAppPlugin);

        app.world_mut()
            .resource_mut::<Time<Virtual>>()
            .set_max_delta(Duration::from_millis(WASM_VIRTUAL_MAX_DELTA_MS));

        if let AppExit::Error(code) = app.run() {
            tracing::error!(
                exit_code = code.get(),
                "BETONGOLD WASM app exited with error"
            );
        }
    }

    /// Parses and enqueues a `JSON`-encoded `SimCommand`.
    #[wasm_bindgen]
    #[must_use]
    pub fn bg_dispatch_cmd(json: &str) -> bool {
        bridge::dispatch_command_json(json)
    }

    /// Updates active camera mode, lighting mood, and heatmap overlay from `snake_case` slugs.
    #[wasm_bindgen]
    pub fn bg_set_view_options(camera_mode: &str, mood: &str, heatmap: &str) {
        bridge::set_view_options(camera_mode, mood, heatmap);
    }

    /// Toggles `clean_hud` mode (hides overlays and hover ghost footprints).
    #[wasm_bindgen]
    pub fn bg_set_clean_hud(enabled: bool) {
        bridge::set_clean_hud(enabled);
    }

    /// Updates whether the DOM pointer currently rests over an interactive HUD element.
    #[wasm_bindgen]
    pub fn bg_set_pointer_over_ui(over: bool) {
        bridge::set_pointer_over_ui(over);
    }

    /// Smoothly focuses the diorama camera target on `(world_x, world_z)` meters.
    #[wasm_bindgen]
    pub fn bg_camera_focus(world_x: f32, world_z: f32) {
        bridge::set_camera_focus(world_x, world_z);
    }

    /// Dispatches a camera action (`pan`, `orbit`, `zoom`, `cycle_mode`, or `reset`).
    #[wasm_bindgen]
    pub fn bg_camera_action(action: &str, a: f32, b: f32) {
        bridge::enqueue_camera_action(action, a, b);
    }

    /// Dispatches a single-finger canvas tap in normalized `[0.0, 1.0]` canvas coordinates.
    #[wasm_bindgen]
    pub fn bg_tap_canvas(x: f32, y: f32) {
        bridge::enqueue_canvas_tap(x, y);
    }

    /// Dispatches a preview-only raycast in normalized `[0.0, 1.0]` canvas coordinates.
    #[wasm_bindgen]
    pub fn bg_preview_canvas(x: f32, y: f32) {
        bridge::enqueue_canvas_preview(x, y);
    }

    /// Clears any locked 3D placement preview tile.
    #[wasm_bindgen]
    pub fn bg_clear_preview() {
        bridge::enqueue_clear_preview();
    }

    /// Loads a canonical `--gamestate` preset by slug.
    #[wasm_bindgen]
    #[must_use]
    pub fn bg_load_gamestate(slug: &str) -> bool {
        bridge::load_gamestate_slug(slug)
    }

    /// Polls the latest `HudSnapshot` `JSON`, returning an empty string when unchanged.
    #[wasm_bindgen]
    #[must_use]
    pub fn bg_poll_snapshot_json() -> String {
        bridge::poll_snapshot_json(false)
    }

    /// Unconditionally polls the latest `HudSnapshot` `JSON` (draining queued audio cues).
    #[wasm_bindgen]
    #[must_use]
    pub fn bg_poll_snapshot_force_json() -> String {
        bridge::poll_snapshot_json(true)
    }

    /// Exports the latest versioned save `JSON` string.
    #[wasm_bindgen]
    #[must_use]
    pub fn bg_export_save_json() -> String {
        bridge::export_save_json()
    }

    /// Validates and imports a versioned save `JSON` string.
    #[wasm_bindgen]
    #[must_use]
    pub fn bg_import_save_json(json: &str) -> bool {
        bridge::import_save_json(json)
    }

    /// Synthesizes interleaved stereo `48 kHz` `PCM` (`[-1.0, 1.0]`) for a named `AudioCue`.
    #[wasm_bindgen]
    #[must_use]
    pub fn bg_synth_audio_cue(cue_name: &str) -> js_sys::Float32Array {
        match bg_audio::try_synthesize_by_name(cue_name) {
            Ok(buffer) => js_sys::Float32Array::from(buffer.interleaved.as_slice()),
            Err(err) => {
                tracing::warn!(cue = cue_name, error = %err, "unknown audio cue requested");
                js_sys::Float32Array::new_with_length(0)
            }
        }
    }

    /// Returns the procedural audio synthesizer sample rate in Hz (`48_000`).
    #[wasm_bindgen]
    #[must_use]
    pub fn bg_audio_sample_rate() -> u32 {
        crate::audio_sample_rate()
    }

    /// Queues `count` extra deterministic simulation ticks for automated test verification.
    #[wasm_bindgen]
    pub fn bg_step_ticks(count: u32) {
        bridge::enqueue_step_ticks(count);
    }

    /// Polls the latest per-frame overlay payload `JSON`, returning an empty string when unchanged.
    #[wasm_bindgen]
    #[must_use]
    pub fn bg_poll_overlays_json() -> String {
        bridge::poll_overlays_json()
    }

    /// Registers a JS callback invoked synchronously in Bevy's `Last` schedule whenever overlays
    /// or camera pose change, eliminating frame lag during zoom, pan, and orbit.
    #[wasm_bindgen]
    pub fn bg_register_overlay_callback(cb: js_sys::Function) {
        OVERLAY_CALLBACK.with(|slot| {
            *slot.borrow_mut() = Some(cb.clone());
        });
        let latest = bridge::latest_overlay_json();
        if !latest.is_empty()
            && let Err(err) = cb.call1(&JsValue::UNDEFINED, &JsValue::from_str(&latest))
        {
            tracing::warn!(error = ?err, "overlay callback failed during registration sync");
        }
    }

    pub(super) fn notify_overlay_listeners(json: &str) {
        let arg = JsValue::from_str(json);
        let registered = OVERLAY_CALLBACK.with(|slot| slot.borrow().clone());
        if let Some(cb) = registered {
            if let Err(err) = cb.call1(&JsValue::UNDEFINED, &arg) {
                tracing::warn!(error = ?err, "registered overlay callback threw");
            }
            return;
        }
        let Some(window) = web_sys::window() else {
            return;
        };
        let key = JsValue::from_str(GLOBAL_OVERLAY_HOOK);
        let Ok(hook) = js_sys::Reflect::get(&window, &key) else {
            return;
        };
        let Ok(func) = hook.dyn_into::<js_sys::Function>() else {
            return;
        };
        if let Err(err) = func.call1(&window, &arg) {
            tracing::warn!(error = ?err, "window.__BG_SYNC_OVERLAYS__ callback threw");
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_exports::{
    bg_audio_sample_rate, bg_camera_action, bg_camera_focus, bg_dispatch_cmd, bg_export_save_json,
    bg_import_save_json, bg_load_gamestate, bg_poll_overlays_json, bg_poll_snapshot_force_json,
    bg_poll_snapshot_json, bg_register_overlay_callback, bg_set_clean_hud, bg_set_pointer_over_ui,
    bg_clear_preview, bg_preview_canvas, bg_set_view_options, bg_step_ticks, bg_synth_audio_cue,
    bg_tap_canvas, boot_betongold,
};

#[cfg(test)]
mod tests {
    use bg_kernel::{
        Archetype, AudioCue, CourtyardSpec, FloatingPopupSnapshot, HudSnapshot, ScenarioId,
        TenantGroup, WorldPinKind,
    };
    use bg_render::SynergyLinkOverlay;

    use super::*;
    use crate::bridge::{OverlayFramePayload, TEST_BRIDGE_LOCK as BRIDGE_TEST_LOCK};

    #[test]
    fn fixed_step_respects_cap_and_speed_multiplier() {
        let mut sim_res = SimWorldResource::new(SimState::new_game(Archetype::RentShark, 7));
        sim_res.sim.speed = 2;
        step_fixed_simulation(&mut sim_res, 0.5, 0);
        // Capped at 4 base steps * speed 2 = 8 ticks.
        assert_eq!(sim_res.sim.tick.0, u64::from(MAX_SIM_STEPS_PER_FRAME * 2));

        // Paused speed ignores dt, but extra_step_ticks still executes deterministically.
        sim_res.sim.speed = 0;
        step_fixed_simulation(&mut sim_res, 0.25, 5);
        assert_eq!(
            sim_res.sim.tick.0,
            u64::from(MAX_SIM_STEPS_PER_FRAME * 2 + 5)
        );

        // UI speed 3 runs at 4 sim ticks per 60 Hz base step (16 ticks when capped at 4 steps).
        sim_res.sim.speed = 3;
        step_fixed_simulation(&mut sim_res, 0.5, 0);
        assert_eq!(
            sim_res.sim.tick.0,
            u64::from(MAX_SIM_STEPS_PER_FRAME * 2 + 5 + MAX_SIM_STEPS_PER_FRAME * 4)
        );
    }

    #[test]
    fn ready_threshold_gates_webgl2_at_six_frames() {
        assert_eq!(ready_frame_threshold(RenderBackend::WebGl2), 6);
        assert_eq!(ready_frame_threshold(RenderBackend::WebGpu), 2);
        assert_eq!(
            ready_frame_threshold(RenderBackend::NativeVulkanLavapipe),
            2
        );

        let mut view = RenderViewState::for_backend("webgl2");
        let cfg = BetongoldRenderConfig::webgl2();
        view.frame_count = 5;
        assert!(!is_renderer_ready(&view, Some(&cfg)));
        assert!(!is_renderer_ready(&view, None));
        view.frame_count = 6;
        assert!(is_renderer_ready(&view, Some(&cfg)));
        assert!(is_renderer_ready(&view, None));

        let mut wgpu_view = RenderViewState::for_backend("webgpu");
        wgpu_view.frame_count = 2;
        assert!(is_renderer_ready(
            &wgpu_view,
            Some(&BetongoldRenderConfig::webgpu())
        ));
    }

    #[test]
    fn all_30_audio_cues_match_between_kernel_and_audio() {
        assert_eq!(bg_audio::SoundCue::ALL.len(), 31);
        assert_eq!(audio_sample_rate(), 48_000);
        for sound in bg_audio::SoundCue::ALL {
            let quoted = format!("\"{}\"", sound.as_str());
            let parsed: AudioCue =
                serde_json::from_str(&quoted).expect("bg_audio cue matches bg_kernel AudioCue");
            let back = serde_json::to_string(&parsed).expect("AudioCue serializes");
            assert_eq!(back, quoted);
        }
        let v2_cues = [
            "dilemma_pop",
            "advisor_chime",
            "rival_taunt",
            "offshore_skim",
            "raid_siren",
            "undo_pop",
            "music_tense",
            "music_night",
        ];
        for name in v2_cues {
            assert!(
                bg_audio::SoundCue::from_name(name).is_some(),
                "missing v2 audio cue `{name}`"
            );
        }
    }

    #[test]
    fn v2_view_meta_and_commands_round_trip_through_bridge() {
        let cmds = [
            r#"{"cmd":"toggle_vacation_rental","id":1}"#,
            r#"{"cmd":"toggle_throttle_heat","id":1}"#,
            r#"{"cmd":"buyout_rival","id":2}"#,
            r#"{"cmd":"sabotage_rival","id":2}"#,
            r#"{"cmd":"set_infra_budgets","heating":80,"transit":90,"waste":75}"#,
            r#"{"cmd":"resolve_dilemma","choice_index":1}"#,
            r#"{"cmd":"court_appeal_or_settle","action":"appeal_bribe"}"#,
            r#"{"cmd":"skim_to_offshore","amount_eur":10000}"#,
            r#"{"cmd":"flee_to_offshore"}"#,
            r#"{"cmd":"undo_last_build"}"#,
            r#"{"cmd":"dismiss_tutorial"}"#,
            r#"{"cmd":"set_difficulty","difficulty":"berlin_hell"}"#,
            r#"{"cmd":"paint_tile","x":4,"z":5}"#,
        ];
        for json in cmds {
            let parsed_cmd: SimCommand =
                serde_json::from_str(json).expect("v2 command parses cleanly");
            let reencoded = serde_json::to_string(&parsed_cmd).expect("v2 command serializes");
            assert_ne!(reencoded, "");
        }

        let mut view = RenderViewState::for_backend("webgpu");
        view.camera_yaw_rad = 1.25;
        view.camera_target_x = 18.0;
        view.camera_target_z = 41.0;
        view.floating_popups.push(FloatingPopupSnapshot {
            id: 9,
            sx: 0.42,
            sy: 0.58,
            age_frac: 0.25,
            text: String::from("+1850"),
            kind: String::from("income"),
        });
        let mut sim = SimState::new_title(99);
        let snap = sim.build_hud_snapshot(view.to_snapshot_meta());
        let json = serde_json::to_string(&snap).expect("v2 HudSnapshot serializes");
        let parsed: HudSnapshot = serde_json::from_str(&json).expect("v2 HudSnapshot parses");
        assert!((parsed.camera_yaw_rad - 1.25).abs() < 1.0e-4);
        assert!((parsed.camera_target_x - 18.0).abs() < 1.0e-4);
        assert!((parsed.camera_target_z - 41.0).abs() < 1.0e-4);
        assert_eq!(parsed.floating_popups.len(), 1);
        assert_eq!(parsed.floating_popups[0].kind, "income");
    }

    #[test]
    fn v3_wave8_commands_round_trip_through_bridge() {
        let _guard = BRIDGE_TEST_LOCK.lock().expect("lock bridge test");
        drop(drain_inbound());

        let payloads = [
            r#"{"cmd":"buy_neutral","id":5}"#,
            r#"{"cmd":"sell_building","id":5}"#,
            r#"{"cmd":"set_all_infra_stance","percent":85}"#,
            r#"{"cmd":"start_game","archetype":"rent_shark","seed":77,"sandbox":true}"#,
            r#"{"cmd":"start_game","archetype":"rent_shark","seed":78}"#,
        ];
        for json in payloads {
            assert!(
                bridge::dispatch_command_json(json),
                "bridge rejected valid command `{json}`"
            );
        }

        let drained = drain_inbound();
        assert_eq!(drained.commands.len(), 5);
        assert_eq!(drained.commands[0], SimCommand::BuyNeutral { id: 5 });
        assert_eq!(drained.commands[1], SimCommand::SellBuilding { id: 5 });
        assert_eq!(
            drained.commands[2],
            SimCommand::SetAllInfraStance { percent: 85 }
        );
        assert_eq!(
            drained.commands[3],
            SimCommand::StartGame {
                archetype: Archetype::RentShark,
                seed: 77,
                sandbox: true,
                scenario: ScenarioId::KreuzKiez,
                mutator: bg_kernel::RunMutator::None,
            }
        );
        assert_eq!(
            drained.commands[4],
            SimCommand::StartGame {
                archetype: Archetype::RentShark,
                seed: 78,
                sandbox: false,
                scenario: ScenarioId::KreuzKiez,
                mutator: bg_kernel::RunMutator::None,
            }
        );
    }

    #[test]
    fn v5_wave11_commands_edge_scroll_and_synergy_links_round_trip() {
        let _guard = BRIDGE_TEST_LOCK.lock().expect("lock bridge test");
        drop(drain_inbound());
        drop(bridge::poll_overlays_json());

        let payloads = [
            r#"{"cmd":"set_tenant_group","id":12,"group":"creatives"}"#,
            r#"{"cmd":"set_courtyard_spec","id":12,"spec":"microlofts"}"#,
            r#"{"cmd":"take_loan","amount_eur":50000}"#,
            r#"{"cmd":"repay_loan","amount_eur":25000}"#,
            r#"{"cmd":"start_game","archetype":"rent_shark","seed":99,"sandbox":false,"scenario":"mitte_spitze"}"#,
            r#"{"cmd":"auction_bid"}"#,
            r#"{"cmd":"auction_pass"}"#,
        ];
        for json in payloads {
            assert!(
                bridge::dispatch_command_json(json),
                "bridge rejected valid Wave 11 command `{json}`"
            );
        }

        let drained = drain_inbound();
        let expected = [
            SimCommand::SetTenantGroup {
                id: 12,
                group: TenantGroup::Creatives,
            },
            SimCommand::SetCourtyardSpec {
                id: 12,
                spec: CourtyardSpec::Microlofts,
            },
            SimCommand::TakeLoan { amount_eur: 50_000 },
            SimCommand::RepayLoan { amount_eur: 25_000 },
            SimCommand::StartGame {
                archetype: Archetype::RentShark,
                seed: 99,
                sandbox: false,
                scenario: ScenarioId::KreuzKiez,
                mutator: bg_kernel::RunMutator::None,
            },
            SimCommand::AuctionBid,
            SimCommand::AuctionPass,
        ];
        assert_eq!(drained.commands, expected);
        for cmd in &drained.commands {
            let encoded = serde_json::to_string(cmd).expect("Wave 11 command serializes");
            let decoded: SimCommand =
                serde_json::from_str(&encoded).expect("Wave 11 command deserializes");
            assert_eq!(&decoded, cmd);
        }

        let mut app = App::new();
        app.init_resource::<Time<()>>()
            .insert_resource(SimWorldResource::new(SimState::new_game(
                Archetype::RentShark,
                19,
            )))
            .insert_resource(RenderViewState::for_backend("webgpu"))
            .insert_resource(DioramaCamera::default())
            .add_plugins(BetongoldAppPlugin);
        app.world_mut().resource_mut::<SimWorldResource>().sim.speed = 0;

        let link = SynergyLinkOverlay {
            from_sx: 0.44,
            from_sy: 0.51,
            to_sx: 0.61,
            to_sy: 0.39,
            delta_pct: 28,
            kind: String::from("hype"),
        };
        app.world_mut()
            .resource_mut::<RenderViewState>()
            .synergy_links = vec![link.clone()];
        bridge::enqueue_camera_action("edge_scroll", 0.0, 0.0);
        app.update();

        assert!(!app.world().resource::<DioramaCamera>().edge_scroll_enabled);
        let overlay_json = bridge::poll_overlays_json();
        assert_ne!(overlay_json, "");
        let parsed: OverlayFramePayload =
            serde_json::from_str(&overlay_json).expect("valid overlay JSON");
        assert_eq!(parsed.synergy_links, vec![link]);

        bridge::enqueue_camera_action("edge_scroll", 1.0, 0.0);
        app.update();
        assert!(app.world().resource::<DioramaCamera>().edge_scroll_enabled);
    }

    #[test]
    fn start_game_focuses_starter_only_when_not_sandbox_and_from_title() {
        let _guard = BRIDGE_TEST_LOCK.lock().expect("lock bridge test");
        drop(drain_inbound());

        let mut app = App::new();
        app.init_resource::<Time<()>>()
            .insert_resource(SimWorldResource::new(SimState::new_title(42)))
            .insert_resource(RenderViewState::for_backend("webgpu"))
            .insert_resource(DioramaCamera::default())
            .add_plugins(BetongoldAppPlugin);

        let initial_dist = app.world().resource::<DioramaCamera>().desired_distance;
        assert!(initial_dist > 30.0);

        assert!(bridge::dispatch_command_json(
            r#"{"cmd":"start_game","archetype":"rent_shark","seed":42,"sandbox":false}"#
        ));
        app.update();

        let sim = &app.world().resource::<SimWorldResource>().sim;
        let rig = app.world().resource::<DioramaCamera>();
        assert_eq!(sim.phase, GamePhase::Playing);
        assert_eq!(sim.unlock_stage, 1);
        assert!((rig.desired_distance - 24.0).abs() < 1.0e-4);
        assert!((rig.desired_target.x - sim.starter_focus_x()).abs() < 1.0e-4);
        assert!((rig.desired_target.z - sim.starter_focus_z()).abs() < 1.0e-4);

        // Sandbox start from Title must NOT zoom in to starter framing.
        let mut sandbox_app = App::new();
        sandbox_app
            .init_resource::<Time<()>>()
            .insert_resource(SimWorldResource::new(SimState::new_title(42)))
            .insert_resource(RenderViewState::for_backend("webgpu"))
            .insert_resource(DioramaCamera::default())
            .add_plugins(BetongoldAppPlugin);
        assert!(bridge::dispatch_command_json(
            r#"{"cmd":"start_game","archetype":"rent_shark","seed":42,"sandbox":true}"#
        ));
        sandbox_app.update();
        let sandbox_sim = &sandbox_app.world().resource::<SimWorldResource>().sim;
        let sandbox_rig = sandbox_app.world().resource::<DioramaCamera>();
        assert_eq!(sandbox_sim.phase, GamePhase::Playing);
        assert_eq!(sandbox_sim.unlock_stage, 6);
        assert!((sandbox_rig.desired_distance - initial_dist).abs() < 1.0e-4);
    }

    #[test]
    fn snapshot_mirror_forces_publish_on_unlock_stage_or_beacon_change() {
        let _guard = BRIDGE_TEST_LOCK.lock().expect("lock bridge test");
        drop(drain_inbound());

        let mut app = App::new();
        app.init_resource::<Time<()>>()
            .insert_resource(SimWorldResource::new(SimState::new_game(
                Archetype::RentShark,
                9,
            )))
            .insert_resource(RenderViewState::for_backend("webgpu"))
            .insert_resource(DioramaCamera::default())
            .add_plugins(BetongoldAppPlugin);
        app.world_mut().resource_mut::<SimWorldResource>().sim.speed = 0;

        app.update();
        let first = bridge::poll_snapshot_json(false);
        assert_ne!(first, "");
        assert_eq!(bridge::poll_snapshot_json(false), "");

        // Mutate unlock_stage WITHOUT bumping revision -> must still publish immediately.
        app.world_mut()
            .resource_mut::<SimWorldResource>()
            .sim
            .unlock_stage = 2;
        app.update();
        let on_stage = bridge::poll_snapshot_json(false);
        assert_ne!(on_stage, "");
        let parsed_stage: HudSnapshot = serde_json::from_str(&on_stage).expect("valid snapshot");
        assert_eq!(parsed_stage.unlock_stage, 2);

        // Mutate beacon_building_id WITHOUT bumping revision -> must still publish immediately.
        app.world_mut()
            .resource_mut::<SimWorldResource>()
            .sim
            .beacon_building_id = Some(999);
        app.update();
        let on_beacon = bridge::poll_snapshot_json(false);
        assert_ne!(on_beacon, "");
        let parsed_beacon: HudSnapshot = serde_json::from_str(&on_beacon).expect("valid snapshot");
        assert_eq!(parsed_beacon.beacon_building_id, Some(999));
    }

    #[test]
    fn overlay_frame_publishes_immediately_on_tiny_camera_and_pin_deltas() {
        let _guard = BRIDGE_TEST_LOCK.lock().expect("lock bridge test");
        drop(drain_inbound());
        drop(bridge::poll_overlays_json());

        let mut app = App::new();
        app.init_resource::<Time<()>>()
            .insert_resource(SimWorldResource::new(SimState::new_game(
                Archetype::RentShark,
                11,
            )))
            .insert_resource(RenderViewState::for_backend("webgpu"))
            .insert_resource(DioramaCamera::default())
            .add_plugins(BetongoldAppPlugin);
        app.world_mut().resource_mut::<SimWorldResource>().sim.speed = 0;

        app.update();
        let initial = bridge::poll_overlays_json();
        assert_ne!(initial, "");
        assert_eq!(bridge::poll_overlays_json(), "");

        // Unchanged frame stays silent.
        app.update();
        assert_eq!(bridge::poll_overlays_json(), "");

        // Sub-epsilon delta stays silent.
        app.world_mut()
            .resource_mut::<RenderViewState>()
            .camera_distance += 1.0e-5;
        app.update();
        assert_eq!(bridge::poll_overlays_json(), "");

        // Delta > 1e-4 on camera_distance publishes immediately (not gated on 4-frame heartbeat).
        app.world_mut()
            .resource_mut::<RenderViewState>()
            .camera_distance = 31.25;
        app.update();
        let zoomed = bridge::poll_overlays_json();
        assert_ne!(zoomed, "");
        let parsed: OverlayFramePayload = serde_json::from_str(&zoomed).expect("valid overlay");
        assert!((parsed.camera_distance - 31.25).abs() < 1.0e-4);

        // Pin position delta > 1e-4 publishes immediately.
        app.world_mut()
            .resource_mut::<RenderViewState>()
            .world_pins
            .push(WorldPinSnapshot {
                sx: 0.45,
                sy: 0.52,
                visible: true,
                kind: WorldPinKind::Squatted,
                building_id: 7,
                label: String::from("squatted"),
                world_x: 26.0,
                world_z: 26.0,
            });
        app.update();
        let with_pin = bridge::poll_overlays_json();
        assert_ne!(with_pin, "");
        let parsed_pin: OverlayFramePayload =
            serde_json::from_str(&with_pin).expect("valid overlay");
        assert_eq!(parsed_pin.world_pins.len(), 1);
        assert_eq!(parsed_pin.world_pins[0].building_id, 7);
    }
}
