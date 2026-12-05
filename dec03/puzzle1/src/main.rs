use std::error::Error;

/// Counts axis-aligned squares whose four corners are all '#'.
/// Each square is found once, from its top edge. Rows must be equal length.
fn count_squares(grid: &[Vec<u8>]) -> u64 {
    let mut count = 0;
    for (r, row) in grid.iter().enumerate() {
        let cols: Vec<usize> = (0..row.len()).filter(|&c| row[c] == b'#').collect();
        for (i, &c1) in cols.iter().enumerate() {
            for &c2 in &cols[i + 1..] {
                if let Some(bottom) = grid.get(r + (c2 - c1)) {
                    if bottom[c1] == b'#' && bottom[c2] == b'#' {
                        count += 1;
                    }
                }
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
        assert_eq!(count("##\n#."), 0);
    }

    #[test]
    fn single_square_ignores_interior() {
        assert_eq!(count("##\n##"), 1);
        assert_eq!(count("#.#\n...\n#.#"), 1);
    }

    #[test]
    fn rectangle_is_not_a_square() {
        assert_eq!(count("#..#\n#..#"), 0);
    }

    #[test]
    fn shared_corner_different_sizes() {
        // Sides 1 and 2 share the top-left corner.
        assert_eq!(count("###\n##.\n#.#"), 2);
    }

    #[test]
    fn full_grid() {
        // 3x3: four of side 1, one of side 2.
        assert_eq!(count("###\n###\n###"), 5);
        // 4x4: 9 + 4 + 1.
        assert_eq!(count("####\n####\n####\n####"), 14);
    }

    #[test]
    fn non_square_grid() {
        assert_eq!(count("###\n###"), 2);
        assert_eq!(count("##\n##\n##"), 2);
    }
}
