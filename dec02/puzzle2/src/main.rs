use std::fs;

const TRACK: &str = "roygbv";

fn color_index(c: char) -> usize {
    TRACK.find(c).unwrap_or_else(|| panic!("invalid color {c:?}"))
}

/// Total distance travelled running `program` (color indices 0..6) on the
/// repeating track `roygbv...`, starting at the first red waypoint.
/// Each move goes strictly forward, so a repeat of the same color costs 6.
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

fn parse(input: &str) -> Vec<usize> {
    input.trim().chars().map(color_index).collect()
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    let program = parse(&input);
    println!("Unsorted:  {}", total_distance(&program));
    println!("Part 2:    {}", total_distance(&optimal_order(&program)));
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let p = parse("goovrrvvroyb");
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
                    .flat_map(|c| std::iter::repeat(c).take(counts[c]))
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
        assert_eq!(total_distance(&optimal_order(&parse("vvv"))), 5 + 6 + 6);
        assert_eq!(total_distance(&optimal_order(&parse("rrr"))), 18);
    }
}
