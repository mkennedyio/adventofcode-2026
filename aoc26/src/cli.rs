//! Command-line arguments: `aoc26 -d <day> -p <puzzle> [-i <input>]`.

pub const USAGE: &str = "\
usage: aoc26 -d <day> -p <puzzle> [-i <input>]

  -d, --day <1-12>     which day to run
  -p, --puzzle <1|2>   which puzzle of that day
  -i, --input <file>   puzzle input (default: input.txt)
  -h, --help           show this help";

#[derive(Debug, PartialEq)]
pub struct Args {
    pub day: u8,
    pub puzzle: u8,
    pub input: String,
}

/// What the command line asked for.
#[derive(Debug, PartialEq)]
pub enum Command {
    Run(Args),
    Help,
}

/// Parses the arguments after the program name.
pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, String> {
    let mut args = args.into_iter();
    let (mut day, mut puzzle, mut input) = (None, None, None);
    while let Some(flag) = args.next() {
        let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
        match flag.as_str() {
            "-h" | "--help" => return Ok(Command::Help),
            "-d" | "--day" => day = Some(number(&value("-d")?, "day")?),
            "-p" | "--puzzle" => puzzle = Some(number(&value("-p")?, "puzzle")?),
            "-i" | "--input" => input = Some(value("-i")?),
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(Command::Run(Args {
        day: day.ok_or("missing -d <day>")?,
        puzzle: puzzle.ok_or("missing -p <puzzle>")?,
        input: input.unwrap_or_else(|| "input.txt".to_string()),
    }))
}

fn number(s: &str, what: &str) -> Result<u8, String> {
    s.parse().map_err(|_| format!("{what} must be a number, got {s:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Result<Command, String> {
        parse(list.iter().map(|s| s.to_string()))
    }

    #[test]
    fn full_arguments() {
        assert_eq!(
            args(&["-d", "12", "-p", "1", "-i", "x.txt"]),
            Ok(Command::Run(Args { day: 12, puzzle: 1, input: "x.txt".into() }))
        );
    }

    #[test]
    fn input_defaults_and_long_flags() {
        assert_eq!(
            args(&["--puzzle", "2", "--day", "3"]),
            Ok(Command::Run(Args { day: 3, puzzle: 2, input: "input.txt".into() }))
        );
    }

    #[test]
    fn errors() {
        assert!(args(&["-p", "1"]).is_err());
        assert!(args(&["-d", "1"]).is_err());
        assert!(args(&["-d", "x", "-p", "1"]).is_err());
        assert!(args(&["-d"]).is_err());
        assert!(args(&["-z"]).is_err());
    }

    #[test]
    fn help() {
        assert_eq!(args(&["-h"]), Ok(Command::Help));
    }
}
