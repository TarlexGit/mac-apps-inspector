use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::bundle::metadata::bundle_metadata;
use crate::bundle::resolver::find_executable;
use crate::macho::detect_arch;
use crate::models::{AppInfo, ScanError};

pub fn app_display_name(app: &Path) -> String {
    app.file_name()
        .map(|n| n.to_string_lossy().trim_end_matches(".app").to_string())
        .unwrap_or_else(|| app.display().to_string())
}

fn read_header(path: &Path) -> Option<Vec<u8>> {
    let mut f = File::open(path).ok()?;
    let mut buf = vec![0u8; 4096];
    let n = f.read(&mut buf).ok()?;
    buf.truncate(n);
    Some(buf)
}

pub fn analyse_app(discovered: &Path, bundle: &Path) -> Result<AppInfo, ScanError> {
    let name = app_display_name(discovered);

    let exec = find_executable(bundle).ok_or(ScanError {
        app_name: name.clone(),
        path: discovered.to_path_buf(),
        reason: if bundle == discovered {
            "no executable in Contents/MacOS"
        } else {
            "wrapper bundle: inner app has no executable"
        },
    })?;

    let header = read_header(&exec).ok_or(ScanError {
        app_name: name.clone(),
        path: exec,
        reason: "cannot read Mach-O header",
    })?;

    let arch = detect_arch(&header);
    let (bundle_id, version, min_os) = bundle_metadata(bundle);

    Ok(AppInfo {
        name,
        arch,
        path: discovered.to_path_buf(),
        bundle_id,
        version,
        min_os,
    })
}
