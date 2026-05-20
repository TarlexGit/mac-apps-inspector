use crate::utils::helpers::ansi;

pub struct Cli {
    pub deep: bool,
}

impl Cli {
    pub fn parse() -> Self {
        let mut deep = false;
        for arg in std::env::args().skip(1) {
            match arg.as_str() {
                "--deep" | "-d" | "--full" => deep = true,
                "--help" | "-h" => {
                    print_help();
                    std::process::exit(0);
                }
                other if other.starts_with('-') => {
                    eprintln!("{}Unknown flag: {other}{}", ansi::RED, ansi::RESET);
                    eprintln!("Run with --help for usage.");
                    std::process::exit(1);
                }
                _ => {}
            }
        }
        Self { deep }
    }
}

pub fn print_help() {
    println!(
        "\
mac-app-inspector — macOS App Architecture Inspector

USAGE:
    mac-app-inspector [OPTIONS]

OPTIONS:
    -d, --deep, --full   Extended scan:
                         · recursive (/Applications/Utilities, …)
                         · /System/Applications, /Library/Applications
                         · iOS-on-Mac wrapper bundles (WrappedBundle)
    -h, --help           Show this help

Default (no flags): only top-level .app in /Applications and ~/Applications.
"
    );
}
