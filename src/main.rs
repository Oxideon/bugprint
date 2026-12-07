mod cli;
mod commands;

use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if let Err(err) = cli::run(args) {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}
