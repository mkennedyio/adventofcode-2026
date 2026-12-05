use std::error::Error;

/// Length of the shortest substring that, repeated and truncated, can produce
/// `line`. A '?' matches any colour. Returns 0 for an empty line.
fn shortest_period(line: &[u8]) -> usize {
    (1..=line.len())
        .find(|&p| {
            // Positions start, start + p, ... share one pattern character,
            // so each such group may hold only one distinct colour.
            (0..p).all(|start| {
                let mut colors = line[start..].iter().step_by(p).filter(|&&c| c != b'?');
                match colors.next() {
                    Some(first) => colors.all(|c| c == first),
                    None => true,
                }
            })
        })
        .unwrap_or(0)
}

fn total(text: &str) -> Result<usize, String> {
    let mut sum = 0;
    for (number, line) in text.lines().enumerate() {
        if !line.bytes().all(|c| b"roygbv?".contains(&c)) {
            return Err(format!("line {}: unexpected character", number + 1));
        }
        sum += shortest_period(line.as_bytes());
    }
    Ok(sum)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    println!("{}", total(&std::fs::read_to_string(&path)?)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn sums_lines() {
        assert_eq!(total("r?g\nrgrg\n??\n"), Ok(6));
        assert!(total("rgx").is_err());
    }
}
