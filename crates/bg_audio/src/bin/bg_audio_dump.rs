//! CLI binary that exports all 30 procedural `48 kHz` stereo `.wav` cues and prints a JSON
//! summary of peak, RMS dBFS, DC offset, loop-seam delta, and stereo width.

#![forbid(unsafe_code)]

use std::{
    fs,
    io::{self, BufWriter, Write},
    path::PathBuf,
    process::ExitCode,
};

use bg_audio::{AudioError, SAMPLE_RATE_HZ, SoundCue, encode_wav_pcm16, synthesize_cue};
use clap::Parser;
use thiserror::Error;

/// Command-line arguments for `bg_audio_dump`.
#[derive(Debug, Parser)]
#[command(
    name = "bg_audio_dump",
    about = "Dump all 30 BETONGOLD procedural 48 kHz stereo WAV cues"
)]
struct CliArgs {
    /// Output directory where `<cue>.wav` files will be written.
    #[arg(long)]
    out_dir: PathBuf,
}

/// Errors emitted while dumping WAV files or writing the JSON report.
#[derive(Debug, Error)]
enum DumpError {
    /// Filesystem or stdout I/O failure.
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    /// Audio encoding failure.
    #[error("audio encoding error: {0}")]
    Audio(#[from] AudioError),
}

fn run(args: &CliArgs) -> Result<(), DumpError> {
    fs::create_dir_all(&args.out_dir)?;
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    writeln!(out, "{{")?;
    writeln!(out, "  \"sample_rate\": {SAMPLE_RATE_HZ},")?;
    writeln!(out, "  \"cue_count\": {},", SoundCue::ALL.len())?;
    writeln!(out, "  \"cues\": [")?;
    for (idx, &cue) in SoundCue::ALL.iter().enumerate() {
        let name = cue.as_str();
        let buffer = synthesize_cue(cue);
        let metrics = buffer.measure_metrics();
        let wav_bytes = encode_wav_pcm16(&buffer)?;
        let path = args.out_dir.join(format!("{name}.wav"));
        fs::write(&path, &wav_bytes)?;
        let comma = if idx + 1 < SoundCue::ALL.len() {
            ","
        } else {
            ""
        };
        writeln!(
            out,
            "    {{\"cue\": \"{name}\", \"looping\": {}, \"frames\": {}, \"duration_s\": {:.3}, \"peak\": {:.5}, \"rms_dbfs\": {:.2}, \"dc_offset\": {:.6}, \"loop_seam_delta\": {:.6}, \"stereo_diff_rms\": {:.5}}}{comma}",
            cue.is_looping(),
            metrics.frames,
            metrics.duration_secs,
            metrics.peak,
            metrics.rms_dbfs,
            metrics.dc_offset,
            metrics.loop_seam_delta,
            metrics.stereo_diff_rms
        )?;
    }
    writeln!(out, "  ]")?;
    writeln!(out, "}}")?;
    out.flush()?;
    Ok(())
}

fn main() -> ExitCode {
    let args = CliArgs::parse();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let stderr = io::stderr();
            let mut writer = stderr.lock();
            if writeln!(writer, "bg_audio_dump failed: {err}").is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::FAILURE
        }
    }
}
