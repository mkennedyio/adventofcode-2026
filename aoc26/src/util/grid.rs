//! Character grids: parsing, bounds-checked neighbours and BFS.

use std::collections::VecDeque;

pub type Grid = Vec<Vec<char>>;

/// Distance value for cells a BFS never reached.
pub const UNREACHABLE: u64 = u64::MAX;

/// Compass steps as (dx, dy): north, east, south, west.
pub const DIRS4: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// One grid of characters; blank lines are ignored.
pub fn parse(text: &str) -> Grid {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect())
        .collect()
}

/// Several grids separated by blank lines.
pub fn parse_blocks(text: &str) -> Vec<Grid> {
    text.replace("\r\n", "\n")
        .split("\n\n")
        .map(parse)
        .filter(|g| !g.is_empty())
        .collect()
}

/// Lines as raw bytes, with no filtering (rows may be checked for length by the caller).
pub fn parse_bytes(text: &str) -> Vec<Vec<u8>> {
    text.lines().map(|line| line.as_bytes().to_vec()).collect()
}

/// The cell one step from `(x, y)` in direction `(dx, dy)`, if it is inside a `w` x `h` grid.
pub fn step((x, y): (usize, usize), (dx, dy): (i32, i32), w: usize, h: usize) -> Option<(usize, usize)> {
    let nx = x as i64 + dx as i64;
    let ny = y as i64 + dy as i64;
    (nx >= 0 && ny >= 0 && nx < w as i64 && ny < h as i64).then_some((nx as usize, ny as usize))
}

/// In-bounds orthogonal neighbours of `(x, y)`, in the order of `DIRS4`.
pub fn neighbors(pos: (usize, usize), w: usize, h: usize) -> impl Iterator<Item = (usize, usize)> {
    DIRS4.into_iter().filter_map(move |d| step(pos, d, w, h))
}

/// Shortest distance in steps from `start` (as `(x, y)`) to every cell, moving only
/// through cells where `open(cell)` holds. Unreached cells hold `UNREACHABLE`.
pub fn bfs(grid: &Grid, start: (usize, usize), open: impl Fn(char) -> bool) -> Vec<Vec<u64>> {
    let (h, w) = (grid.len(), grid[0].len());
    let mut dist = vec![vec![UNREACHABLE; w]; h];
    dist[start.1][start.0] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some((x, y)) = queue.pop_front() {
        let d = dist[y][x];
        for (nx, ny) in neighbors((x, y), w, h) {
            if open(grid[ny][nx]) && dist[ny][nx] == UNREACHABLE {
                dist[ny][nx] = d + 1;
                queue.push_back((nx, ny));
            }
        }
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_one_and_many() {
        assert_eq!(parse("ab\n\ncd\n"), vec![vec!['a', 'b'], vec!['c', 'd']]);
        assert_eq!(parse_blocks("ab\ncd\n\nef\n").len(), 2);
        assert_eq!(parse_blocks("ab\r\n\r\ncd\r\n").len(), 2);
    }

    #[test]
    fn steps_stay_inside() {
        assert_eq!(step((0, 0), (-1, 0), 3, 3), None);
        assert_eq!(step((2, 2), (1, 0), 3, 3), None);
        assert_eq!(step((1, 1), (0, -1), 3, 3), Some((1, 0)));
        assert_eq!(neighbors((0, 0), 3, 3).collect::<Vec<_>>(), vec![(1, 0), (0, 1)]);
    }

    #[test]
    fn bfs_respects_walls() {
        let g = parse("..#\n.#.\n...\n");
        let d = bfs(&g, (0, 0), |c| c == '.');
        assert_eq!(d[2][2], 4);
        assert_eq!(d[0][2], UNREACHABLE);
    }
}
