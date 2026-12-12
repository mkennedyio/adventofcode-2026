//! Day 1: frequency counting. Multiply the three most (puzzle 1) or least
//! (puzzle 2) common numbers, with ties broken deterministically.

use crate::util::Result;
use std::collections::HashMap;

const COUNT: usize = 3;

fn counts(input: &str) -> Result<Vec<(u64, usize)>> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for token in input.split_whitespace() {
        let value: u64 = token.parse().map_err(|_| format!("not a number: {token}"))?;
        *counts.entry(value).or_insert(0) += 1;
    }
    Ok(counts.into_iter().collect())
}

/// Product of the `n` most frequent numbers (ties: larger number first).
fn most_common(input: &str, n: usize) -> Result<u64> {
    let mut ranked = counts(input)?;
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
    product(&ranked, n)
}

/// Product of the `n` least frequent numbers (ties: smaller number first).
fn least_common(input: &str, n: usize) -> Result<u64> {
    let mut ranked = counts(input)?;
    ranked.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    product(&ranked, n)
}

fn product(ranked: &[(u64, usize)], n: usize) -> Result<u64> {
    ranked
        .iter()
        .take(n)
        .try_fold(1u64, |acc, &(value, _)| acc.checked_mul(value))
        .ok_or_else(|| "product overflowed u64".into())
}

pub fn part1(input: &str) -> Result<String> {
    Ok(most_common(input, COUNT)?.to_string())
}

pub fn part2(input: &str) -> Result<String> {
    Ok(least_common(input, COUNT)?.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies_three_most_common() {
        // 2 appears 3x, 5 appears 2x, 7 appears 2x, 9 appears 1x
        let input = "2\n5\n2\n7\n9\n2\n5\n7\n";
        assert_eq!(most_common(input, 3).unwrap(), 2 * 5 * 7);
    }

    #[test]
    fn multiplies_three_least_common() {
        // 2 appears 3x, 5 appears 2x, 7 appears 2x, 9 appears 1x, 4 appears 4x
        let input = "2\n5\n2\n7\n9\n2\n5\n7\n4\n4\n4\n4\n";
        assert_eq!(least_common(input, 3).unwrap(), 9 * 5 * 7);
    }

    #[test]
    fn rejects_non_numbers() {
        assert!(part1("1 2 x").is_err());
    }
}
