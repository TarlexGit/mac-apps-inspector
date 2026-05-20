use std::fs;
use std::path::Path;

/// Читает строковое значение из XML plist (тот же подход, что у resolver).
pub fn plist_string(plist_path: &Path, key: &str) -> Option<String> {
    let text = fs::read_to_string(plist_path).ok()?;
    let marker = format!("<key>{key}</key>");
    let pos = text.find(&marker)?;
    let after = &text[pos + marker.len()..];
    let start = after.find("<string>")? + "<string>".len();
    let end = after[start..].find("</string>")?;
    Some(after[start..start + end].trim().to_string())
}

pub fn bundle_metadata(bundle: &Path) -> (Option<String>, Option<String>, Option<String>) {
    let plist = bundle.join("Contents/Info.plist");
    if !plist.is_file() {
        return (None, None, None);
    }

    let bundle_id = plist_string(&plist, "CFBundleIdentifier");
    let version = plist_string(&plist, "CFBundleShortVersionString")
        .or_else(|| plist_string(&plist, "CFBundleVersion"));
    let min_os = plist_string(&plist, "LSMinimumSystemVersion");

    (bundle_id, version, min_os)
}
