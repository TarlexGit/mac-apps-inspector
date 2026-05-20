pub mod ansi {
    pub const RESET: &str = "\x1b[0m";
    pub const BOLD: &str = "\x1b[1m";
    pub const DIM: &str = "\x1b[2m";
    pub const RED: &str = "\x1b[31m";
    pub const GREEN: &str = "\x1b[32m";
    pub const YELLOW: &str = "\x1b[33m";
    pub const BLUE: &str = "\x1b[34m";
    pub const MAGENTA: &str = "\x1b[35m";
    pub const CYAN: &str = "\x1b[36m";
    pub const WHITE: &str = "\x1b[97m";
}

pub fn ruler(ch: char, n: usize) -> String {
    std::iter::repeat(ch).take(n).collect()
}

pub fn sort_results(apps: &mut [crate::models::AppInfo], errors: &mut [crate::models::ScanError]) {
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    errors.sort_by(|a, b| a.app_name.to_lowercase().cmp(&b.app_name.to_lowercase()));
}
