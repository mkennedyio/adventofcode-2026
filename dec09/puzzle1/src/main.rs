use std::env;
use std::fs;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Edge {
    Unknown,
    Yes,
    No,
}

// Sides: 0 = N, 1 = E, 2 = S, 3 = W
const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

struct Board {
    w: usize,
    h: usize,
    grid: Vec<Vec<char>>,
    // east[y*w+x]: edge between (x,y) and (x+1,y); south: between (x,y) and (x,y+1)
    east: Vec<Edge>,
    south: Vec<Edge>,
}

#[derive(Debug)]
struct Contradiction;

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

impl Board {
    fn parse(text: &str) -> Board {
        let grid: Vec<Vec<char>> = text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| l.chars().collect())
            .collect();
        let h = grid.len();
        let w = grid[0].len();
        Board {
            w,
            h,
            grid,
            east: vec![Edge::Unknown; w * h],
            south: vec![Edge::Unknown; w * h],
        }
    }

    /// Locate the edge variable on side `d` of cell (x, y). None means the board boundary.
    fn slot(&self, x: usize, y: usize, d: usize) -> Option<(bool, usize)> {
        let (dx, dy) = DIRS[d];
        let nx = x as i32 + dx;
        let ny = y as i32 + dy;
        if nx < 0 || ny < 0 || nx >= self.w as i32 || ny >= self.h as i32 {
            return None;
        }
        let (nx, ny) = (nx as usize, ny as usize);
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
    fn set(&mut self, x: usize, y: usize, d: usize, v: Edge) -> Result<bool, Contradiction> {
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

    fn init(&mut self) -> Result<(), Contradiction> {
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
    fn propagate(&mut self) -> Result<(), Contradiction> {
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
}

fn solve(text: &str) -> (u64, Vec<String>) {
    let mut b = Board::parse(text);
    b.init().expect("contradictory board");
    b.propagate().expect("contradictory board");
    let mut total = 0;
    for y in 0..b.h {
        for x in 0..b.w {
            let c = b.resolved(x, y);
            total += (1 + y as u64 + x as u64 * 1000) * component(c);
        }
    }
    (total, b.rendered())
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(&path).expect("cannot read input");
    let (total, _) = solve(&text);
    println!("{total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINY: &str = "F-7\n|#|\nL-J\n";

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

    const LARGE_SOLVED: &str = "\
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

    #[test]
    fn tiny_example() {
        assert_eq!(solve(TINY).0, 50104);
    }

    #[test]
    fn corner_value_from_description() {
        // J at the bottom-right of a 3 wide, 26 tall board: (1 + 25 + 2*1000) * 13
        assert_eq!((1 + 25 + 2 * 1000) * component('J'), 26338);
    }

    #[test]
    fn large_example() {
        let (total, rendered) = solve(LARGE);
        assert_eq!(rendered.join("\n"), LARGE_SOLVED);
        assert_eq!(total, 1853455);
    }
}
