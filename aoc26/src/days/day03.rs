//! Day 3: count squares whose four corners are all `#`.
//! Puzzle 1 counts axis-aligned squares, puzzle 2 squares at any rotation.

use crate::util::{Result, grid};

fn parse(input: &str) -> Result<Vec<Vec<u8>>> {
    let g = grid::parse_bytes(input);
    if g.iter().any(|row| row.len() != g[0].len()) {
        return Err("grid rows have different lengths".into());
    }
    Ok(g)
}

/// Axis-aligned squares. Each square is found once, from its top edge.
fn count_upright(grid: &[Vec<u8>]) -> u64 {
    let mut count = 0;
    for (r, row) in grid.iter().enumerate() {
        let cols: Vec<usize> = (0..row.len()).filter(|&c| row[c] == b'#').collect();
        for (i, &c1) in cols.iter().enumerate() {
            for &c2 in &cols[i + 1..] {
                if let Some(bottom) = grid.get(r + (c2 - c1))
                    && bottom[c1] == b'#'
                    && bottom[c2] == b'#'
                {
                    count += 1;
                }
            }
        }
    }
    count
}

/// Squares at any rotation.
///
/// Corner A has a side to B of (dr, dc); turning that by 90 degrees gives the
/// others. Exactly one side of any square has dr >= 0 and dc > 0, so only
/// searching those counts each square once.
fn count_any_rotation(grid: &[Vec<u8>]) -> u64 {
    // Signed coordinates: a corner can fall off any edge of the grid.
    let filled = |r: isize, c: isize| {
        r >= 0
            && c >= 0
            && grid.get(r as usize).and_then(|row| row.get(c as usize)) == Some(&b'#')
    };

    // Row-major order, so every B with dr >= 0 and dc > 0 comes after its A.
    let points: Vec<(isize, isize)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &cell)| cell == b'#')
                .map(move |(c, _)| (r as isize, c as isize))
        })
        .collect();

    let mut count = 0;
    for (i, &(r, c)) in points.iter().enumerate() {
        for &(br, bc) in &points[i + 1..] {
            let (dr, dc) = (br - r, bc - c);
            if dc > 0 && filled(br + dc, bc - dr) && filled(r + dc, c - dr) {
                count += 1;
            }
        }
    }
    count
}

pub fn part1(input: &str) -> Result<String> {
    Ok(count_upright(&parse(input)?).to_string())
}

pub fn part2(input: &str) -> Result<String> {
    Ok(count_any_rotation(&parse(input)?).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upright(text: &str) -> u64 {
        count_upright(&grid::parse_bytes(text))
    }

    fn rotated(text: &str) -> u64 {
        count_any_rotation(&grid::parse_bytes(text))
    }

    #[test]
    fn empty_and_incomplete() {
        for count in [upright, rotated] {
            assert_eq!(count(""), 0);
            assert_eq!(count("#"), 0);
        }
        assert_eq!(upright("##\n#."), 0);
        assert_eq!(rotated(".#.\n#.#\n..."), 0);
    }

    #[test]
    fn single_square_ignores_interior() {
        assert_eq!(upright("##\n##"), 1);
        assert_eq!(upright("#.#\n...\n#.#"), 1);
    }

    #[test]
    fn rectangle_is_not_a_square() {
        assert_eq!(upright("#..#\n#..#"), 0);
        assert_eq!(rotated("#..#\n#..#"), 0);
    }

    #[test]
    fn shared_corner_different_sizes() {
        // Sides 1 and 2 share the top-left corner.
        assert_eq!(upright("###\n##.\n#.#"), 2);
    }

    #[test]
    fn full_grid() {
        // 3x3: four of side 1, one of side 2.
        assert_eq!(upright("###\n###\n###"), 5);
        // 4x4: 9 + 4 + 1.
        assert_eq!(upright("####\n####\n####\n####"), 14);
    }

    #[test]
    fn non_square_grid() {
        assert_eq!(upright("###\n###"), 2);
        assert_eq!(upright("##\n##\n##"), 2);
    }

    #[test]
    fn diamond_and_tilted() {
        assert_eq!(rotated(".#.\n#.#\n.#."), 1);
        // Side step (1, 2), in both mirror orientations.
        assert_eq!(rotated(".#..\n...#\n#...\n..#."), 1);
        assert_eq!(rotated("..#.\n#...\n...#\n.#.."), 1);
    }

    #[test]
    fn rotated_counts_every_upright_square_too() {
        assert_eq!(rotated("##\n##"), 1);
    }

    #[test]
    fn full_grids_any_rotation() {
        // An n x n grid of points holds n^2 (n^2 - 1) / 12 squares.
        for n in 1..=8usize {
            let grid = vec![vec![b'#'; n]; n];
            assert_eq!(count_any_rotation(&grid), (n * n * (n * n - 1) / 12) as u64);
        }
    }

    #[test]
    fn ragged_rows_are_rejected() {
        assert!(part1("##\n#\n").is_err());
    }
}
