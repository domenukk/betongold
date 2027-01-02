//! Zero-`unsafe` synchronized bridge connecting browser `WASM` exports to Bevy ECS systems.

use std::sync::Mutex;

use bg_kernel::{
    AudioCue, CameraMode, FloatingPopupSnapshot, HeatmapMode, HudSnapshot, LightingMood,
    SimCommand, SimState, WorldPinSnapshot, load_preset,
};
use bg_render::{
    BeaconOverlay, HoverTagOverlay, MergeHintOverlay, OwnerBadgeOverlay, SynergyLinkOverlay,
};
use serde::{Deserialize, Serialize};

/// Maximum deterministic ticks accepted in a single [`enqueue_step_ticks`] call.
pub const MAX_STEP_TICKS_PER_CALL: u32 = 60_000;

/// Maximum buffered audio cues retained if the host stops polling snapshots.
const MAX_QUEUED_AUDIO_CUES: usize = 64;

/// View options update submitted from the web shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingViewOptions {
    /// Updated camera framing preset, if parsed.
    pub camera_mode: Option<CameraMode>,
    /// Updated lighting mood, if parsed.
    pub mood: Option<LightingMood>,
    /// Updated heatmap overlay, if parsed.
    pub heatmap: Option<HeatmapMode>,
}

/// Camera action forwarded from the web shell to the `bg_render` camera controller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CameraAction {
    /// Pan camera target horizontally in world/screen-aligned units.
    Pan {
        /// Horizontal delta.
        dx: f32,
        /// Depth delta.
        dy: f32,
    },
    /// Orbit camera azimuth/pitch.
    Orbit {
        /// Yaw delta (radians or scaled input).
        yaw: f32,
        /// Pitch delta (radians or scaled input).
        pitch: f32,
    },
    /// Zoom camera distance in or out.
    Zoom {
        /// Zoom delta.
        delta: f32,
    },
    /// Cycle to the next canonical camera framing preset.
    CycleMode,
    /// Reset camera pose to the default framing of the active preset.
    Reset,
    /// Enable or disable desktop mouse edge-scrolling.
    EdgeScroll {
        /// `true` when edge-scrolling is enabled.
        enabled: bool,
    },
}

impl CameraAction {
    /// Parses a web-bridge camera action name and numeric parameters.
    #[must_use]
    pub fn parse(action: &str, a: f32, b: f32) -> Option<Self> {
        let a_safe = if a.is_finite() { a } else { 0.0 };
        let b_safe = if b.is_finite() { b } else { 0.0 };
        match action {
            "pan" => Some(Self::Pan {
                dx: a_safe,
                dy: b_safe,
            }),
            "orbit" => Some(Self::Orbit {
                yaw: a_safe,
                pitch: b_safe,
            }),
            "zoom" => Some(Self::Zoom { delta: a_safe }),
            "cycle_mode" => Some(Self::CycleMode),
            "reset" => Some(Self::Reset),
            "edge_scroll" => Some(Self::EdgeScroll {
                enabled: a_safe >= 0.5,
            }),
            _ => None,
        }
    }
}

/// Lightweight per-frame overlay payload synchronized on every rendered frame with zero frame lag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OverlayFramePayload {
    /// Current smoothed camera orbit distance in meters (used to scale DOM overlays with zoom).
    pub camera_distance: f32,
    /// Current smoothed camera azimuth yaw in radians.
    pub camera_yaw_rad: f32,
    /// Current smoothed camera target world `X` in meters.
    pub camera_target_x: f32,
    /// Current smoothed camera target world `Z` in meters.
    pub camera_target_z: f32,
    /// Active Wave 8 organic progression stage (`1..=6`).
    pub unlock_stage: u8,
    /// When `true`, HUD overlays stay hidden.
    pub clean_hud: bool,
    /// Projected world-to-screen status/alert pins for the exact rendered frame.
    pub world_pins: Vec<WorldPinSnapshot>,
    /// Projected floating animated popups for the exact rendered frame.
    pub floating_popups: Vec<FloatingPopupSnapshot>,
    /// `true` when the pointer hovers an interactive building or valid build tile.
    #[serde(default)]
    pub hovering_interactive: bool,
    /// Projected onboarding beacon pointer above the active beacon building roof.
    #[serde(default)]
    pub beacon_pin: Option<BeaconOverlay>,
    /// Projected ownership badges above each `Player` and `Rival` non-road building.
    #[serde(default)]
    pub owner_badges: Vec<OwnerBadgeOverlay>,
    /// Projected contextual hover pill above the currently hovered interactive building.
    #[serde(default)]
    pub hover_tag: Option<HoverTagOverlay>,
    /// Projected mergeable cluster hints when `MergeBlock` is active.
    #[serde(default)]
    pub merge_hints: Vec<MergeHintOverlay>,
    /// Projected synergy arc links from a hovered build tile to affected `Player` buildings.
    #[serde(default)]
    pub synergy_links: Vec<SynergyLinkOverlay>,
    /// Normalized `[0..1, 0..1]` projected screen position of the locked placement preview tile.
    #[serde(default)]
    pub preview_screen_pos: Option<[f32; 2]>,
}

#[derive(Debug)]
struct OverlayFrameState {
    latest_json: String,
    dirty: bool,
}

impl OverlayFrameState {
    const fn new() -> Self {
        Self {
            latest_json: String::new(),
            dirty: false,
        }
    }
}

static OVERLAY_FRAME_STATE: Mutex<OverlayFrameState> = Mutex::new(OverlayFrameState::new());

/// Stores the latest serialized [`OverlayFramePayload`] and marks it dirty for polling.
pub fn publish_overlay_json(json: String) {
    let Ok(mut guard) = OVERLAY_FRAME_STATE.lock() else {
        tracing::error!("overlay frame mutex poisoned while publishing");
        return;
    };
    guard.latest_json = json;
    guard.dirty = true;
}

/// Polls the latest serialized [`OverlayFramePayload`], returning an empty string when unchanged.
#[must_use]
pub fn poll_overlays_json() -> String {
    let Ok(mut guard) = OVERLAY_FRAME_STATE.lock() else {
        tracing::error!("overlay frame mutex poisoned while polling");
        return String::new();
    };
    if !guard.dirty {
        return String::new();
    }
    guard.dirty = false;
    guard.latest_json.clone()
}

/// Returns the most recently published serialized [`OverlayFramePayload`] without clearing dirty.
#[must_use]
pub fn latest_overlay_json() -> String {
    let Ok(guard) = OVERLAY_FRAME_STATE.lock() else {
        tracing::error!("overlay frame mutex poisoned while reading latest");
        return String::new();
    };
    guard.latest_json.clone()
}

/// World-space horizontal focus target forwarded from the web shell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraFocusTarget {
    /// Target world `X` in meters.
    pub world_x: f32,
    /// Target world `Z` in meters.
    pub world_z: f32,
}

/// Normalized `[0.0, 1.0]` canvas coordinate for a single-finger touch tap or preview raycast.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasTapPoint {
    /// Normalized horizontal fraction from the canvas left edge (`0.0..=1.0`).
    pub x: f32,
    /// Normalized vertical fraction from the canvas top edge (`0.0..=1.0`).
    pub y: f32,
}

/// Batch of inbound requests drained once per Bevy frame.
#[derive(Debug, Default)]
pub struct DrainedBridgeInput {
    /// Parsed gameplay commands in FIFO order.
    pub commands: Vec<SimCommand>,
    /// Latest validated preset or imported save state to replace the live simulation.
    pub replace_state: Option<SimState>,
    /// Pending view-option override.
    pub view_options: Option<PendingViewOptions>,
    /// Pending `clean_hud` toggle.
    pub clean_hud: Option<bool>,
    /// Pending `pointer_over_ui` flag.
    pub pointer_over_ui: Option<bool>,
    /// Pending single-finger canvas tap coordinate.
    pub canvas_tap: Option<CanvasTapPoint>,
    /// Pending preview-only canvas coordinate (locks preview ghost without placing/selecting).
    pub canvas_preview: Option<CanvasTapPoint>,
    /// When `true`, clears any locked placement preview tile.
    pub clear_preview: bool,
    /// Pending camera focus coordinate.
    pub camera_focus: Option<CameraFocusTarget>,
    /// Pending camera manipulation actions in FIFO order.
    pub camera_actions: Vec<CameraAction>,
    /// Extra deterministic simulation ticks requested via `bg_step_ticks`.
    pub step_ticks: u32,
}

impl DrainedBridgeInput {
    /// Returns `true` if any inbound mutation was queued.
    #[must_use]
    pub const fn has_any(&self) -> bool {
        !self.commands.is_empty()
            || self.replace_state.is_some()
            || self.view_options.is_some()
            || self.clean_hud.is_some()
            || self.pointer_over_ui.is_some()
            || self.canvas_tap.is_some()
            || self.canvas_preview.is_some()
            || self.clear_preview
            || self.camera_focus.is_some()
            || !self.camera_actions.is_empty()
            || self.step_ticks > 0
    }
}

#[derive(Debug)]
struct BridgeState {
    inbound: DrainedBridgeInput,
    latest_snapshot: Option<HudSnapshot>,
    queued_audio: Vec<AudioCue>,
    snapshot_dirty: bool,
    latest_save_json: String,
    booted: bool,
}

impl BridgeState {
    const fn new() -> Self {
        Self {
            inbound: DrainedBridgeInput {
                commands: Vec::new(),
                replace_state: None,
                view_options: None,
                clean_hud: None,
                pointer_over_ui: None,
                canvas_tap: None,
                canvas_preview: None,
                clear_preview: false,
                camera_focus: None,
                camera_actions: Vec::new(),
                step_ticks: 0,
            },
            latest_snapshot: None,
            queued_audio: Vec::new(),
            snapshot_dirty: false,
            latest_save_json: String::new(),
            booted: false,
        }
    }
}

static BRIDGE: Mutex<BridgeState> = Mutex::new(BridgeState::new());

/// Marks the Bevy application as booted, returning `false` if already booted.
#[must_use]
pub fn claim_boot_once() -> bool {
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned during boot");
        return false;
    };
    if guard.booted {
        return false;
    }
    guard.booted = true;
    true
}

/// Parses a `JSON`-encoded [`SimCommand`] and queues it for the next ECS tick.
///
/// Returns `true` when the command parsed cleanly and was enqueued.
#[must_use]
pub fn dispatch_command_json(json: &str) -> bool {
    let cmd: SimCommand = match serde_json::from_str(json) {
        Ok(parsed) => parsed,
        Err(err) => {
            tracing::warn!(error = %err, "rejected malformed SimCommand JSON");
            return false;
        }
    };
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while dispatching command");
        return false;
    };
    guard.inbound.commands.push(cmd);
    true
}

/// Queues camera mode, lighting mood, and heatmap updates from `snake_case` slugs.
pub fn set_view_options(camera_mode: &str, mood: &str, heatmap: &str) {
    let parsed_camera = if camera_mode.is_empty() {
        None
    } else {
        CameraMode::from_slug(camera_mode)
    };
    let parsed_mood = if mood.is_empty() {
        None
    } else {
        LightingMood::from_slug(mood)
    };
    let parsed_heatmap = if heatmap.is_empty() {
        None
    } else {
        HeatmapMode::from_slug(heatmap)
    };
    if parsed_camera.is_none() && parsed_mood.is_none() && parsed_heatmap.is_none() {
        return;
    }
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while updating view options");
        return;
    };
    let merged = match guard.inbound.view_options {
        Some(prev) => PendingViewOptions {
            camera_mode: parsed_camera.or(prev.camera_mode),
            mood: parsed_mood.or(prev.mood),
            heatmap: parsed_heatmap.or(prev.heatmap),
        },
        None => PendingViewOptions {
            camera_mode: parsed_camera,
            mood: parsed_mood,
            heatmap: parsed_heatmap,
        },
    };
    guard.inbound.view_options = Some(merged);
}

/// Queues a `clean_hud` toggle for the renderer/snapshot metadata.
pub fn set_clean_hud(enabled: bool) {
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while updating clean_hud");
        return;
    };
    guard.inbound.clean_hud = Some(enabled);
}

/// Queues a `pointer_over_ui` update for world picking and camera drag gating.
pub fn set_pointer_over_ui(over: bool) {
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while updating pointer_over_ui");
        return;
    };
    guard.inbound.pointer_over_ui = Some(over);
}

/// Queues a single-finger canvas tap in normalized `[0.0, 1.0]` canvas coordinates for 3D ray picking.
pub fn enqueue_canvas_tap(x: f32, y: f32) {
    if !x.is_finite() || !y.is_finite() || !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return;
    }
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while queuing canvas_tap");
        return;
    };
    guard.inbound.canvas_tap = Some(CanvasTapPoint { x, y });
}

/// Queues a preview-only canvas raycast in normalized `[0.0, 1.0]` canvas coordinates (locks 3D ghost without placing).
pub fn enqueue_canvas_preview(x: f32, y: f32) {
    if !x.is_finite() || !y.is_finite() || !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return;
    }
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while queuing canvas_preview");
        return;
    };
    guard.inbound.clear_preview = false;
    guard.inbound.canvas_preview = Some(CanvasTapPoint { x, y });
}

/// Queues clearing any locked placement preview tile.
pub fn enqueue_clear_preview() {
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while queuing clear_preview");
        return;
    };
    guard.inbound.canvas_preview = None;
    guard.inbound.clear_preview = true;
}

/// Queues a camera focus jump to `(world_x, world_z)` meters.
pub fn set_camera_focus(world_x: f32, world_z: f32) {
    if !world_x.is_finite() || !world_z.is_finite() {
        return;
    }
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while updating camera_focus");
        return;
    };
    guard.inbound.camera_focus = Some(CameraFocusTarget { world_x, world_z });
}

/// Parses and queues a camera manipulation action.
pub fn enqueue_camera_action(action: &str, a: f32, b: f32) {
    let Some(parsed) = CameraAction::parse(action, a, b) else {
        tracing::warn!(action, "ignored unknown camera action");
        return;
    };
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while queuing camera action");
        return;
    };
    guard.inbound.camera_actions.push(parsed);
}

/// Validates and queues a canonical `--gamestate` preset replacement.
#[must_use]
pub fn load_gamestate_slug(slug: &str) -> bool {
    let state = match load_preset(slug) {
        Ok(preset) => preset,
        Err(err) => {
            tracing::warn!(slug, error = %err, "rejected unknown gamestate preset");
            return false;
        }
    };
    queue_state_replacement(state)
}

/// Validates a save `JSON` payload and queues it to replace the active simulation state.
#[must_use]
pub fn import_save_json(json: &str) -> bool {
    let state = match SimState::import_save_json(json) {
        Ok(loaded) => loaded,
        Err(err) => {
            tracing::warn!(error = %err, "rejected invalid save JSON");
            return false;
        }
    };
    queue_state_replacement(state)
}

fn queue_state_replacement(state: SimState) -> bool {
    let save_cache = state.export_save_json().unwrap_or_default();
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while queuing state replacement");
        return false;
    };
    guard.inbound.replace_state = Some(state);
    guard.inbound.commands.clear();
    guard.inbound.step_ticks = 0;
    if !save_cache.is_empty() {
        guard.latest_save_json = save_cache;
    }
    guard.snapshot_dirty = true;
    true
}

/// Queues `count` extra deterministic simulation ticks for automated verification.
pub fn enqueue_step_ticks(count: u32) {
    let clamped = count.min(MAX_STEP_TICKS_PER_CALL);
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while queuing step ticks");
        return;
    };
    guard.inbound.step_ticks = guard
        .inbound
        .step_ticks
        .saturating_add(clamped)
        .min(MAX_STEP_TICKS_PER_CALL);
}

/// Drains all pending inbound messages for the current Bevy frame.
#[must_use]
pub fn drain_inbound() -> DrainedBridgeInput {
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while draining inbound input");
        return DrainedBridgeInput::default();
    };
    std::mem::take(&mut guard.inbound)
}

/// Appends audio cues into the snapshot queue so cues emitted between polls are never dropped.
pub fn push_audio_cues(cues: impl IntoIterator<Item = AudioCue>) {
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while pushing audio cues");
        return;
    };
    append_bounded_audio(&mut guard.queued_audio, cues);
}

/// Stores the latest [`HudSnapshot`], preserving any unpolled audio cues across frames.
pub fn publish_snapshot(mut snapshot: HudSnapshot) {
    let drained_audio = std::mem::take(&mut snapshot.pending_audio);
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while publishing snapshot");
        return;
    };
    append_bounded_audio(&mut guard.queued_audio, drained_audio);
    guard.latest_snapshot = Some(snapshot);
    guard.snapshot_dirty = true;
}

/// Updates the cached versioned save `JSON` snapshot returned by [`export_save_json`].
pub fn update_save_cache(save_json: String) {
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while updating save cache");
        return;
    };
    guard.latest_save_json = save_json;
}

/// Returns the most recently cached versioned save `JSON` string (or empty string before boot).
#[must_use]
pub fn export_save_json() -> String {
    let Ok(guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while exporting save JSON");
        return String::new();
    };
    guard.latest_save_json.clone()
}

/// Polls the latest [`HudSnapshot`] serialized as `JSON`.
///
/// Returns an empty string when `force` is `false` and neither the snapshot nor queued audio cues
/// changed since the previous poll. Drains queued `pending_audio` whenever a snapshot is returned.
#[must_use]
pub fn poll_snapshot_json(force: bool) -> String {
    let Ok(mut guard) = BRIDGE.lock() else {
        tracing::error!("bridge mutex poisoned while polling snapshot");
        return String::new();
    };
    if !force && !guard.snapshot_dirty && guard.queued_audio.is_empty() {
        return String::new();
    }
    let audio = std::mem::take(&mut guard.queued_audio);
    let Some(snapshot) = guard.latest_snapshot.as_mut() else {
        guard.queued_audio = audio;
        return String::new();
    };
    snapshot.pending_audio = audio;
    let serialized = match serde_json::to_string(snapshot) {
        Ok(json) => json,
        Err(err) => {
            tracing::error!(error = %err, "failed to serialize HudSnapshot");
            String::new()
        }
    };
    snapshot.pending_audio.clear();
    guard.snapshot_dirty = false;
    serialized
}

fn append_bounded_audio(queue: &mut Vec<AudioCue>, cues: impl IntoIterator<Item = AudioCue>) {
    for cue in cues {
        if queue.len() >= MAX_QUEUED_AUDIO_CUES {
            let evicted = queue.remove(0);
            tracing::trace!(cue = ?evicted, "dropped oldest queued audio cue");
        }
        queue.push(cue);
    }
}

#[cfg(test)]
pub(crate) static TEST_BRIDGE_LOCK: Mutex<()> = Mutex::new(());

#[cfg(test)]
mod tests {
    use bg_kernel::ViewSnapshotMeta;

    use super::*;

    #[test]
    fn camera_action_parses_known_actions_and_sanitizes_nan() {
        assert_eq!(
            CameraAction::parse("pan", f32::NAN, 2.5),
            Some(CameraAction::Pan { dx: 0.0, dy: 2.5 })
        );
        assert_eq!(
            CameraAction::parse("zoom", -1.0, 0.0),
            Some(CameraAction::Zoom { delta: -1.0 })
        );
        assert_eq!(
            CameraAction::parse("cycle_mode", 0.0, 0.0),
            Some(CameraAction::CycleMode)
        );
        assert_eq!(
            CameraAction::parse("reset", 0.0, 0.0),
            Some(CameraAction::Reset)
        );
        assert_eq!(
            CameraAction::parse("edge_scroll", 1.0, 0.0),
            Some(CameraAction::EdgeScroll { enabled: true })
        );
        assert_eq!(
            CameraAction::parse("edge_scroll", 0.0, 0.0),
            Some(CameraAction::EdgeScroll { enabled: false })
        );
        assert_eq!(
            CameraAction::parse("edge_scroll", f32::NAN, 0.0),
            Some(CameraAction::EdgeScroll { enabled: false })
        );
        assert_eq!(CameraAction::parse("invalid", 0.0, 0.0), None);
    }

    #[test]
    fn canvas_tap_enqueues_valid_coords_and_ignores_invalid() {
        let _guard = TEST_BRIDGE_LOCK.lock().expect("lock bridge test");
        drop(drain_inbound());
        enqueue_canvas_tap(f32::NAN, 0.2);
        enqueue_canvas_tap(-0.05, 0.4);
        enqueue_canvas_tap(1.2, 0.4);
        assert!(drain_inbound().canvas_tap.is_none());
        enqueue_canvas_tap(0.5, 0.72);
        let drained = drain_inbound();
        assert_eq!(drained.canvas_tap, Some(CanvasTapPoint { x: 0.5, y: 0.72 }));
    }

    #[test]
    fn canvas_preview_and_clear_preview_round_trip() {
        let _guard = TEST_BRIDGE_LOCK.lock().expect("lock bridge test");
        drop(drain_inbound());
        enqueue_canvas_preview(f32::INFINITY, 0.1);
        enqueue_canvas_preview(0.4, 1.05);
        assert!(drain_inbound().canvas_preview.is_none());
        enqueue_canvas_preview(0.36, 0.75);
        let previewed = drain_inbound();
        assert_eq!(
            previewed.canvas_preview,
            Some(CanvasTapPoint { x: 0.36, y: 0.75 })
        );
        assert!(!previewed.clear_preview);

        enqueue_canvas_preview(0.25, 0.5);
        enqueue_clear_preview();
        let cleared = drain_inbound();
        assert!(cleared.canvas_preview.is_none());
        assert!(cleared.clear_preview);
    }

    #[test]
    fn bridge_preserves_audio_across_multiple_publishes_and_drains_on_poll() {
        let _guard = TEST_BRIDGE_LOCK.lock().expect("lock bridge test");
        drop(drain_inbound());
        let mut sim = SimState::new_title(42);
        let mut snap1 = sim.build_hud_snapshot(ViewSnapshotMeta::default());
        snap1.pending_audio = vec![AudioCue::BuildPlace];
        publish_snapshot(snap1);

        let mut snap2 = sim.build_hud_snapshot(ViewSnapshotMeta::default());
        snap2.pending_audio = vec![AudioCue::CoinPayout];
        publish_snapshot(snap2);

        let first = poll_snapshot_json(false);
        assert_ne!(first, "");
        let parsed: HudSnapshot = serde_json::from_str(&first).expect("valid snapshot JSON");
        assert!(parsed.pending_audio.contains(&AudioCue::BuildPlace));
        assert!(parsed.pending_audio.contains(&AudioCue::CoinPayout));

        // Second non-forced poll with no changes returns empty string.
        assert_eq!(poll_snapshot_json(false), "");

        // Forced poll returns snapshot again with empty pending_audio.
        let forced = poll_snapshot_json(true);
        let parsed_forced: HudSnapshot = serde_json::from_str(&forced).expect("valid forced JSON");
        assert_eq!(parsed_forced.pending_audio, Vec::new());
    }
}
