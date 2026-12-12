use aoc26::cli::{self, Command, USAGE};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args = match cli::parse(std::env::args().skip(1)) {
        Ok(Command::Run(args)) => args,
        Ok(Command::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("aoc26: {message}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };

    if aoc26::days::solver(args.day, args.puzzle).is_none() {
        eprintln!("aoc26: no solution for day {} puzzle {}", args.day, args.puzzle);
        return ExitCode::FAILURE;
    }

    let input = match std::fs::read_to_string(&args.input) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("aoc26: cannot read {}: {e}", args.input);
            return ExitCode::FAILURE;
        }
    };

    match aoc26::run(args.day, args.puzzle, &input) {
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("aoc26: day {} puzzle {}: {e}", args.day, args.puzzle);
            ExitCode::FAILURE
        }
    }
}
