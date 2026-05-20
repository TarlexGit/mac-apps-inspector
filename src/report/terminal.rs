use crate::cli::Cli;
use crate::models::{AppInfo, Arch, ScanError, ScanResult, ARCH_ORDER};
use crate::utils::helpers::{ansi, ruler};

pub fn render(cli: &Cli, result: &ScanResult) {
    let version = env!("CARGO_PKG_VERSION");

    println!();
    println!(
        "{}{}╔══════════════════════════════════════════════╗{}{}",
        ansi::BOLD,
        ansi::CYAN,
        ansi::RESET,
        ansi::RESET
    );
    println!(
        "{}{}║   macOS App Architecture Inspector  v{:<6} ║{}{}",
        ansi::BOLD,
        ansi::CYAN,
        version,
        ansi::RESET,
        ansi::RESET
    );
    println!(
        "{}{}╚══════════════════════════════════════════════╝{}{}",
        ansi::BOLD,
        ansi::CYAN,
        ansi::RESET,
        ansi::RESET
    );
    println!();

    if cli.deep {
        println!(
            "{}Deep scan: recursive + /System/Applications + /Library/Applications + wrappers …{}",
            ansi::DIM,
            ansi::RESET
        );
    } else {
        println!(
            "{}Scanning /Applications and ~/Applications (top level) …{}",
            ansi::DIM,
            ansi::RESET
        );
        println!(
            "{}Tip: use --deep for Utilities, system apps, and iOS wrappers.{}",
            ansi::DIM,
            ansi::RESET
        );
    }

    let show_path = cli.deep;

    for arch in ARCH_ORDER {
        let group: Vec<&AppInfo> = result
            .apps
            .iter()
            .filter(|a| a.arch == arch)
            .collect();
        print_section(arch, &group, show_path);
    }

    print_errors(&result.errors);
    print_summary(result);

    if !result.errors.is_empty() {
        println!(
            "  {}{}⚠{}  {} {} bundle(s) could not be analysed{}  {}(see above){}",
            ansi::RED,
            ansi::BOLD,
            ansi::RESET,
            ansi::RED,
            result.errors.len(),
            ansi::RESET,
            ansi::DIM,
            ansi::RESET
        );
    }
    println!();
}

fn print_group(apps: &[&AppInfo], show_path: bool) {
    if apps.is_empty() {
        println!("  {}(none){}", ansi::DIM, ansi::RESET);
        return;
    }
    for (i, app) in apps.iter().enumerate() {
        let col = app.arch.colour();
        let icon = app.arch.icon();
        if show_path {
            println!(
                "  {}{:>3}.{}  {}{}{}  {}{}{}  {}{}{}",
                ansi::DIM,
                i + 1,
                ansi::RESET,
                col,
                icon,
                ansi::RESET,
                ansi::BOLD,
                app.name,
                ansi::RESET,
                ansi::DIM,
                app.arch.label(),
                ansi::RESET
            );
            println!("       {}{}{}", ansi::DIM, app.path.display(), ansi::RESET);
        } else {
            println!(
                "  {}{:>3}.{}  {}{}{}  {}{}{}  {}{}{}",
                ansi::DIM,
                i + 1,
                ansi::RESET,
                col,
                icon,
                ansi::RESET,
                ansi::BOLD,
                app.name,
                ansi::RESET,
                ansi::DIM,
                app.arch.label(),
                ansi::RESET
            );
        }
    }
}

fn print_section(arch: Arch, apps: &[&AppInfo], show_path: bool) {
    let colour = arch.colour();
    let icon = arch.icon();
    let title = arch.section_title();

    println!(
        "\n{}{}{}{} {}{}  {}({} apps){}",
        ansi::BOLD,
        colour,
        icon,
        title,
        ansi::RESET,
        ansi::RESET,
        ansi::DIM,
        apps.len(),
        ansi::RESET
    );
    println!("{}{}{}", colour, ruler('─', 54), ansi::RESET);
    print_group(apps, show_path);
}

fn print_errors(errors: &[ScanError]) {
    if errors.is_empty() {
        return;
    }

    println!(
        "\n{}{}✗ Scan errors{}  {}({}){}",
        ansi::BOLD,
        ansi::RED,
        ansi::RESET,
        ansi::DIM,
        errors.len(),
        ansi::RESET
    );
    println!("{}{}{}", ansi::RED, ruler('─', 54), ansi::RESET);

    for (i, err) in errors.iter().enumerate() {
        println!(
            "  {DIM}{n:>3}.{RESET}  {RED}✗{RESET}  {BOLD}{MAGENTA}{name}{RESET}",
            DIM = ansi::DIM,
            n = i + 1,
            RESET = ansi::RESET,
            RED = ansi::RED,
            BOLD = ansi::BOLD,
            MAGENTA = ansi::MAGENTA,
            name = err.app_name,
        );
        println!(
            "       {}→{}  {}{}{}",
            ansi::DIM,
            ansi::RESET,
            ansi::RED,
            err.reason,
            ansi::RESET
        );
        println!(
            "       {}   {}{}",
            ansi::DIM,
            err.path.display(),
            ansi::RESET
        );
    }
}

fn print_summary(result: &ScanResult) {
    let analysed = result.apps.len();
    let err_count = result.errors.len();

    println!();
    println!(
        "{BOLD}{WHITE}{line}{RESET}",
        BOLD = ansi::BOLD,
        WHITE = ansi::WHITE,
        line = ruler('═', 54),
        RESET = ansi::RESET,
    );

    match &result.deep_stats {
        Some(s) => println!(
            "{BOLD}  Summary   {RESET}{DIM}{found} bundles found · {analysed} analysed · {err} error(s) · {elapsed:.2?}{RESET}",
            BOLD = ansi::BOLD,
            RESET = ansi::RESET,
            DIM = ansi::DIM,
            found = s.bundles_found,
            analysed = s.analysed,
            err = s.errors,
            elapsed = result.elapsed,
        ),
        None => println!(
            "{BOLD}  Summary   {RESET}{DIM}{analysed} apps analysed · {err} error(s) · {elapsed:.2?}{RESET}",
            BOLD = ansi::BOLD,
            RESET = ansi::RESET,
            DIM = ansi::DIM,
            analysed = analysed,
            err = err_count,
            elapsed = result.elapsed,
        ),
    }

    println!(
        "{BOLD}{WHITE}{line}{RESET}",
        BOLD = ansi::BOLD,
        WHITE = ansi::WHITE,
        line = ruler('─', 54),
        RESET = ansi::RESET,
    );

    for arch in ARCH_ORDER {
        let count = result.apps.iter().filter(|a| a.arch == arch).count();
        let col = arch.colour();
        let label = arch.label();
        let icon = arch.icon();
        let pct = if analysed > 0 {
            count * 100 / analysed
        } else {
            0
        };
        let bar_len = pct / 5;
        let bar: String = std::iter::repeat('█')
            .take(bar_len)
            .chain(std::iter::repeat('░').take(20 - bar_len))
            .collect();

        println!(
            "  {col}{icon}{RESET} {col}{BOLD}{label:<14}{RESET}  {col}{bar}{RESET}  {BOLD}{count:>3}{RESET}  {DIM}({pct}%){RESET}",
            col = col,
            icon = icon,
            RESET = ansi::RESET,
            BOLD = ansi::BOLD,
            label = label,
            bar = bar,
            count = count,
            DIM = ansi::DIM,
            pct = pct,
        );
    }

    println!(
        "{BOLD}{WHITE}{line}{RESET}",
        BOLD = ansi::BOLD,
        WHITE = ansi::WHITE,
        line = ruler('═', 54),
        RESET = ansi::RESET,
    );
}
