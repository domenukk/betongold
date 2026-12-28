//! Native headless Vulkan (`software_lavapipe`) offscreen screenshot and video-frame capture.

use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};

use bevy::{
    app::{App, AppExit, Last, PluginGroup, PreUpdate, RunMode, ScheduleRunnerPlugin},
    asset::{AssetMetaCheck, AssetPlugin},
    ecs::{
        entity::Entity,
        message::MessageWriter,
        observer::On,
        resource::Resource,
        system::{Commands, Res, ResMut},
    },
    log::{Level, LogPlugin},
    prelude::DefaultPlugins,
    render::{
        RenderPlugin,
        gpu_readback::{Readback, ReadbackComplete},
        pipelined_rendering::PipelinedRenderingPlugin,
        render_resource::PollType,
        renderer::{RenderAdapterInfo, RenderDevice},
        settings::{Backends, PowerPreference, RenderCreation, WgpuSettings},
    },
    time::TimeUpdateStrategy,
    window::{ExitCondition, WindowPlugin},
};
use bg_kernel::{LightingMood, SIM_DT, load_preset};
use bg_render::{
    BetongoldRenderConfig, BetongoldRenderPlugin, DioramaCamera, OffscreenRenderTarget,
    RenderViewState, SimWorldResource,
};
use glam::Vec3;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    readback::{FrameStats, save_rgba_png},
    views::ViewSpec,
};

/// Minimum number of settle frames rendered before requesting GPU readback.
pub const MIN_SETTLE_FRAMES: u32 = 4;

/// Default number of settle frames rendered per canonical shot to stabilize shadows and VFX.
pub const DEFAULT_SETTLE_FRAMES: u32 = 6;

/// Hard frame cap while awaiting a single `Readback::texture` completion to avoid infinite hangs.
const MAX_READBACK_WAIT_FRAMES: u32 = 120;

/// Simulation ticks stepped per rendered video frame (`2` ticks at `60 Hz` yields lively motion).
const VIDEO_SIM_TICKS_PER_FRAME: u32 = 2;

/// Total horizontal orbit sweep amplitude (`radians`) applied during `--video-view`.
const VIDEO_ORBIT_SWEEP_RAD: f32 = 0.52;

/// Error returned when a headless capture job fails.
#[derive(Debug, Error)]
pub enum CaptureError {
    /// Capture job was constructed with an invalid preset or lighting mood.
    #[error("invalid capture job `{view}`: {reason}")]
    InvalidView {
        /// View name.
        view: String,
        /// Validation reason.
        reason: String,
    },
    /// GPU readback timed out or produced a decoding/encoding failure.
    #[error("capture readback failed: {0}")]
    Readback(String),
    /// Requested an empty capture list.
    #[error("no views requested for capture")]
    EmptyJobList,
}

/// Requested capture mode for [`run_headless_capture`].
#[derive(Debug, Clone)]
pub enum CaptureModeRequest {
    /// Capture one still `PNG` per canonical [`ViewSpec`].
    Views(Vec<ViewSpec>),
    /// Capture `frames` sequential orbiting `PNG` frames (`frame_0000.png`..) from `view`.
    Video {
        /// Base camera view from `views.json`.
        view: ViewSpec,
        /// Number of sequential frames to render.
        frames: u32,
    },
}

/// Input parameters for [`run_headless_capture`].
#[derive(Debug, Clone)]
pub struct CaptureRequest {
    /// Target output directory for rendered `PNG` files.
    pub out_dir: PathBuf,
    /// Framebuffer width in pixels.
    pub width: u32,
    /// Framebuffer height in pixels.
    pub height: u32,
    /// Settle frames rendered before readback (clamped to `>= 4`).
    pub settle_frames: u32,
    /// Capture mode (still views or sequential video frames).
    pub mode: CaptureModeRequest,
}

/// Single captured frame entry returned in [`CaptureReport`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapturedFrameEntry {
    /// Logical shot label (view name or `frame_XXXX`).
    pub label: String,
    /// Absolute or output path of the written `PNG`.
    pub path: String,
    /// Preset gamestate slug rendered for this shot.
    pub gamestate: String,
    /// Lighting mood rendered for this shot.
    pub mood: String,
    /// Pixel luma and file-size diagnostics.
    pub stats: FrameStats,
}

/// Summary report emitted after a headless Vulkan capture completes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaptureReport {
    /// Active `wgpu` adapter name reported by `RenderAdapterInfo`.
    pub adapter_name: String,
    /// Target framebuffer width in pixels.
    pub width: u32,
    /// Target framebuffer height in pixels.
    pub height: u32,
    /// Output directory where `PNG` files were written.
    pub out_dir: String,
    /// Ordered list of captured `PNG` frames.
    pub frames: Vec<CapturedFrameEntry>,
}

#[derive(Debug, Clone)]
struct PlannedShot {
    label: String,
    out_path: PathBuf,
    gamestate: String,
    mood: LightingMood,
    eye: Vec3,
    target: Vec3,
    fov_deg: f32,
    clean_hud: bool,
    reload_preset: bool,
    settle_frames: u32,
    sim_ticks_before_settle: u32,
}

#[derive(Debug, Default)]
struct SharedReadbackState {
    adapter_name: String,
    pending_raw: Option<Vec<u8>>,
    captured: Vec<CapturedFrameEntry>,
    error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DriverPhase {
    PrepareShot,
    Settling { remaining: u32 },
    AwaitReadback { entity: Entity, waited: u32 },
    Done,
}

#[derive(Debug, Resource)]
struct CaptureDriver {
    shots: Vec<PlannedShot>,
    index: usize,
    width: u32,
    height: u32,
    phase: DriverPhase,
    exit_sent: bool,
    row_scratch: Vec<u8>,
    shared: Arc<Mutex<SharedReadbackState>>,
}

/// Executes a headless offscreen Vulkan capture and writes `PNG` files into `request.out_dir`.
///
/// # Errors
/// Returns [`CaptureError`] if any view spec is invalid, the job list is empty, or GPU readback /
/// `PNG` encoding fails.
pub fn run_headless_capture(request: &CaptureRequest) -> Result<CaptureReport, CaptureError> {
    let settle = request.settle_frames.max(MIN_SETTLE_FRAMES);
    let shots = build_shot_plan(&request.mode, &request.out_dir, settle)?;
    if shots.is_empty() {
        return Err(CaptureError::EmptyJobList);
    }

    let shared = Arc::new(Mutex::new(SharedReadbackState::default()));
    let driver = CaptureDriver {
        shots,
        index: 0,
        width: request.width,
        height: request.height,
        phase: DriverPhase::PrepareShot,
        exit_sent: false,
        row_scratch: Vec::new(),
        shared: Arc::clone(&shared),
    };

    let render_config = BetongoldRenderConfig::native_headless(request.width, request.height);
    let mut default_plugins = DefaultPlugins
        .set(LogPlugin {
            level: Level::WARN,
            filter: String::from("wgpu=error,naga=warn,bevy_render=warn"),
            ..LogPlugin::default()
        })
        .set(AssetPlugin {
            meta_check: AssetMetaCheck::Never,
            ..AssetPlugin::default()
        })
        .set(WindowPlugin {
            primary_window: None,
            exit_condition: ExitCondition::DontExit,
            ..WindowPlugin::default()
        })
        .set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(WgpuSettings {
                backends: Some(Backends::VULKAN),
                power_preference: PowerPreference::HighPerformance,
                ..WgpuSettings::default()
            })),
            synchronous_pipeline_compilation: true,
            ..RenderPlugin::default()
        });
    if default_plugins.contains::<PipelinedRenderingPlugin>() {
        default_plugins = default_plugins.disable::<PipelinedRenderingPlugin>();
    }

    let mut app = App::new();
    app.add_plugins(default_plugins)
        .add_plugins(ScheduleRunnerPlugin {
            run_mode: RunMode::Loop { wait: None },
        })
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            SIM_DT,
        )))
        .insert_resource(driver)
        .add_plugins(BetongoldRenderPlugin::new(render_config))
        .add_observer(on_capture_readback_complete)
        .add_systems(PreUpdate, drive_capture_system)
        .add_systems(Last, poll_gpu_for_readback_system);

    let exit = app.run();
    let result = shared.lock().map_or_else(
        |_| Err(CaptureError::Readback(String::from("mutex poisoned"))),
        |state| {
            if let Some(err) = &state.error {
                return Err(CaptureError::Readback(err.clone()));
            }
            if exit.is_error() && state.captured.is_empty() {
                return Err(CaptureError::Readback(String::from(
                    "Bevy headless app exited with error status",
                )));
            }
            Ok(CaptureReport {
                adapter_name: state.adapter_name.clone(),
                width: request.width,
                height: request.height,
                out_dir: request.out_dir.display().to_string(),
                frames: state.captured.clone(),
            })
        },
    )?;

    Ok(result)
}

fn build_shot_plan(
    mode: &CaptureModeRequest,
    out_dir: &Path,
    settle_frames: u32,
) -> Result<Vec<PlannedShot>, CaptureError> {
    match mode {
        CaptureModeRequest::Views(views) => {
            let mut shots = Vec::with_capacity(views.len());
            for view in views {
                let mood = parse_view_mood(view)?;
                validate_view_preset(view)?;
                shots.push(PlannedShot {
                    label: view.name.clone(),
                    out_path: out_dir.join(format!("{}.png", view.name)),
                    gamestate: view.gamestate.clone(),
                    mood,
                    eye: view.eye(),
                    target: view.target(),
                    fov_deg: view.fov_deg,
                    clean_hud: view.clean_hud,
                    reload_preset: true,
                    settle_frames,
                    sim_ticks_before_settle: 24,
                });
            }
            Ok(shots)
        }
        CaptureModeRequest::Video { view, frames } => {
            let mood = parse_view_mood(view)?;
            validate_view_preset(view)?;
            let count = (*frames).max(1);
            let count_usize = usize::try_from(count).unwrap_or(1);
            let denom = f32::from(u16::try_from(count.saturating_sub(1)).unwrap_or(1)).max(1.0);
            let mut shots = Vec::with_capacity(count_usize);
            for frame_idx in 0..count {
                let t = f32::from(u16::try_from(frame_idx).unwrap_or(0)) / denom;
                let eye = orbit_eye_for_t(view.eye(), view.target(), t);
                shots.push(PlannedShot {
                    label: format!("frame_{frame_idx:04}"),
                    out_path: out_dir.join(format!("frame_{frame_idx:04}.png")),
                    gamestate: view.gamestate.clone(),
                    mood,
                    eye,
                    target: view.target(),
                    fov_deg: view.fov_deg,
                    clean_hud: true,
                    reload_preset: frame_idx == 0,
                    settle_frames: if frame_idx == 0 { settle_frames } else { 0 },
                    sim_ticks_before_settle: if frame_idx == 0 {
                        24
                    } else {
                        VIDEO_SIM_TICKS_PER_FRAME
                    },
                });
            }
            Ok(shots)
        }
    }
}

fn parse_view_mood(view: &ViewSpec) -> Result<LightingMood, CaptureError> {
    LightingMood::from_slug(&view.mood).ok_or_else(|| CaptureError::InvalidView {
        view: view.name.clone(),
        reason: format!("unknown mood `{}`", view.mood),
    })
}

fn validate_view_preset(view: &ViewSpec) -> Result<(), CaptureError> {
    if load_preset(&view.gamestate).is_err() {
        return Err(CaptureError::InvalidView {
            view: view.name.clone(),
            reason: format!("unknown gamestate preset `{}`", view.gamestate),
        });
    }
    Ok(())
}

/// Computes a smooth gentle camera orbit position around `target` for normalized `t` in `[0, 1]`.
#[must_use]
pub fn orbit_eye_for_t(base_eye: Vec3, target: Vec3, t: f32) -> Vec3 {
    let clamped = t.clamp(0.0, 1.0);
    let offset = base_eye - target;
    let angle = (clamped - 0.5) * VIDEO_ORBIT_SWEEP_RAD;
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let rx = offset.x.mul_add(cos_a, -offset.z * sin_a);
    let rz = offset.x.mul_add(sin_a, offset.z * cos_a);
    let bob_y = (clamped * core::f32::consts::TAU).sin() * 0.65;
    target + Vec3::new(rx, offset.y + bob_y, rz)
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
#[expect(
    clippy::too_many_arguments,
    reason = "Single headless capture state-machine system coordinating ECS resources"
)]
fn drive_capture_system(
    mut commands: Commands<'_, '_>,
    mut driver: ResMut<'_, CaptureDriver>,
    mut sim_res: ResMut<'_, SimWorldResource>,
    mut view: ResMut<'_, RenderViewState>,
    mut rig: ResMut<'_, DioramaCamera>,
    target_opt: Option<Res<'_, OffscreenRenderTarget>>,
    adapter_info: Option<Res<'_, RenderAdapterInfo>>,
    mut app_exit: MessageWriter<'_, AppExit>,
) {
    if driver.exit_sent {
        return;
    }
    rig.input_blocked = true;
    record_adapter_name(adapter_info.as_deref(), &driver.shared);

    match driver.phase {
        DriverPhase::PrepareShot => {
            prepare_current_shot(
                &mut driver,
                &mut sim_res,
                &mut view,
                &mut rig,
                &mut app_exit,
            );
        }
        DriverPhase::Settling { remaining } => {
            sim_res.sim.step_tick();
            if remaining > 1 {
                driver.phase = DriverPhase::Settling {
                    remaining: remaining - 1,
                };
            } else if let Some(target) = target_opt.as_deref() {
                let entity = commands.spawn(Readback::texture(target.image.clone())).id();
                driver.phase = DriverPhase::AwaitReadback { entity, waited: 0 };
            }
        }
        DriverPhase::AwaitReadback { entity, waited } => {
            handle_readback_wait(&mut commands, &mut driver, entity, waited, &mut app_exit);
        }
        DriverPhase::Done => {
            finish_with_exit(&mut driver, &mut app_exit, AppExit::Success);
        }
    }
}

fn prepare_current_shot(
    driver: &mut CaptureDriver,
    sim_res: &mut SimWorldResource,
    view: &mut RenderViewState,
    rig: &mut DioramaCamera,
    app_exit: &mut MessageWriter<'_, AppExit>,
) {
    let Some(shot) = driver.shots.get(driver.index).cloned() else {
        driver.phase = DriverPhase::Done;
        finish_with_exit(driver, app_exit, AppExit::Success);
        return;
    };

    if shot.reload_preset {
        match load_preset(&shot.gamestate) {
            Ok(mut loaded) => {
                for _ in 0..shot.sim_ticks_before_settle {
                    loaded.step_tick();
                }
                sim_res.replace(loaded);
            }
            Err(err) => {
                record_error(
                    &driver.shared,
                    format!("failed to load preset `{}`: {err}", shot.gamestate),
                );
                finish_with_exit(driver, app_exit, AppExit::error());
                return;
            }
        }
    } else {
        for _ in 0..shot.sim_ticks_before_settle {
            sim_res.sim.step_tick();
        }
    }

    view.mood = shot.mood;
    view.clean_hud = shot.clean_hud;
    rig.set_exact_pose(shot.eye, shot.target, shot.fov_deg);

    // Ensure at least 1 rendered frame after preparation before spawning `Readback::texture`.
    let settle_ticks = shot.settle_frames.max(1);
    driver.phase = DriverPhase::Settling {
        remaining: settle_ticks,
    };
}

fn handle_readback_wait(
    commands: &mut Commands<'_, '_>,
    driver: &mut CaptureDriver,
    entity: Entity,
    waited: u32,
    app_exit: &mut MessageWriter<'_, AppExit>,
) {
    let raw_opt = match driver.shared.lock() {
        Ok(mut state) => state.pending_raw.take(),
        Err(_) => None,
    };
    let Some(raw) = raw_opt else {
        let next_waited = waited.saturating_add(1);
        if next_waited >= MAX_READBACK_WAIT_FRAMES {
            commands.entity(entity).despawn();
            record_error(
                &driver.shared,
                format!("timed out waiting for GPU readback after {next_waited} frames"),
            );
            finish_with_exit(driver, app_exit, AppExit::error());
        } else {
            driver.phase = DriverPhase::AwaitReadback {
                entity,
                waited: next_waited,
            };
        }
        return;
    };

    commands.entity(entity).despawn();
    let Some(shot) = driver.shots.get(driver.index).cloned() else {
        driver.phase = DriverPhase::Done;
        return;
    };
    let mut scratch = std::mem::take(&mut driver.row_scratch);
    let save_res = save_rgba_png(
        &shot.out_path,
        &raw,
        driver.width,
        driver.height,
        &mut scratch,
    );
    driver.row_scratch = scratch;

    match save_res {
        Ok(stats) => {
            tracing::info!(
                label = %shot.label,
                path = %shot.out_path.display(),
                mean_luma = stats.mean_luma,
                file_bytes = stats.file_bytes,
                "captured headless frame"
            );
            if let Ok(mut state) = driver.shared.lock() {
                state.captured.push(CapturedFrameEntry {
                    label: shot.label,
                    path: shot.out_path.display().to_string(),
                    gamestate: shot.gamestate,
                    mood: String::from(shot.mood.as_str()),
                    stats,
                });
            }
            driver.index = driver.index.saturating_add(1);
            if driver.index >= driver.shots.len() {
                driver.phase = DriverPhase::Done;
                finish_with_exit(driver, app_exit, AppExit::Success);
            } else {
                driver.phase = DriverPhase::PrepareShot;
            }
        }
        Err(err) => {
            record_error(&driver.shared, err.to_string());
            finish_with_exit(driver, app_exit, AppExit::error());
        }
    }
}

fn record_adapter_name(
    info_opt: Option<&RenderAdapterInfo>,
    shared: &Arc<Mutex<SharedReadbackState>>,
) {
    if let Some(info) = info_opt
        && let Ok(mut state) = shared.lock()
        && state.adapter_name.is_empty()
    {
        info.name.trim().clone_into(&mut state.adapter_name);
    }
}

fn record_error(shared: &Arc<Mutex<SharedReadbackState>>, message: String) {
    tracing::error!(error = %message, "headless capture error");
    if let Ok(mut state) = shared.lock()
        && state.error.is_none()
    {
        state.error = Some(message);
    }
}

fn finish_with_exit(
    driver: &mut CaptureDriver,
    app_exit: &mut MessageWriter<'_, AppExit>,
    code: AppExit,
) {
    driver.exit_sent = true;
    driver.phase = DriverPhase::Done;
    let msg_id = app_exit.write(code);
    tracing::debug!(?msg_id, "queued headless capture exit");
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy observer SystemParam requires pass-by-value"
)]
fn on_capture_readback_complete(
    trigger: On<'_, '_, ReadbackComplete>,
    driver: Res<'_, CaptureDriver>,
) {
    let DriverPhase::AwaitReadback { entity, .. } = driver.phase else {
        return;
    };
    let event = trigger.event();
    if event.entity != entity {
        return;
    }
    if let Ok(mut state) = driver.shared.lock() {
        state.pending_raw = Some(event.data.clone());
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy SystemParam requires pass-by-value"
)]
fn poll_gpu_for_readback_system(
    driver: Res<'_, CaptureDriver>,
    render_device: Option<Res<'_, RenderDevice>>,
) {
    if !matches!(driver.phase, DriverPhase::AwaitReadback { .. }) {
        return;
    }
    if let Some(dev) = render_device.as_deref()
        && let Err(err) = dev.poll(PollType::wait_indefinitely())
    {
        tracing::warn!(error = ?err, "RenderDevice::poll returned error during capture");
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3Swizzles;

    use super::*;

    #[test]
    fn orbit_eye_preserves_horizontal_radius() {
        let base = Vec3::new(52.0, 42.0, 56.0);
        let target = Vec3::new(32.0, 4.0, 32.0);
        let base_r = (base - target).xz().length();
        let mid = orbit_eye_for_t(base, target, 0.5);
        assert!((mid - base).length() < 1.0e-4);
        let end = orbit_eye_for_t(base, target, 1.0);
        let end_r = (end - target).xz().length();
        assert!((end_r - base_r).abs() < 1.0e-3);
    }
}
