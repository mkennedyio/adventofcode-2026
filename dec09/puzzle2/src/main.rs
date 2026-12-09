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

#[derive(Clone)]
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

    fn free_cells(&self) -> usize {
        self.grid.iter().flatten().filter(|&&c| c != '#').count()
    }

    fn yes_count(&self, x: usize, y: usize) -> usize {
        (0..4).filter(|&d| self.get(x, y, d) == Edge::Yes).count()
    }

    /// Err if a closed loop shorter than the whole board exists. Ok(true) if the
    /// single loop covers every non-obstruction cell.
    fn check_loops(&self) -> Result<bool, Contradiction> {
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
                    let nx = (x as i32 + DIRS[d].0) as usize;
                    let ny = (y as i32 + DIRS[d].1) as usize;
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

    fn rendered(&self) -> Vec<String> {
        (0..self.h)
            .map(|y| (0..self.w).map(|x| self.resolved(x, y)).collect())
            .collect()
    }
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
        if next.set(x, y, d, v).is_ok() {
            if let Some(done) = search(next) {
                return Some(done);
            }
        }
    }
    None
}

fn score(b: &Board) -> u64 {
    let mut total = 0;
    for y in 0..b.h {
        for x in 0..b.w {
            total += (1 + y as u64 + x as u64 * 1000) * component(b.resolved(x, y));
        }
    }
    total
}

fn solve(text: &str) -> Option<(u64, Vec<String>)> {
    let mut b = Board::parse(text);
    b.init().ok()?;
    let done = search(b)?;
    Some((score(&done), done.rendered()))
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(&path).expect("cannot read input");
    // deep boards recurse deeply; give the search a big stack
    let handle = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || solve(&text))
        .unwrap();
    match handle.join().unwrap() {
        Some((total, _)) => println!("{total}"),
        None => println!("no single-loop solution"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn first_example() {
        let (total, r) = solve(FIRST).unwrap();
        assert_eq!(r.join("\n"), FIRST_SOLVED);
        assert_eq!(total, 662985);
    }

    #[test]
    fn large_example() {
        let (total, r) = solve(LARGE).unwrap();
        assert_eq!(r.join("\n"), LARGE_SOLVED);
        assert_eq!(total, 2663193);
    }
}
