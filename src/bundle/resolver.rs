use std::fs;
use std::path::{Path, PathBuf};

pub fn is_standard_bundle(app: &Path) -> bool {
    app.join("Contents/Info.plist").is_file()
}

/// iOS-on-Mac / App Store wrappers: outer shell has Wrapper/ or WrappedBundle link.
pub fn resolve_bundle(app: &Path) -> PathBuf {
    if is_standard_bundle(app) {
        return app.to_path_buf();
    }

    let wrapped = app.join("WrappedBundle");
    if wrapped.exists() {
        if let Ok(link) = fs::read_link(&wrapped) {
            let target = if link.is_absolute() {
                link
            } else {
                app.join(link)
            };
            if is_standard_bundle(&target) {
                return target;
            }
        }
    }

    let wrapper_dir = app.join("Wrapper");
    if wrapper_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&wrapper_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().is_some_and(|e| e == "app") && is_standard_bundle(&p) {
                    return p;
                }
            }
        }
    }

    app.to_path_buf()
}

fn bundle_executable_from_plist(plist_path: &Path) -> Option<String> {
    let text = fs::read_to_string(plist_path).ok()?;
    let key = "CFBundleExecutable";
    let pos = text.find(key)?;
    let after = &text[pos + key.len()..];
    let s = after.find("<string>")? + "<string>".len();
    let e = after[s..].find("</string>")?;
    Some(after[s..s + e].trim().to_string())
}

pub fn find_executable(app: &Path) -> Option<PathBuf> {
    let macos = app.join("Contents/MacOS");
    if !macos.is_dir() {
        return None;
    }

    let plist = app.join("Contents/Info.plist");
    if let Some(name) = bundle_executable_from_plist(&plist) {
        let candidate = macos.join(&name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    fs::read_dir(&macos)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn standard_bundle_detected() {
        let dir = std::env::temp_dir().join("mac_app_inspector_test_std");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Contents")).unwrap();
        fs::write(dir.join("Contents/Info.plist"), "<plist></plist>").unwrap();

        assert!(is_standard_bundle(&dir));
        assert_eq!(resolve_bundle(&dir), dir);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrapper_bundle_resolves_inner_app() {
        let root = std::env::temp_dir().join("mac_app_inspector_test_wrap");
        let _ = fs::remove_dir_all(&root);

        let inner = root.join("Wrapper/Inner.app/Contents");
        fs::create_dir_all(&inner).unwrap();
        fs::write(inner.join("../Info.plist"), "<plist></plist>").unwrap();
        // fix path: inner app plist at Wrapper/Inner.app/Contents/../Info.plist
        let plist = root.join("Wrapper/Inner.app/Contents/Info.plist");
        fs::create_dir_all(plist.parent().unwrap()).unwrap();
        fs::write(&plist, "<plist></plist>").unwrap();

        let resolved = resolve_bundle(&root);
        assert!(is_standard_bundle(&resolved));
        assert!(resolved.ends_with("Inner.app"));

        let _ = fs::remove_dir_all(&root);
    }
}
