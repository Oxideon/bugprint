use crate::cli::args::CliArgs;
pub mod help;
pub mod init;

pub fn dispatch(args: CliArgs) -> Result<(), String> {
    match args.command.as_deref() {
        None | Some("help") => {
            help::run(args.positional.first().map(String::as_str));
            Ok(())
        }
        Some("init") => {
            init::run();
            Ok(())
        }
        Some(other) => {
            help::run(None);
            Err(format!("\nUnknown or unimplemented command: {other}"))
        }
    }
}
