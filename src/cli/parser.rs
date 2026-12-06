use crate::cli::args::{CliArgs, CliOption};

pub fn parse_args(args: Vec<String>) -> Result<CliArgs, String> {
    let mut cli_args = CliArgs {
        command: None,
        positional: Vec::new(),
        options: Vec::new(),
    };

    let mut iter = args.into_iter().peekable();

    while let Some(arg) = iter.next() {
        // Long options: --verbose, --output=dist
        if let Some(option) = arg.strip_prefix("--") {
            if option.is_empty() {
                return Err("Invalid empty option: --".to_string());
            }

            let (name, value) = match option.split_once('=') {
                Some((name, value)) if !name.is_empty() => {
                    (name.to_string(), Some(value.to_string()))
                }

                Some(_) => {
                    return Err("Option name cannot be empty".to_string());
                }

                None => {
                    let value = match iter.peek() {
                        Some(next) if !next.starts_with('-') => iter.next(),
                        _ => None,
                    };

                    (option.to_string(), value)
                }
            };

            cli_args.options.push(CliOption {
                name,
                value,
                is_short: false,
            });

        // Short options: -v, -o
        } else if let Some(option) = arg.strip_prefix('-') {
            if option.is_empty() {
                cli_args.positional.push(arg);
                continue;
            }

            if option.len() != 1 {
                return Err(format!("Combined short options are not supported: {}", arg));
            }

            cli_args.options.push(CliOption {
                name: option.to_string(),
                value: None,
                is_short: true,
            });

        // Positional arguments
        } else if cli_args.command.is_none() {
            cli_args.command = Some(arg);
        } else {
            cli_args.positional.push(arg);
        }
    }

    Ok(cli_args)
}
