use crate::cli::args::CliArgs;
pub mod help;

pub fn dispatch(args: CliArgs) -> Result<(), String> {
    match args.command.as_deref() {
        None | Some("help") => {
            help::run(args.positional.first().map(String::as_str));
            Ok(())
        }
        Some(other) => {
            help::run(None);
            Err(format!("Unknown or unimplemented command: {other}"))
        }
    }
}
