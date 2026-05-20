mod bundle;
mod cli;
mod macho;
mod models;
mod report;
mod scan;
mod utils;

fn main() {
    let cli = cli::Cli::parse();
    let result = scan::run(cli.deep);
    report::terminal::render(&cli, &result);

    let json_path = report::json::default_output_path();
    if let Err(err) = report::json::save(&result.apps, &json_path) {
        eprintln!(
            "{}Failed to write JSON report: {err}{}",
            utils::helpers::ansi::RED,
            utils::helpers::ansi::RESET
        );
    }
}
