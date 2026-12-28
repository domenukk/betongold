//! Native headless Vulkan capture, preset verification, and benchmark CLI for `BETONGOLD`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

#[cfg(target_arch = "wasm32")]
fn main() -> ExitCode {
    ExitCode::SUCCESS
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> ExitCode {
    native::run()
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::{
        io::{self, Write},
        path::{Path, PathBuf},
        process::ExitCode,
    };

    use bg_app::{
        bench::{
            CpuBenchReport, PresetVerificationReport, run_cpu_bench, run_tournament,
            verify_all_presets,
        },
        capture::{
            CaptureModeRequest, CaptureReport, CaptureRequest, DEFAULT_SETTLE_FRAMES,
            MIN_SETTLE_FRAMES, run_headless_capture,
        },
        views::ViewsManifest,
    };
    use bg_kernel::TournamentReport;
    use clap::Parser;
    use serde::Serialize;

    /// Native headless Vulkan capture and simulation verification CLI for `BETONGOLD`.
    #[derive(Debug, Parser)]
    #[command(name = "betongold_capture", version, about)]
    struct CliArgs {
        /// Path to `views.json` canonical camera manifest.
        #[arg(long, default_value = "views.json")]
        views: PathBuf,

        /// Capture every canonical view listed in `views.json`.
        #[arg(long)]
        all_views: bool,

        /// Capture a single named view from `views.json`.
        #[arg(long)]
        view: Option<String>,

        /// Capture sequential orbiting frames for a named view (`frame_0000.png`..).
        #[arg(long)]
        video_view: Option<String>,

        /// Number of sequential frames to capture with `--video-view`.
        #[arg(long, default_value_t = 60)]
        frames: u32,

        /// Output directory for captured `PNG` files.
        #[arg(long)]
        out_dir: Option<PathBuf>,

        /// Settle frames rendered per shot before GPU readback (clamped `>= 4`).
        #[arg(long, default_value_t = DEFAULT_SETTLE_FRAMES)]
        settle_frames: u32,

        /// Verify every `--gamestate` preset boots, steps 300 ticks, stays finite, and round-trips.
        #[arg(long)]
        verify_all_presets: bool,

        /// Step `6,000` ticks on `endgame_empire` and report `us_per_tick`, `ms_per_tick`, and checksum.
        #[arg(long)]
        cpu_bench: bool,

        /// Run the deterministic kernel balance tournament with `<games_per_bot>` per archetype.
        #[arg(long)]
        balance_tournament: Option<usize>,
    }

    #[derive(Debug, Default, Serialize)]
    struct CliReport {
        #[serde(skip_serializing_if = "Option::is_none")]
        preset_verification: Option<PresetVerificationReport>,
        #[serde(skip_serializing_if = "Option::is_none")]
        cpu_bench: Option<CpuBenchReport>,
        #[serde(skip_serializing_if = "Option::is_none")]
        balance_tournament: Option<TournamentReport>,
        #[serde(skip_serializing_if = "Option::is_none")]
        capture: Option<CaptureReport>,
    }

    pub(super) fn run() -> ExitCode {
        let args = CliArgs::parse();
        match execute(&args) {
            Ok(report) => {
                if let Err(err) = write_json_stdout(&report) {
                    write_stderr_line(&format!("error: failed to write JSON report: {err}"));
                    return ExitCode::FAILURE;
                }
                ExitCode::SUCCESS
            }
            Err(message) => {
                write_stderr_line(&format!("error: {message}"));
                ExitCode::FAILURE
            }
        }
    }

    fn execute(args: &CliArgs) -> Result<CliReport, String> {
        let wants_capture = args.all_views || args.view.is_some() || args.video_view.is_some();
        let wants_any = wants_capture
            || args.verify_all_presets
            || args.cpu_bench
            || args.balance_tournament.is_some();
        if !wants_any {
            return Err(String::from(
                "no action specified; pass --all-views, --view, --video-view, --verify-all-presets, --cpu-bench, or --balance-tournament",
            ));
        }

        let mut report = CliReport::default();

        if args.verify_all_presets {
            let verified = verify_all_presets().map_err(|err| err.to_string())?;
            report.preset_verification = Some(verified);
        }

        if args.cpu_bench {
            let bench = run_cpu_bench().map_err(|err| err.to_string())?;
            report.cpu_bench = Some(bench);
        }

        if let Some(games_per_bot) = args.balance_tournament {
            report.balance_tournament = Some(run_tournament(games_per_bot));
        }

        if wants_capture {
            let capture_report = run_capture_from_args(args)?;
            report.capture = Some(capture_report);
        }

        Ok(report)
    }

    fn run_capture_from_args(args: &CliArgs) -> Result<CaptureReport, String> {
        let manifest_path = resolve_views_path(&args.views);
        let manifest = ViewsManifest::load(&manifest_path).map_err(|err| err.to_string())?;
        let out_dir = args
            .out_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("captures"));
        let settle_frames = args.settle_frames.max(MIN_SETTLE_FRAMES);

        let mode = if let Some(video_name) = &args.video_view {
            let view = manifest
                .find_view(video_name)
                .ok_or_else(|| format!("unknown video view `{video_name}`"))?
                .clone();
            CaptureModeRequest::Video {
                view,
                frames: args.frames.max(1),
            }
        } else if let Some(view_name) = &args.view {
            let view = manifest
                .find_view(view_name)
                .ok_or_else(|| format!("unknown view `{view_name}`"))?
                .clone();
            CaptureModeRequest::Views(vec![view])
        } else {
            CaptureModeRequest::Views(manifest.views.clone())
        };

        let request = CaptureRequest {
            out_dir,
            width: manifest.width(),
            height: manifest.height(),
            settle_frames,
            mode,
        };
        run_headless_capture(&request).map_err(|err| err.to_string())
    }

    fn resolve_views_path(requested: &Path) -> PathBuf {
        if requested.is_file() {
            return requested.to_path_buf();
        }
        let workspace_fallback = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join(requested);
        if workspace_fallback.is_file() {
            return workspace_fallback;
        }
        requested.to_path_buf()
    }

    fn write_json_stdout(value: &CliReport) -> io::Result<()> {
        let mut stdout = io::stdout().lock();
        serde_json::to_writer_pretty(&mut stdout, value).map_err(io::Error::other)?;
        stdout.write_all(b"\n")?;
        stdout.flush()
    }

    fn write_stderr_line(line: &str) {
        let mut stderr = io::stderr().lock();
        if let Err(err) = writeln!(stderr, "{line}") {
            tracing::error!(error = %err, "failed to write stderr");
        }
    }
}
