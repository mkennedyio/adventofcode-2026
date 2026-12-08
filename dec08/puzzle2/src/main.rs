use std::error::Error;

/// Puzzle 2 moves the password this much further along the string.
const START_SHIFT: u64 = 100_000_000_000_000;

struct Puzzle {
    seed: Vec<char>,
    /// 1-based position of the first password character.
    start: u64,
    length: u64,
}

fn parse(text: &str) -> Result<Puzzle, Box<dyn Error>> {
    let field = |name: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix(':'))
            .map(str::trim)
            .ok_or_else(|| format!("missing {name}"))
    };
    let puzzle = Puzzle {
        seed: field("Seed")?.chars().collect(),
        start: field("Password start")?.parse()?,
        length: field("Password length")?.parse()?,
    };
    // With a shorter seed, step 2 would read past the end of the string.
    if puzzle.seed.len() < 2 || puzzle.start == 0 {
        return Err("need a seed of 2+ characters and a start of 1 or more".into());
    }
    Ok(puzzle)
}

/// The character at 1-based position `p` of the generated string, found
/// without generating it.
///
/// Step n appends positions n..=2n-1 reversed, so every appended character is
/// a copy of an earlier one. Follow the copies back until reaching the seed.
fn char_at(seed: &[char], mut p: u64) -> char {
    let len = seed.len() as u64;
    while p > len {
        let offset = u128::from(p - len);
        // The step that wrote p: the smallest n with n(n+1)/2 >= offset.
        let mut n = ((8 * offset + 1).isqrt() - 1) / 2;
        while n * (n + 1) / 2 < offset {
            n += 1;
        }
        // k is the place within that step's block, 1..=n.
        let k = offset - n * (n - 1) / 2;
        p = (2 * n - k) as u64;
    }
    seed[p as usize - 1]
}

fn password(puzzle: &Puzzle) -> String {
    (puzzle.start..puzzle.start + puzzle.length)
        .map(|p| char_at(&puzzle.seed, p))
        .collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let mut puzzle = parse(&std::fs::read_to_string(&path)?)?;
    puzzle.start += START_SHIFT;
    println!("password: {}", password(&puzzle));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Straightforward generation, used to check the trace-back.
    fn generate(seed: &str, min_len: usize) -> Vec<char> {
        let mut s: Vec<char> = seed.chars().collect();
        let mut n = 1;
        while s.len() < min_len {
            let block: Vec<char> = s[n - 1..2 * n - 1].iter().rev().copied().collect();
            s.extend(block);
            n += 1;
        }
        s
    }

    #[test]
    fn matches_the_worked_example() {
        let step11 = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";
        assert_eq!(generate("abcde", step11.len()).iter().collect::<String>(), step11);
        let puzzle = parse("Seed: abcde\nPassword start: 60\nPassword length: 8\n").unwrap();
        assert_eq!(password(&puzzle), step11[59..67]);
    }

    #[test]
    fn trace_back_matches_generation() {
        for seed in ["ab", "abc", "abcde", "njdpgsrw"] {
            let chars: Vec<char> = seed.chars().collect();
            for (i, &c) in generate(seed, 20_000).iter().enumerate() {
                assert_eq!(char_at(&chars, i as u64 + 1), c, "{seed} position {}", i + 1);
            }
        }
    }
}
