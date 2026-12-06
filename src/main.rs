mod cli;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match cli::parser::parse_args(args) {
        Ok(parsed) => {
            println!("{:#?}", parsed);
        }

        Err(error) => {
            eprintln!("Error: {}", error);
            std::process::exit(2);
        }
    }
}
