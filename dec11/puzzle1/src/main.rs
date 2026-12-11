use std::env;
use std::fs;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    /// acc = acc + X
    Add(i64),
    /// acc = X - acc
    Sub(i64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cond {
    Less(i64),
    Greater(i64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Instr {
    op: Op,
    cond: Option<Cond>,
}

impl Instr {
    fn run(&self, acc: i64) -> i64 {
        let fires = match self.cond {
            None => true,
            Some(Cond::Less(y)) => acc < y,
            Some(Cond::Greater(y)) => acc > y,
        };
        if !fires {
            return acc;
        }
        match self.op {
            Op::Add(x) => acc + x,
            Op::Sub(x) => x - acc,
        }
    }
}

fn parse_line(line: &str) -> Instr {
    let rest = line.trim().strip_prefix("acc = ").expect("line must start with 'acc = '");
    let (body, cond) = match rest.split_once(" if ") {
        Some((b, c)) => (b, Some(c)),
        None => (rest, None),
    };
    let op = if let Some(x) = body.strip_prefix("acc + ") {
        Op::Add(x.trim().parse().expect("bad add operand"))
    } else if let Some(x) = body.strip_suffix(" - acc") {
        Op::Sub(x.trim().parse().expect("bad sub operand"))
    } else {
        panic!("unrecognised instruction: {line}");
    };
    let cond = cond.map(|c| {
        if let Some(y) = c.strip_prefix("acc < ") {
            Cond::Less(y.trim().parse().expect("bad condition"))
        } else if let Some(y) = c.strip_prefix("acc > ") {
            Cond::Greater(y.trim().parse().expect("bad condition"))
        } else {
            panic!("unrecognised condition: {line}");
        }
    });
    Instr { op, cond }
}

fn parse(text: &str) -> Vec<Instr> {
    text.lines().filter(|l| !l.trim().is_empty()).map(parse_line).collect()
}

fn run(program: &[Instr], start: i64) -> i64 {
    program.iter().fold(start, |acc, i| i.run(acc))
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(&path).expect("cannot read input");
    println!("{}", run(&parse(&text), 2026));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn example() {
        assert_eq!(run(&parse(EXAMPLE), 2026), 3545);
    }

    #[test]
    fn description_examples() {
        assert_eq!(parse_line("acc = acc + -3").run(11), 8);
        assert_eq!(parse_line("acc = 93 - acc").run(8), 85);
        let add = parse_line("acc = acc + 10 if acc < 100");
        assert_eq!(add.run(90), 100);
        assert_eq!(add.run(100), 100);
    }

    #[test]
    fn strict_comparisons() {
        assert_eq!(parse_line("acc = acc + 1 if acc > 5").run(5), 5);
        assert_eq!(parse_line("acc = acc + 1 if acc < 5").run(5), 5);
        assert_eq!(parse_line("acc = acc + 1 if acc > 5").run(6), 7);
    }

    #[test]
    fn parses_negatives() {
        assert_eq!(
            parse_line("acc = -65726472070518 - acc if acc < -30870135014916"),
            Instr { op: Op::Sub(-65726472070518), cond: Some(Cond::Less(-30870135014916)) }
        );
    }
}
