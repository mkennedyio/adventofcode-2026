use std::collections::HashMap;
use std::collections::VecDeque;
use std::env;
use std::fs;
use std::hash::{BuildHasherDefault, Hasher};

type Grid = Vec<Vec<char>>;

const MAXR: usize = 16;
const MOVES: [(i32, i32, char); 4] = [(0, 1, 'D'), (1, 0, 'R'), (0, -1, 'U'), (-1, 0, 'L')];

fn parse(text: &str) -> Vec<Grid> {
    text.replace("\r\n", "\n")
        .split("\n\n")
        .map(|block| {
            block
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(|l| l.chars().collect::<Vec<_>>())
                .collect::<Grid>()
        })
        .filter(|g| !g.is_empty())
        .collect()
}

fn robots(grid: &Grid) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for x in 0..grid[0].len() {
        for (y, row) in grid.iter().enumerate() {
            if row[x] == '@' {
                found.push((x, y));
            }
        }
    }
    found
}

/// A robot's region, re-indexed to small local cell numbers, with its move table and
/// the distance from every cell to the nearest shelter.
struct Region {
    start: u16,
    /// next[cell][dir] = cell after trying to move (stays put if blocked)
    next: Vec<[u16; 4]>,
    dist: Vec<u16>,
}

fn build_region(grid: &Grid, start: (usize, usize)) -> Region {
    let (h, w) = (grid.len(), grid[0].len());
    let mut id = vec![vec![u16::MAX; w]; h];
    let mut cells = vec![start];
    id[start.1][start.0] = 0;
    let mut i = 0;
    while i < cells.len() {
        let (x, y) = cells[i];
        i += 1;
        for (dx, dy, _) in MOVES {
            let (nx, ny) = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
            if grid[ny][nx] != '#' && id[ny][nx] == u16::MAX {
                id[ny][nx] = cells.len() as u16;
                cells.push((nx, ny));
            }
        }
    }
    let next: Vec<[u16; 4]> = cells
        .iter()
        .map(|&(x, y)| {
            let mut n = [0u16; 4];
            for (d, (dx, dy, _)) in MOVES.iter().enumerate() {
                let (nx, ny) = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                n[d] = if grid[ny][nx] == '#' { id[y][x] } else { id[ny][nx] };
            }
            n
        })
        .collect();
    let is_shelter: Vec<bool> = cells.iter().map(|&(x, y)| grid[y][x] == 'S').collect();
    // Reverse BFS from the shelters over the (symmetric) move graph.
    let mut dist = vec![u16::MAX; cells.len()];
    let mut q = VecDeque::new();
    for (c, &s) in is_shelter.iter().enumerate() {
        if s {
            dist[c] = 0;
            q.push_back(c);
        }
    }
    while let Some(c) = q.pop_front() {
        for &n in &next[c] {
            if dist[n as usize] == u16::MAX {
                dist[n as usize] = dist[c] + 1;
                q.push_back(n as usize);
            }
        }
    }
    Region { start: 0, next, dist }
}

#[derive(Default)]
struct FxHasher(u64);
impl Hasher for FxHasher {
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut v = 0u64;
            for (i, b) in chunk.iter().enumerate() {
                v |= (*b as u64) << (8 * i);
            }
            self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

type State = [u16; MAXR];

/// A* over joint robot positions. Heuristic: the largest single-robot distance to a
/// shelter (admissible and consistent with unit-cost moves). Returns the instruction string.
fn broadcast(grid: &Grid) -> Option<String> {
    let regions: Vec<Region> = robots(grid).into_iter().map(|r| build_region(grid, r)).collect();
    let n = regions.len();
    assert!(n <= MAXR);
    let h = |s: &State| (0..n).map(|i| regions[i].dist[s[i] as usize]).max().unwrap_or(0) as usize;

    let mut start: State = [0; MAXR];
    for (i, r) in regions.iter().enumerate() {
        start[i] = r.start;
    }
    // arena of (state, parent index, move, g)
    let mut arena: Vec<(State, u32, u8, u32)> = vec![(start, u32::MAX, 0, 0)];
    let mut best: HashMap<State, u32, BuildHasherDefault<FxHasher>> = HashMap::default();
    best.insert(start, 0);
    let mut buckets: Vec<Vec<u32>> = vec![vec![0]];
    let mut f = 0;
    while f < buckets.len() {
        while let Some(idx) = buckets[f].pop() {
            let (s, _, _, g) = arena[idx as usize];
            if best[&s] < g {
                continue; // a cheaper route to this state was found later
            }
            if h(&s) == 0 {
                let mut path = Vec::new();
                let mut cur = idx;
                while arena[cur as usize].1 != u32::MAX {
                    path.push(MOVES[arena[cur as usize].2 as usize].2);
                    cur = arena[cur as usize].1;
                }
                return Some(path.iter().rev().collect());
            }
            for d in 0..4 {
                let mut t = s;
                for i in 0..n {
                    t[i] = regions[i].next[s[i] as usize][d];
                }
                let ng = g + 1;
                if best.get(&t).is_some_and(|&b| b <= ng) {
                    continue;
                }
                best.insert(t, ng);
                let nf = ng as usize + h(&t);
                if nf >= buckets.len() {
                    buckets.resize(nf + 1, Vec::new());
                }
                arena.push((t, idx, d as u8, ng));
                buckets[nf].push(arena.len() as u32 - 1);
            }
        }
        f += 1;
    }
    None
}

fn solve(text: &str) -> (Vec<usize>, u64) {
    let steps: Vec<usize> = parse(text)
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let p = broadcast(g).expect("no solution");
            eprintln!("grid {i}: {} instructions", p.len());
            p.len()
        })
        .collect();
    let product = steps.iter().map(|&s| s as u64).product();
    (steps, product)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(&path).expect("cannot read input");
    let (_, product) = solve(&text);
    println!("{product}");
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
";

    /// Replay a broadcast string and check every robot ends on a shelter.
    fn all_sheltered(grid: &Grid, moves: &str) -> bool {
        robots(grid).into_iter().all(|(mut x, mut y)| {
            for c in moves.chars() {
                let (dx, dy, _) = MOVES.iter().find(|m| m.2 == c).unwrap();
                let (nx, ny) = ((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                if grid[ny][nx] != '#' {
                    (x, y) = (nx, ny);
                }
            }
            grid[y][x] == 'S'
        })
    }

    #[test]
    fn example_is_21() {
        let g = &parse(EXAMPLE)[0];
        let p = broadcast(g).unwrap();
        assert_eq!(p.len(), 21);
        assert!(all_sheltered(g, &p));
    }

    #[test]
    fn given_answer_replays() {
        let g = &parse(EXAMPLE)[0];
        assert!(all_sheltered(g, "RRRRDLLLLDDDDRRUURRDD"));
    }
}
