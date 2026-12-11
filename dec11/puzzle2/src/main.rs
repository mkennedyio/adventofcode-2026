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
    #[allow(dead_code)]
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

// ---------------------------------------------------------------------------
// Counting how many starting values end on a target, without listing them.
//
// Track the function c(y) = "how many starting values have produced y so far".
// It starts as 1 everywhere (every integer is a possible start). Each instruction
// pushes the count forward: values where the instruction is skipped keep their
// place, values where it runs are shifted or mirrored. Because every move is +1 or
// -1 slope, c(y) stays piecewise constant, and the number of pieces grows only by a
// couple per instruction, even though the number of preimages can double each step.
// ---------------------------------------------------------------------------

/// Closed integer interval [lo, hi] on which the count is `n`.
#[derive(Clone, Copy, Debug)]
struct Piece {
    lo: i128,
    hi: i128,
    n: u128,
}

const BIG: i128 = 1 << 100;

fn apply(pieces: &[Piece], ins: &Instr) -> Vec<Piece> {
    // regions where the condition is true / false, as closed intervals
    let (t, f) = match ins.cond {
        None => ((-BIG, BIG), (1, 0)),
        Some(Cond::Less(y)) => ((-BIG, y as i128 - 1), (y as i128, BIG)),
        Some(Cond::Greater(y)) => ((y as i128 + 1, BIG), (-BIG, y as i128)),
    };
    let mut parts: Vec<Piece> = Vec::with_capacity(pieces.len() * 2 + 2);
    for p in pieces {
        let (a, b) = (p.lo.max(f.0), p.hi.min(f.1));
        if a <= b {
            parts.push(Piece { lo: a, hi: b, n: p.n });
        }
        let (a, b) = (p.lo.max(t.0), p.hi.min(t.1));
        if a <= b {
            let (lo, hi) = match ins.op {
                Op::Add(x) => (a + x as i128, b + x as i128),
                Op::Sub(x) => (x as i128 - b, x as i128 - a),
            };
            parts.push(Piece { lo, hi, n: p.n });
        }
    }
    merge(parts)
}

/// Sum overlapping pieces into a disjoint, sorted list (adjacent equal counts joined).
fn merge(parts: Vec<Piece>) -> Vec<Piece> {
    let mut events: Vec<(i128, i128)> = Vec::with_capacity(parts.len() * 2);
    for p in &parts {
        let n = i128::try_from(p.n).expect("count overflow");
        events.push((p.lo, n));
        events.push((p.hi + 1, -n));
    }
    events.sort_unstable();
    let mut out: Vec<Piece> = Vec::new();
    let mut running: i128 = 0;
    let mut i = 0;
    while i < events.len() {
        let pos = events[i].0;
        while i < events.len() && events[i].0 == pos {
            running = running.checked_add(events[i].1).expect("count overflow");
            i += 1;
        }
        if running > 0 && i < events.len() {
            let hi = events[i].0 - 1;
            let n = running as u128;
            match out.last_mut() {
                Some(last) if last.hi + 1 == pos && last.n == n => last.hi = hi,
                _ => out.push(Piece { lo: pos, hi, n }),
            }
        }
    }
    out
}

/// How many integer starting values make the program end with `target` in the accumulator.
fn count_preimages(program: &[Instr], target: i64) -> (u128, usize) {
    let mut pieces = vec![Piece { lo: -BIG, hi: BIG, n: 1 }];
    let mut widest = 1;
    for ins in program {
        pieces = apply(&pieces, ins);
        widest = widest.max(pieces.len());
    }
    let t = target as i128;
    let total = pieces.iter().filter(|p| p.lo <= t && t <= p.hi).map(|p| p.n).sum();
    (total, widest)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(&path).expect("cannot read input");
    let (count, widest) = count_preimages(&parse(&text), 2026);
    eprintln!("widest piece list: {widest}");
    println!("{count}");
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

    fn run_all(program: &[Instr], start: i64) -> i64 {
        program.iter().fold(start, |a, i| i.run(a))
    }

    #[test]
    fn example_is_40() {
        assert_eq!(count_preimages(&parse(EXAMPLE), 2026).0, 40);
    }

    #[test]
    fn example_matches_listed_values() {
        let program = parse(EXAMPLE);
        let listed = [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ];
        let found: Vec<i64> = (-20000..20000).filter(|&x| run_all(&program, x) == 2026).collect();
        assert_eq!(found, listed);
    }

    /// Tiny deterministic generator so the test needs no dependencies.
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self, range: i64) -> i64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 33) as i64) % range
        }
    }

    #[test]
    fn matches_brute_force_on_random_programs() {
        let mut rng = Lcg(12345);
        for _ in 0..3000 {
            let len = 1 + rng.next(10) as usize;
            let program: Vec<Instr> = (0..len)
                .map(|_| {
                    let x = rng.next(41) - 20;
                    let op = if rng.next(2) == 0 { Op::Add(x) } else { Op::Sub(x) };
                    let y = rng.next(61) - 30;
                    let cond = match rng.next(3) {
                        0 => None,
                        1 => Some(Cond::Less(y)),
                        _ => Some(Cond::Greater(y)),
                    };
                    Instr { op, cond }
                })
                .collect();
            let reach: i64 = program
                .iter()
                .map(|i| match i.op {
                    Op::Add(x) | Op::Sub(x) => x.abs(),
                })
                .sum();
            for target in -10i64..=10 {
                let w = target.abs() + reach + 2;
                let brute = (-w..=w).filter(|&x| run_all(&program, x) == target).count() as u128;
                assert_eq!(count_preimages(&program, target).0, brute, "{program:?} target {target}");
            }
        }
    }
}
