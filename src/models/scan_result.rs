use std::path::PathBuf;
use std::time::Duration;

use super::arch::Arch;

#[derive(Debug, Default)]
pub struct DeepScanStats {
    pub bundles_found: usize,
    pub analysed: usize,
    pub errors: usize,
}

#[derive(Debug)]
pub struct ScanResult {
    pub apps: Vec<AppInfo>,
    pub errors: Vec<ScanError>,
    pub deep_stats: Option<DeepScanStats>,
    pub elapsed: Duration,
}

#[derive(Debug)]
pub struct AppInfo {
    pub name: String,
    pub arch: Arch,
    /// Where the bundle was discovered (may differ from resolved inner bundle).
    pub path: PathBuf,
    pub bundle_id: Option<String>,
    pub version: Option<String>,
    pub min_os: Option<String>,
}

#[derive(Debug)]
pub struct ScanError {
    pub app_name: String,
    pub path: PathBuf,
    pub reason: &'static str,
}
