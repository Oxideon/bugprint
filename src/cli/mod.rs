use crate::{cli::parser::parse_args, commands};

pub mod args;
pub mod parser;

pub fn run(raw_args: Vec<String>) -> Result<(), String> {
    let parsed = parse_args(raw_args)?;

    let want_help = parsed
        .options
        .iter()
        .any(|opt| (opt.is_short && opt.name == "h") || (!opt.is_short && opt.name == "help"));

    if want_help {
        commands::help::run(parsed.command.as_deref());
        return Ok(());
    }

    commands::dispatch(parsed)
}
