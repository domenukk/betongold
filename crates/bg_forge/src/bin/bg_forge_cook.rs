//! CLI binary that cooks all 28 procedural Berlin `.glb` assets into `assets/models/`.
#![forbid(unsafe_code)]

use std::{
    io::{self, Write as _},
    path::PathBuf,
    process::ExitCode,
};

use bg_forge::{CookReport, cook_all_glbs};
use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "bg_forge_cook", about = "Cook BETONGOLD procedural GLB assets")]
struct CliArgs {
    /// Destination directory where `.glb` files will be written.
    #[arg(long, default_value = "assets/models")]
    out_dir: PathBuf,
}

fn format_report_json(report: &CookReport) -> String {
    let mut out = String::from("{\"assets\":[");
    for (idx, entry) in report.entries.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let line = format!(
            "{{\"id\":\"{}\",\"file\":\"{}\",\"bytes\":{},\"vertices\":{},\"triangles\":{},\"min_y\":{:.3},\"max_y\":{:.3}}}",
            entry.id.as_str(),
            entry.file_name,
            entry.byte_len,
            entry.vertices,
            entry.triangles,
            entry.aabb_min[1],
            entry.aabb_max[1]
        );
        out.push_str(&line);
    }
    let tail = format!(
        "],\"count\":{},\"total_triangles\":{},\"total_bytes\":{}}}\n",
        report.entries.len(),
        report.total_triangles,
        report.total_bytes
    );
    out.push_str(&tail);
    out
}

fn main() -> ExitCode {
    let args = CliArgs::parse();
    match cook_all_glbs(&args.out_dir) {
        Ok(report) => {
            let json = format_report_json(&report);
            let mut stdout = io::stdout().lock();
            if stdout.write_all(json.as_bytes()).is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            let mut stderr = io::stderr().lock();
            let msg = format!("bg_forge_cook error: {err}\n");
            if stderr.write_all(msg.as_bytes()).is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::FAILURE
        }
    }
}
