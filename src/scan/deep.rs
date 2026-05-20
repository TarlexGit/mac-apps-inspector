//! Extended scan: recursive discovery, extra system dirs, iOS/Mac wrappers.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::bundle::{analyse_app, is_standard_bundle, resolve_bundle};
use crate::models::{AppInfo, DeepScanStats, ScanError};

const SYSTEM_DIRS: &[&str] = &[
    "/Applications",
    "/System/Applications",
    "/Library/Applications",
];

const MAX_DEPTH: usize = 8;

fn search_roots() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = SYSTEM_DIRS.iter().map(PathBuf::from).collect();
    if let Ok(home) = std::env::var("HOME") {
        roots.push(PathBuf::from(home).join("Applications"));
    }
    roots
}

fn canonical_key(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn collect_apps(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH {
        return;
    }

    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();

        if path.extension().is_some_and(|e| e == "app") && path.is_dir() {
            out.push(path.clone());
            if !is_standard_bundle(&path) {
                collect_apps(&path, depth + 1, out);
            }
        } else if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name == "Contents" || name.starts_with('.') {
                continue;
            }
            collect_apps(&path, depth + 1, out);
        }
    }
}

pub fn run(apps: &mut Vec<AppInfo>, errors: &mut Vec<ScanError>) -> DeepScanStats {
    let mut discovered: Vec<PathBuf> = Vec::new();

    for root in search_roots() {
        if root.is_dir() {
            collect_apps(&root, 0, &mut discovered);
        }
    }

    let bundles_found = discovered.len();
    let mut seen_resolved: HashSet<PathBuf> = HashSet::new();

    for path in discovered {
        let resolved = resolve_bundle(&path);
        let key = canonical_key(&resolved);
        if !seen_resolved.insert(key) {
            continue;
        }

        match analyse_app(&path, &resolved) {
            Ok(info) => apps.push(info),
            Err(err) => errors.push(err),
        }
    }

    DeepScanStats {
        bundles_found,
        analysed: apps.len(),
        errors: errors.len(),
    }
}
