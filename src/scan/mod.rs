mod deep;
mod shallow;

use std::time::Instant;

use crate::models::ScanResult;
use crate::utils::helpers::sort_results;

pub fn run(deep: bool) -> ScanResult {
    let t0 = Instant::now();
    let mut apps = Vec::new();
    let mut errors = Vec::new();

    let deep_stats = if deep {
        Some(deep::run(&mut apps, &mut errors))
    } else {
        shallow::run(&mut apps, &mut errors);
        None
    };

    sort_results(&mut apps, &mut errors);

    ScanResult {
        apps,
        errors,
        deep_stats,
        elapsed: t0.elapsed(),
    }
}
