//! Headless CPU preset verification, `6,000`-tick benchmark, and balance tournament runners.

use std::time::Instant;

use bg_kernel::{
    ALL_PRESET_SLUGS, SimState, TournamentReport, load_preset, run_balance_tournament,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Number of simulation ticks stepped for each preset during verification.
pub const PRESET_VERIFY_TICKS: u32 = 300;

/// Number of simulation ticks stepped on `endgame_empire` during `--cpu-bench` (`100` sim-seconds).
pub const CPU_BENCH_TICKS: u32 = 6_000;

/// Preset slug targeted by `--cpu-bench`.
pub const CPU_BENCH_PRESET: &str = "endgame_empire";

/// Error returned if a headless CPU verification check fails.
#[derive(Debug, Error)]
pub enum BenchError {
    /// Failed to load a canonical preset slug.
    #[error("failed to load preset `{slug}`: {message}")]
    PresetLoad {
        /// Preset slug.
        slug: String,
        /// Kernel error description.
        message: String,
    },
    /// Preset entered an invalid or non-finite state after stepping.
    #[error("preset `{slug}` became invalid/non-finite after {ticks} ticks")]
    PresetInvalid {
        /// Preset slug.
        slug: String,
        /// Number of ticks stepped before failure.
        ticks: u32,
    },
    /// Preset failed versioned save/load round-trip or checksum identity.
    #[error("preset `{slug}` save/load round-trip failed: {reason}")]
    SaveRoundTrip {
        /// Preset slug.
        slug: String,
        /// Failure detail.
        reason: String,
    },
}

/// Verification summary for a single canonical `--gamestate` preset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresetCheckResult {
    /// Canonical preset slug.
    pub slug: String,
    /// Number of buildings present after stepping.
    pub building_count: usize,
    /// Number of ticks stepped (`300`).
    pub ticks_stepped: u32,
    /// `BLAKE3` 16-hex-char checksum after stepping.
    pub checksum_hex: String,
    /// Whether `is_finite_and_valid()` held after stepping and after reload.
    pub finite_and_valid: bool,
    /// Whether `export_save_json` -> `import_save_json` preserved checksum identically.
    pub round_trip_ok: bool,
    /// Whether checksum matched across a fresh second deterministic run.
    pub deterministic_ok: bool,
}

/// Aggregate result of `--verify-all-presets`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresetVerificationReport {
    /// `true` when every preset passed all checks.
    pub all_passed: bool,
    /// Per-preset verification results.
    pub presets: Vec<PresetCheckResult>,
}

/// Result of `--cpu-bench` (`6,000` ticks on `endgame_empire`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CpuBenchReport {
    /// Preset benchmarked (`"endgame_empire"`).
    pub preset: String,
    /// Total ticks executed (`6,000`).
    pub ticks: u32,
    /// Total wall-clock duration in milliseconds.
    pub total_ms: f64,
    /// Mean time per simulation tick in microseconds.
    pub us_per_tick: f64,
    /// Mean time per simulation tick in milliseconds.
    pub ms_per_tick: f64,
    /// Final 16-hex-char `BLAKE3` checksum after stepping.
    pub checksum_hex: String,
}

/// Verifies every canonical `--gamestate` preset in [`ALL_PRESET_SLUGS`].
///
/// Each preset is loaded, stepped [`PRESET_VERIFY_TICKS`] ticks, checked for finiteness and grid
/// integrity, verified deterministic on a second run, and checked for identical `BLAKE3` checksum
/// across `export_save_json` -> `import_save_json`.
///
/// # Errors
/// Returns [`BenchError`] on the first preset that fails loading, validation, or round-trip.
pub fn verify_all_presets() -> Result<PresetVerificationReport, BenchError> {
    let mut results = Vec::with_capacity(ALL_PRESET_SLUGS.len());
    for slug in ALL_PRESET_SLUGS {
        let result = verify_single_preset(slug)?;
        results.push(result);
    }
    let all_passed = results
        .iter()
        .all(|item| item.finite_and_valid && item.round_trip_ok && item.deterministic_ok);
    Ok(PresetVerificationReport {
        all_passed,
        presets: results,
    })
}

fn verify_single_preset(slug: &str) -> Result<PresetCheckResult, BenchError> {
    let mut sim = load_preset(slug).map_err(|err| BenchError::PresetLoad {
        slug: slug.to_owned(),
        message: err.to_string(),
    })?;
    if !sim.is_finite_and_valid() {
        return Err(BenchError::PresetInvalid {
            slug: slug.to_owned(),
            ticks: 0,
        });
    }
    for _ in 0..PRESET_VERIFY_TICKS {
        sim.step_tick();
    }
    if !sim.is_finite_and_valid() {
        return Err(BenchError::PresetInvalid {
            slug: slug.to_owned(),
            ticks: PRESET_VERIFY_TICKS,
        });
    }
    let checksum = sim.checksum_hex();

    let saved = sim
        .export_save_json()
        .map_err(|err| BenchError::SaveRoundTrip {
            slug: slug.to_owned(),
            reason: err.to_string(),
        })?;
    let reloaded = SimState::import_save_json(&saved).map_err(|err| BenchError::SaveRoundTrip {
        slug: slug.to_owned(),
        reason: err.to_string(),
    })?;
    if !reloaded.is_finite_and_valid() {
        return Err(BenchError::SaveRoundTrip {
            slug: slug.to_owned(),
            reason: String::from("reloaded state is not finite/valid"),
        });
    }
    let reloaded_checksum = reloaded.checksum_hex();
    let round_trip_ok = reloaded_checksum == checksum;
    if !round_trip_ok {
        return Err(BenchError::SaveRoundTrip {
            slug: slug.to_owned(),
            reason: format!("checksum mismatch: expected {checksum}, got {reloaded_checksum}"),
        });
    }

    let mut replay = load_preset(slug).map_err(|err| BenchError::PresetLoad {
        slug: slug.to_owned(),
        message: err.to_string(),
    })?;
    for _ in 0..PRESET_VERIFY_TICKS {
        replay.step_tick();
    }
    let deterministic_ok = replay.checksum_hex() == checksum;
    if !deterministic_ok {
        return Err(BenchError::SaveRoundTrip {
            slug: slug.to_owned(),
            reason: String::from("non-deterministic checksum across repeated run"),
        });
    }

    Ok(PresetCheckResult {
        slug: slug.to_owned(),
        building_count: sim.grid.buildings.len(),
        ticks_stepped: PRESET_VERIFY_TICKS,
        checksum_hex: checksum,
        finite_and_valid: true,
        round_trip_ok,
        deterministic_ok,
    })
}

/// Steps [`CPU_BENCH_TICKS`] ticks on [`CPU_BENCH_PRESET`] and reports throughput and checksum.
///
/// # Errors
/// Returns [`BenchError`] if `endgame_empire` fails to load or becomes invalid.
pub fn run_cpu_bench() -> Result<CpuBenchReport, BenchError> {
    let mut sim = load_preset(CPU_BENCH_PRESET).map_err(|err| BenchError::PresetLoad {
        slug: String::from(CPU_BENCH_PRESET),
        message: err.to_string(),
    })?;
    let start = Instant::now();
    for _ in 0..CPU_BENCH_TICKS {
        sim.step_tick();
    }
    let elapsed = start.elapsed();
    if !sim.is_finite_and_valid() {
        return Err(BenchError::PresetInvalid {
            slug: String::from(CPU_BENCH_PRESET),
            ticks: CPU_BENCH_TICKS,
        });
    }
    let total_ms = elapsed.as_secs_f64() * 1_000.0;
    let ticks_f64 = f64::from(CPU_BENCH_TICKS);
    let ms_per_tick = total_ms / ticks_f64;
    let us_per_tick = ms_per_tick * 1_000.0;

    Ok(CpuBenchReport {
        preset: String::from(CPU_BENCH_PRESET),
        ticks: CPU_BENCH_TICKS,
        total_ms,
        us_per_tick,
        ms_per_tick,
        checksum_hex: sim.checksum_hex(),
    })
}

/// Runs the deterministic kernel balance tournament with `games_per_bot` games per archetype bot.
#[must_use]
pub fn run_tournament(games_per_bot: usize) -> TournamentReport {
    run_balance_tournament(games_per_bot.max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_all_presets_cleanly() {
        let report = verify_all_presets().expect("all presets pass");
        assert!(report.all_passed);
        assert_eq!(report.presets.len(), ALL_PRESET_SLUGS.len());
    }
}
