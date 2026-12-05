use std::collections::HashMap;
use std::fs;

/// Returns the product of the `n` most frequent numbers.
/// Ties in frequency are broken by the larger number first, so results are deterministic.
fn solve(input: &str, n: usize) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for token in input.split_whitespace() {
        let value: u64 = token.parse().expect("input should only contain numbers");
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    ranked.iter().take(n).map(|&(value, _)| value).product()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("{}", solve(&input, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies_three_most_common() {
        // 2 appears 3x, 5 appears 2x, 7 appears 2x, 9 appears 1x
        let input = "2\n5\n2\n7\n9\n2\n5\n7\n";
        assert_eq!(solve(input, 3), 2 * 5 * 7);
    }
}
