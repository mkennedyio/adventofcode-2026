use std::error::Error;

/// Counts squares at any rotation whose four corners are all '#'.
///
/// Corner A has a side to B of (dr, dc); turning that by 90 degrees gives the
/// others. Exactly one side of any square has dr >= 0 and dc > 0, so only
/// searching those counts each square once. Rows must be equal length.
fn count_squares(grid: &[Vec<u8>]) -> u64 {
    // Signed coordinates: a corner can fall off any edge of the grid.
    let filled = |r: isize, c: isize| {
        r >= 0
            && c >= 0
            && grid
                .get(r as usize)
                .and_then(|row| row.get(c as usize))
                == Some(&b'#')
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

fn parse_grid(text: &str) -> Vec<Vec<u8>> {
    text.lines().map(|line| line.as_bytes().to_vec()).collect()
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let grid = parse_grid(&std::fs::read_to_string(&path)?);
    if grid.iter().any(|row| row.len() != grid[0].len()) {
        return Err("grid rows have different lengths".into());
    }
    println!("{}", count_squares(&grid));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(text: &str) -> u64 {
        count_squares(&parse_grid(text))
    }

    #[test]
    fn empty_and_incomplete() {
        assert_eq!(count(""), 0);
        assert_eq!(count("#"), 0);
        assert_eq!(count(".#.\n#.#\n..."), 0);
    }

    #[test]
    fn upright() {
        assert_eq!(count("##\n##"), 1);
        assert_eq!(count("#..#\n#..#"), 0);
    }

    #[test]
    fn diamond() {
        assert_eq!(count(".#.\n#.#\n.#."), 1);
    }

    #[test]
    fn tilted_not_45_degrees() {
        // Side step (1, 2), in both mirror orientations.
        assert_eq!(count(".#..\n...#\n#...\n..#."), 1);
        assert_eq!(count("..#.\n#...\n...#\n.#.."), 1);
    }

    #[test]
    fn full_grids() {
        // An n x n grid of points holds n^2 (n^2 - 1) / 12 squares.
        for n in 1..=8usize {
            let grid = vec![vec![b'#'; n]; n];
            assert_eq!(count_squares(&grid), (n * n * (n * n - 1) / 12) as u64);
        }
    }
}
