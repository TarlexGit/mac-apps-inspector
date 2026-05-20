use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::models::{AppInfo, Arch};
use crate::utils::helpers::ansi;

const DEFAULT_REPORT_NAME: &str = "mac_apps_report.json";

#[derive(Serialize)]
struct ReportSummary {
    universal: usize,
    apple_silicon: usize,
    intel: usize,
    unknown: usize,
}

#[derive(Serialize)]
struct AppRecord {
    name: String,
    path: String,
    arch: &'static str,
    architecture: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    bundle_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_os: Option<String>,
}

#[derive(Serialize)]
struct Report {
    total: usize,
    summary: ReportSummary,
    apps: Vec<AppRecord>,
}

pub fn default_output_path() -> PathBuf {
    PathBuf::from(DEFAULT_REPORT_NAME)
}

fn count_arch(apps: &[AppInfo], arch: Arch) -> usize {
    apps.iter().filter(|a| a.arch == arch).count()
}

fn app_to_record(app: &AppInfo) -> AppRecord {
    AppRecord {
        name: app.name.clone(),
        path: app.path.display().to_string(),
        arch: app.arch.json_key(),
        architecture: app.arch.label(),
        bundle_id: app.bundle_id.clone(),
        version: app.version.clone(),
        min_os: app.min_os.clone(),
    }
}

pub fn save(apps: &[AppInfo], output_path: &Path) -> Result<(), String> {
    let mut sorted: Vec<&AppInfo> = apps.iter().collect();
    sorted.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    let report = Report {
        total: apps.len(),
        summary: ReportSummary {
            universal: count_arch(apps, Arch::Universal),
            apple_silicon: count_arch(apps, Arch::AppleSilicon),
            intel: count_arch(apps, Arch::Intel),
            unknown: count_arch(apps, Arch::Unknown),
        },
        apps: sorted.iter().map(|a| app_to_record(a)).collect(),
    };

    let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;

    let mut file = File::create(output_path).map_err(|e| e.to_string())?;
    file.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
    file.write_all(b"\n").map_err(|e| e.to_string())?;

    println!(
        "{DIM}JSON report saved: {path}{RESET}",
        DIM = ansi::DIM,
        path = output_path.display(),
        RESET = ansi::RESET,
    );

    Ok(())
}
