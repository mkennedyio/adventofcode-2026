//! Day 4: the shortest pattern that, repeated and truncated, produces a line of
//! colours where `?` matches anything. Puzzle 1 sums the period of every line,
//! puzzle 2 finds the period of all lines joined into one.

use crate::util::{Result, colors};

/// Length of the shortest substring that, repeated and truncated, can produce
/// `s`. Returns 0 for empty input.
///
/// A period `p` works when every residue class mod `p` holds at most one
/// distinct colour, so each pattern slot remembers the colour it was given.
fn shortest_period(s: &[u8]) -> usize {
    // seen[j] is the colour required at pattern position j, '?' if none yet.
    let mut seen = Vec::with_capacity(s.len());
    (1..=s.len())
        .find(|&p| {
            seen.clear();
            seen.resize(p, b'?');
            // `all` stops at the first clash, rejecting this length early.
            s.iter().enumerate().all(|(i, &c)| {
                if c == b'?' {
                    return true;
                }
                let slot = &mut seen[i % p];
                if *slot == b'?' {
                    *slot = c;
                }
                *slot == c
            })
        })
        .unwrap_or(0)
}

fn is_pattern_char(b: u8) -> bool {
    b == b'?' || colors::is_color(b)
}

pub fn part1(input: &str) -> Result<String> {
    let mut sum = 0;
    for (number, line) in input.lines().enumerate() {
        if !line.bytes().all(is_pattern_char) {
            return Err(format!("line {}: unexpected character", number + 1).into());
        }
        sum += shortest_period(line.as_bytes());
    }
    Ok(sum.to_string())
}

pub fn part2(input: &str) -> Result<String> {
    let joined: Vec<u8> = input.lines().flat_map(str::bytes).collect();
    if let Some(i) = joined.iter().position(|&c| !is_pattern_char(c)) {
        return Err(format!("unexpected character at position {i}").into());
    }
    Ok(shortest_period(&joined).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Slow but obvious: every pair a multiple of p apart must be compatible.
    fn reference(s: &[u8]) -> usize {
        (1..=s.len())
            .find(|&p| {
                (0..s.len()).all(|i| {
                    (i + p..s.len())
                        .step_by(p)
                        .all(|j| s[i] == b'?' || s[j] == b'?' || s[i] == s[j])
                })
            })
            .unwrap_or(0)
    }

    #[test]
    fn periods() {
        for (line, expected) in [
            ("", 0),
            ("r", 1),
            ("rgbrgbrgbr", 3),
            ("r?g", 3),
            ("r???r?", 1),
            ("?????", 1),
            ("rgbv", 4),
            ("r?rg", 2),
        ] {
            assert_eq!(shortest_period(line.as_bytes()), expected, "{line}");
        }
    }

    #[test]
    fn matches_reference_on_all_short_strings() {
        // Every string over {r, g, ?} up to length 8.
        for len in 0..=8u32 {
            for mut n in 0..3usize.pow(len) {
                let s: Vec<u8> = (0..len)
                    .map(|_| {
                        let c = b"rg?"[n % 3];
                        n /= 3;
                        c
                    })
                    .collect();
                assert_eq!(shortest_period(&s), reference(&s), "{s:?}");
            }
        }
    }

    #[test]
    fn puzzle_one_sums_lines() {
        assert_eq!(part1("r?g\nrgrg\n??\n").unwrap(), "6");
        assert!(part1("rgx").is_err());
    }

    #[test]
    fn puzzle_two_joins_across_lines() {
        // "rg" + "br" + "\r\ng" would be one string rgbrg: period 3.
        assert_eq!(part2("rg\nbr\r\ng\n").unwrap(), "3");
        assert!(part2("rg x").is_err());
    }
}
