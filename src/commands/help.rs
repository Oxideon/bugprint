pub fn run(topic: Option<&str>) {
    match topic {
        Some("init") => print_init_help(),
        Some("inspect") => print_inspect_help(),
        Some("capture") => print_capture_help(),
        Some("collect") => print_collect_help(),
        Some("analyze") => print_analyze_help(),
        Some("view") => print_view_help(),
        Some("diff") => print_diff_help(),
        Some("validate") => print_validate_help(),
        Some("config") => print_config_help(),
        Some("help") | None => print_general_help(),
        Some(unknown) => {
            eprintln!("Unknown help topic: {unknown}\n");
            print_general_help();
        }
    }
}

fn print_general_help() {
    println!(
        "\
Bugprint — Every bug leaves a fingerprint.

Usage:
  bugprint <command> [arguments] [options]

Commands:
  init       Initialize Bugprint configuration in a project
  inspect    Inspect the current environment
  capture    Capture diagnostics and generate a .bugprint bundle
  collect    Collect selected diagnostic information
  analyze    Analyze an existing report or collected diagnostics
  view       Inspect a reproduction bundle
  diff       Compare two reproduction bundles
  validate   Validate bundle structure and integrity
  config     Manage Bugprint configuration
  help       Show help for Bugprint or a specific command

Common Options:
  -h, --help     Show help information
  -v, --verbose  Enable verbose output

Run 'bugprint help <command>' for details on a specific command."
    );
}

fn print_init_help() {
    println!(
        "\
Usage:
  bugprint init [path]

Initialize Bugprint configuration in the target directory (defaults to current directory)."
    );
}

fn print_inspect_help() {
    println!(
        "\
Usage:
  bugprint inspect [options]

Inspect the current OS, runtimes, dependencies, Git status, project metadata, and environment."
    );
}

fn print_capture_help() {
    println!(
        "\
Usage:
  bugprint capture [--profile <name>] [--output <path>]

Capture a diagnostic snapshot and package it into a portable .bugprint bundle.
Profiles: runtime, crash, network, dependencies, full"
    );
}

fn print_collect_help() {
    println!(
        "\
Usage:
  bugprint collect [options]

Collect selected diagnostic sources such as logs, errors, stack traces, and exit codes."
    );
}

fn print_analyze_help() {
    println!(
        "\
Usage:
  bugprint analyze <bundle>

Analyze a .bugprint report to group errors, highlight stack traces, and spot anomalies."
    );
}

fn print_view_help() {
    println!(
        "\
Usage:
  bugprint view <bundle>

Inspect bundle contents, environment details, logs, and integrity safely."
    );
}

fn print_diff_help() {
    println!(
        "\
Usage:
  bugprint diff <bundle-a> <bundle-b>

Compare two .bugprint bundles to identify differences across environments."
    );
}

fn print_validate_help() {
    println!(
        "\
Usage:
  bugprint validate <bundle>

Validate bundle structure, manifest fields, and integrity."
    );
}

fn print_config_help() {
    println!(
        "\
Usage:
  bugprint config [options]

View or update Bugprint configuration, profiles, exclusions, and privacy rules."
    );
}
