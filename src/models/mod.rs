pub mod arch;
pub mod scan_result;

pub use arch::{Arch, ARCH_ORDER};
pub use scan_result::{AppInfo, DeepScanStats, ScanError, ScanResult};
