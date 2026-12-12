//! Day 2: a program of colours walks an endless repeating track `roygbv`.
//! Each move goes to the next matching waypoint strictly ahead.

use crate::util::{Result, colors};

/// Colour indices (0..6) of a program.
fn parse(input: &str) -> Result<Vec<usize>> {
    input
        .trim()
        .chars()
        .map(|c| colors::index(c).ok_or_else(|| format!("invalid color {c:?}").into()))
        .collect()
}

/// Total distance travelled, starting at the first red waypoint.
///
/// The distance is the forward gap modulo 6, with 0 meaning a full lap of 6.
fn total_distance(program: &[usize]) -> u64 {
    let mut pos = 0;
    let mut total = 0;
    for &target in program {
        let step = (target + 6 - pos) % 6;
        total += if step == 0 { 6 } else { step } as u64;
        pos = target;
    }
    total
}

/// Reorder the program to maximize distance.
///
/// A move from `a` to `b` costs `b - a` if `b > a`, else `b - a + 6`. The
/// `b - a` parts telescope to the final color, so
///     total = last_color + 6 * (moves that are not ascents).
/// Starting at red, at least one ascent is unavoidable (unless all are red),
/// and one is enough: put every red first (red -> red is not an ascent), then
/// everything else in descending order. That also makes the last color the
/// largest possible, i.e. the smallest non-red color present.
fn optimal_order(program: &[usize]) -> Vec<usize> {
    let mut sorted = program.to_vec();
    // Key: red sorts before everything, then colors high to low.
    sorted.sort_by_key(|&c| if c == 0 { 0 } else { 7 - c });
    sorted
}

pub fn part1(input: &str) -> Result<String> {
    Ok(format!("Part 1: {}", total_distance(&parse(input)?)))
}

pub fn part2(input: &str) -> Result<String> {
    let program = parse(input)?;
    Ok(format!(
        "Unsorted:  {}\nPart 2:    {}",
        total_distance(&program),
        total_distance(&optimal_order(&program))
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn distance(text: &str) -> u64 {
        total_distance(&parse(text).unwrap())
    }

    #[test]
    fn examples() {
        assert_eq!(distance("obbvb"), 16);
        assert_eq!(distance("roygbv"), 11);
        assert_eq!(distance("vbgyor"), 30);
        assert_eq!(distance("vvvvvv"), 35);
    }

    #[test]
    fn rejects_unknown_colors() {
        assert!(parse("rox").is_err());
    }

    /// Exhaustively find the best ordering of a multiset by trying every
    /// distinct permutation (counts per color, depth-first).
    fn brute_force(counts: &mut [usize; 6], pos: usize) -> u64 {
        let mut best = None;
        for c in 0..6 {
            if counts[c] == 0 {
                continue;
            }
            counts[c] -= 1;
            let step = (c + 6 - pos) % 6;
            let step = if step == 0 { 6 } else { step } as u64;
            let total = step + brute_force(counts, c);
            counts[c] += 1;
            best = Some(best.map_or(total, |b: u64| b.max(total)));
        }
        best.unwrap_or(0)
    }

    #[test]
    fn order_is_a_permutation() {
        let p = parse("goovrrvvroyb").unwrap();
        let mut a = p.clone();
        let mut b = optimal_order(&p);
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }

    #[test]
    fn matches_brute_force_on_all_small_multisets() {
        // Every multiset of up to 7 items over the 6 colors, including
        // ones that leave some colors out entirely.
        fn visit(counts: &mut [usize; 6], idx: usize, left: usize) {
            if idx == 6 {
                let program: Vec<usize> = (0..6)
                    .flat_map(|c| std::iter::repeat_n(c, counts[c]))
                    .collect();
                let expected = brute_force(&mut counts.clone(), 0);
                let actual = total_distance(&optimal_order(&program));
                assert_eq!(actual, expected, "counts {counts:?}");
                return;
            }
            for n in 0..=left {
                counts[idx] = n;
                visit(counts, idx + 1, left - n);
            }
            counts[idx] = 0;
        }
        visit(&mut [0; 6], 0, 7);
    }

    #[test]
    fn single_color_programs() {
        assert_eq!(total_distance(&optimal_order(&parse("vvv").unwrap())), 5 + 6 + 6);
        assert_eq!(total_distance(&optimal_order(&parse("rrr").unwrap())), 18);
    }
}
