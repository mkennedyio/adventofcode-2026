//! Day 9: PCB trace repair. Every cell that is not `#` has exactly two open
//! sides, and the traces form one single loop through all of them.
//!
//! Each edge shared by two cells is Unknown, Yes or No. Puzzle 1 is propagation
//! of the "exactly 2 open sides" rule to a fixpoint. Puzzle 2 reuses it inside a
//! depth-first search (clone the board, branch on an unknown edge next to a cell
//! with one open side) and prunes any closed loop shorter than the whole board.

use crate::util::{Result, grid::{self, DIRS4, Grid}};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Edge {
    Unknown,
    Yes,
    No,
}

#[derive(Debug)]
struct Contradiction;

/// Sides are numbered like `DIRS4`: 0 = N, 1 = E, 2 = S, 3 = W.
fn shape_sides(c: char) -> Option<[bool; 4]> {
    match c {
        '|' => Some([true, false, true, false]),
        '-' => Some([false, true, false, true]),
        'F' => Some([false, true, true, false]),
        '7' => Some([false, false, true, true]),
        'L' => Some([true, true, false, false]),
        'J' => Some([true, false, false, true]),
        _ => None,
    }
}

fn shape_from_sides(s: [bool; 4]) -> char {
    for c in ['|', '-', 'F', '7', 'L', 'J'] {
        if shape_sides(c) == Some(s) {
            return c;
        }
    }
    '.'
}

/// Prime weight of a trace shape, used by the checksum.
fn component(c: char) -> u64 {
    match c {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

#[derive(Clone)]
struct Board {
    w: usize,
    h: usize,
    grid: Grid,
    // east[y*w+x]: edge between (x,y) and (x+1,y); south: between (x,y) and (x,y+1)
    east: Vec<Edge>,
    south: Vec<Edge>,
}

impl Board {
    fn parse(text: &str) -> Result<Board> {
        let grid = grid::parse(text);
        if grid.is_empty() || grid.iter().any(|row| row.len() != grid[0].len()) {
            return Err("board must be a non-empty rectangle".into());
        }
        let (h, w) = (grid.len(), grid[0].len());
        Ok(Board {
            w,
            h,
            grid,
            east: vec![Edge::Unknown; w * h],
            south: vec![Edge::Unknown; w * h],
        })
    }

    /// Locate the edge variable on side `d` of cell (x, y). None means the board boundary.
    fn slot(&self, x: usize, y: usize, d: usize) -> Option<(bool, usize)> {
        let (nx, ny) = grid::step((x, y), DIRS4[d], self.w, self.h)?;
        Some(match d {
            0 => (false, ny * self.w + nx), // south edge of the cell above
            1 => (true, y * self.w + x),
            2 => (false, y * self.w + x),
            _ => (true, ny * self.w + nx), // east edge of the cell to the left
        })
    }

    fn get(&self, x: usize, y: usize, d: usize) -> Edge {
        match self.slot(x, y, d) {
            None => Edge::No,
            Some((true, i)) => self.east[i],
            Some((false, i)) => self.south[i],
        }
    }

    /// Set an edge. Returns Ok(true) if it changed.
    fn set(&mut self, x: usize, y: usize, d: usize, v: Edge) -> std::result::Result<bool, Contradiction> {
        let cur = self.get(x, y, d);
        if cur == v {
            return Ok(false);
        }
        if cur != Edge::Unknown {
            return Err(Contradiction);
        }
        let (is_east, i) = self.slot(x, y, d).expect("boundary is always No");
        if is_east {
            self.east[i] = v;
        } else {
            self.south[i] = v;
        }
        Ok(true)
    }

    /// Fix the edges of every `#` and every cell whose shape is already given.
    fn init(&mut self) -> std::result::Result<(), Contradiction> {
        for y in 0..self.h {
            for x in 0..self.w {
                let c = self.grid[y][x];
                if c == '#' {
                    for d in 0..4 {
                        self.set(x, y, d, Edge::No)?;
                    }
                } else if let Some(sides) = shape_sides(c) {
                    for d in 0..4 {
                        let v = if sides[d] { Edge::Yes } else { Edge::No };
                        self.set(x, y, d, v)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Apply the "exactly 2 open sides" rule to every non-obstruction cell until nothing changes.
    fn propagate(&mut self) -> std::result::Result<(), Contradiction> {
        let mut changed = true;
        while changed {
            changed = false;
            for y in 0..self.h {
                for x in 0..self.w {
                    if self.grid[y][x] == '#' {
                        continue;
                    }
                    let sides: Vec<Edge> = (0..4).map(|d| self.get(x, y, d)).collect();
                    let yes = sides.iter().filter(|&&e| e == Edge::Yes).count();
                    let open = sides.iter().filter(|&&e| e != Edge::No).count();
                    if yes > 2 || open < 2 {
                        return Err(Contradiction);
                    }
                    let fill = if yes == 2 {
                        Edge::No
                    } else if open == 2 {
                        Edge::Yes
                    } else {
                        continue;
                    };
                    for d in 0..4 {
                        if sides[d] == Edge::Unknown {
                            changed |= self.set(x, y, d, fill)?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// The deduced shape at (x, y): '#', a trace shape, or '.' if undetermined.
    fn resolved(&self, x: usize, y: usize) -> char {
        let c = self.grid[y][x];
        if c == '#' {
            return '#';
        }
        let mut s = [false; 4];
        for d in 0..4 {
            match self.get(x, y, d) {
                Edge::Yes => s[d] = true,
                Edge::Unknown => return '.',
                Edge::No => {}
            }
        }
        shape_from_sides(s)
    }

    fn rendered(&self) -> Vec<String> {
        (0..self.h)
            .map(|y| (0..self.w).map(|x| self.resolved(x, y)).collect())
            .collect()
    }

    /// Checksum of the resolved board.
    fn score(&self) -> u64 {
        let mut total = 0;
        for y in 0..self.h {
            for x in 0..self.w {
                total += (1 + y as u64 + x as u64 * 1000) * component(self.resolved(x, y));
            }
        }
        total
    }

    fn free_cells(&self) -> usize {
        self.grid.iter().flatten().filter(|&&c| c != '#').count()
    }

    fn yes_count(&self, x: usize, y: usize) -> usize {
        (0..4).filter(|&d| self.get(x, y, d) == Edge::Yes).count()
    }

    /// Err if a closed loop shorter than the whole board exists. Ok(true) if the
    /// single loop covers every non-obstruction cell.
    fn check_loops(&self) -> std::result::Result<bool, Contradiction> {
        let total = self.free_cells();
        let mut seen = vec![false; self.w * self.h];
        for sy in 0..self.h {
            for sx in 0..self.w {
                if self.grid[sy][sx] == '#' || seen[sy * self.w + sx] || self.yes_count(sx, sy) != 2 {
                    continue;
                }
                let (mut x, mut y) = (sx, sy);
                let mut from = 4; // side we arrived from
                let mut len = 0;
                loop {
                    seen[y * self.w + x] = true;
                    len += 1;
                    // pick the Yes side that is not the one we came in on
                    let Some(d) = (0..4).find(|&d| d != from && self.get(x, y, d) == Edge::Yes) else {
                        break;
                    };
                    let nx = (x as i32 + DIRS4[d].0) as usize;
                    let ny = (y as i32 + DIRS4[d].1) as usize;
                    from = (d + 2) % 4;
                    if (nx, ny) == (sx, sy) {
                        // closed a loop
                        return if len == total { Ok(true) } else { Err(Contradiction) };
                    }
                    if seen[ny * self.w + nx] || self.yes_count(nx, ny) != 2 {
                        break;
                    }
                    x = nx;
                    y = ny;
                }
            }
        }
        Ok(false)
    }

    /// An unknown edge next to a cell that already has one open side (extends a path).
    fn pick_branch(&self) -> Option<(usize, usize, usize)> {
        let mut any = None;
        for y in 0..self.h {
            for x in 0..self.w {
                if self.grid[y][x] == '#' {
                    continue;
                }
                if let Some(d) = (0..4).find(|&d| self.get(x, y, d) == Edge::Unknown) {
                    if self.yes_count(x, y) == 1 {
                        return Some((x, y, d));
                    }
                    any.get_or_insert((x, y, d));
                }
            }
        }
        any
    }
}

/// Puzzle 1: propagation alone. Returns the checksum and the rendered board.
fn solve_by_propagation(text: &str) -> Result<(u64, Vec<String>)> {
    let mut b = Board::parse(text)?;
    b.init().map_err(|_| "contradictory board")?;
    b.propagate().map_err(|_| "contradictory board")?;
    Ok((b.score(), b.rendered()))
}

/// Depth-first search with propagation. Returns the completed board if one exists.
fn search(mut b: Board) -> Option<Board> {
    b.propagate().ok()?;
    if b.check_loops().ok()? {
        return Some(b);
    }
    let (x, y, d) = b.pick_branch()?;
    for v in [Edge::Yes, Edge::No] {
        let mut next = b.clone();
        if next.set(x, y, d, v).is_ok()
            && let Some(done) = search(next)
        {
            return Some(done);
        }
    }
    None
}

/// Puzzle 2: search for the single loop. None if there is no such solution.
fn solve_by_search(text: &str) -> Result<Option<(u64, Vec<String>)>> {
    let mut b = Board::parse(text)?;
    if b.init().is_err() {
        return Ok(None);
    }
    Ok(search(b).map(|done| (done.score(), done.rendered())))
}

pub fn part1(input: &str) -> Result<String> {
    Ok(solve_by_propagation(input)?.0.to_string())
}

pub fn part2(input: &str) -> Result<String> {
    let text = input.to_string();
    // Deep boards recurse deeply; give the search a big stack.
    let handle = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || solve_by_search(&text).map_err(|e| e.to_string()))?;
    match handle.join().map_err(|_| "search thread panicked")?? {
        Some((total, _)) => Ok(total.to_string()),
        None => Ok("no single-loop solution".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY: &str = "F-7\n|#|\nL-J\n";

    const FIRST: &str = "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n";
    const FIRST_SOLVED: &str = "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ";

    const LARGE: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    const LARGE_PROPAGATED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J";

    const LARGE_SOLVED: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    #[test]
    fn puzzle1_tiny_example() {
        assert_eq!(solve_by_propagation(TINY).unwrap().0, 50104);
    }

    #[test]
    fn corner_value_from_description() {
        // J at the bottom-right of a 3 wide, 26 tall board: (1 + 25 + 2*1000) * 13
        assert_eq!((1 + 25 + 2 * 1000) * component('J'), 26338);
    }

    #[test]
    fn puzzle1_large_example() {
        let (total, rendered) = solve_by_propagation(LARGE).unwrap();
        assert_eq!(rendered.join("\n"), LARGE_PROPAGATED);
        assert_eq!(total, 1853455);
    }

    #[test]
    fn puzzle2_first_example() {
        let (total, r) = solve_by_search(FIRST).unwrap().unwrap();
        assert_eq!(r.join("\n"), FIRST_SOLVED);
        assert_eq!(total, 662985);
    }

    #[test]
    fn puzzle2_large_example() {
        let (total, r) = solve_by_search(LARGE).unwrap().unwrap();
        assert_eq!(r.join("\n"), LARGE_SOLVED);
        assert_eq!(total, 2663193);
    }

    #[test]
    fn rejects_empty_board() {
        assert!(Board::parse("").is_err());
    }
}
