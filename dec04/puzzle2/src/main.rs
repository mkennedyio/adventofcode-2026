use std::error::Error;

/// Length of the shortest substring that, repeated and truncated, can produce
/// `s`. A '?' matches any colour. Returns 0 for empty input.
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

/// Joins all lines into one, rejecting anything that is not a colour or '?'.
fn join_lines(text: &str) -> Result<Vec<u8>, String> {
    let joined: Vec<u8> = text.lines().flat_map(str::bytes).collect();
    match joined.iter().position(|c| !b"roygbv?".contains(c)) {
        Some(i) => Err(format!("unexpected character at position {i}")),
        None => Ok(joined),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let line = join_lines(&std::fs::read_to_string(&path)?)?;
    println!("{}", shortest_period(&line));
    Ok(())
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
    fn known_cases() {
        for (line, expected) in [("", 0), ("rgbrgbrgbr", 3), ("r?g", 3), ("r???r?", 1), ("?????", 1)] {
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
    fn joins_across_lines() {
        assert_eq!(join_lines("rg\nbr\r\ng\n"), Ok(b"rgbrg".to_vec()));
        assert!(join_lines("rg x").is_err());
    }
}
