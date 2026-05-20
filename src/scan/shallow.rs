use std::fs;
use std::path::{Path, PathBuf};

use crate::bundle::{analyse_app, resolve_bundle};
use crate::models::{AppInfo, ScanError};

pub fn scan_dir_shallow(dir: &Path, apps: &mut Vec<AppInfo>, errors: &mut Vec<ScanError>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            errors.push(ScanError {
                app_name: dir.display().to_string(),
                path: dir.to_path_buf(),
                reason: match e.kind() {
                    std::io::ErrorKind::PermissionDenied => {
                        "directory not accessible (permission denied)"
                    }
                    _ => "cannot read directory",
                },
            });
            return;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "app") && path.is_dir() {
            let bundle = resolve_bundle(&path);
            match analyse_app(&path, &bundle) {
                Ok(info) => apps.push(info),
                Err(err) => errors.push(err),
            }
        }
    }
}

pub fn run(apps: &mut Vec<AppInfo>, errors: &mut Vec<ScanError>) {
    scan_dir_shallow(Path::new("/Applications"), apps, errors);

    if let Ok(home) = std::env::var("HOME") {
        scan_dir_shallow(&PathBuf::from(home).join("Applications"), apps, errors);
    }
}
