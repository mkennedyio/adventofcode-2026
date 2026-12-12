//! Day 10: robots in mazes. Several grids; each robot `@` must reach a shelter `S`.
//! Puzzle 1 gives each robot its own route (one BFS per robot). Puzzle 2
//! broadcasts one instruction string to every robot at once, so the state is the
//! tuple of robot positions and the search is A* over joint states.

use crate::util::{
    Result,
    grid::{self, Grid},
    hash::FxMap,
};
use std::collections::{HashMap, VecDeque};

const MAX_ROBOTS: usize = 16;
/// Moves as (dx, dy, letter).
const MOVES: [(i32, i32, char); 4] = [(0, 1, 'D'), (1, 0, 'R'), (0, -1, 'U'), (-1, 0, 'L')];

/// Robots in left-to-right order (ties broken top to bottom).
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

fn product(counts: &[usize]) -> Result<u64> {
    counts
        .iter()
        .try_fold(1u64, |acc, &s| acc.checked_mul(s as u64))
        .ok_or_else(|| "product overflowed u64".into())
}

// ---------------------------------------------------------------------------
// Puzzle 1: one BFS per robot.
// ---------------------------------------------------------------------------

/// BFS from `start` to the nearest shelter. Returns the move string.
fn shortest(grid: &Grid, start: (usize, usize)) -> Option<String> {
    let (h, w) = (grid.len(), grid[0].len());
    // parent[y][x] = (previous position, move letter)
    let mut parent: Vec<Vec<Option<((usize, usize), char)>>> = vec![vec![None; w]; h];
    let mut seen = vec![vec![false; w]; h];
    let mut queue = VecDeque::new();
    seen[start.1][start.0] = true;
    queue.push_back(start);
    while let Some((x, y)) = queue.pop_front() {
        if grid[y][x] == 'S' {
            let mut path = Vec::new();
            let mut cur = (x, y);
            while let Some((prev, m)) = parent[cur.1][cur.0] {
                path.push(m);
                cur = prev;
            }
            return Some(path.iter().rev().collect());
        }
        for (dx, dy, m) in MOVES {
            let Some((nx, ny)) = grid::step((x, y), (dx, dy), w, h) else {
                continue;
            };
            if grid[ny][nx] == '#' || seen[ny][nx] {
                continue;
            }
            seen[ny][nx] = true;
            parent[ny][nx] = Some(((x, y), m));
            queue.push_back((nx, ny));
        }
    }
    None
}

/// Counts (shelters, robots) reachable from `start`, itself included. Used to
/// check the assumption that every robot lives in its own walled-off region.
fn region_contents(grid: &Grid, start: (usize, usize)) -> (usize, usize) {
    let (h, w) = (grid.len(), grid[0].len());
    let mut seen = vec![vec![false; w]; h];
    let mut stack = vec![start];
    seen[start.1][start.0] = true;
    let (mut shelters, mut bots) = (0, 0);
    while let Some((x, y)) = stack.pop() {
        match grid[y][x] {
            'S' => shelters += 1,
            '@' => bots += 1,
            _ => {}
        }
        for (nx, ny) in grid::neighbors((x, y), w, h) {
            if grid[ny][nx] != '#' && !seen[ny][nx] {
                seen[ny][nx] = true;
                stack.push((nx, ny));
            }
        }
    }
    (shelters, bots)
}

/// Move strings for each robot in the grid, left to right.
fn paths(grid: &Grid) -> Result<Vec<String>> {
    robots(grid)
        .into_iter()
        .map(|r| shortest(grid, r).ok_or_else(|| "robot cannot reach a shelter".into()))
        .collect()
}

/// Per-grid total steps, and their product.
fn solve_separately(text: &str) -> Result<(Vec<usize>, u64)> {
    let grids = grid::parse_blocks(text);
    for (i, g) in grids.iter().enumerate() {
        for r in robots(g) {
            let (s, b) = region_contents(g, r);
            if s != 1 || b != 1 {
                eprintln!("warning: grid {i} robot {r:?} region has {s} shelters, {b} robots");
            }
        }
    }
    let sums = grids
        .iter()
        .map(|g| Ok(paths(g)?.iter().map(String::len).sum()))
        .collect::<Result<Vec<usize>>>()?;
    let total = product(&sums)?;
    Ok((sums, total))
}

// ---------------------------------------------------------------------------
// Puzzle 2: A* over the joint positions of all robots.
// ---------------------------------------------------------------------------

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
    let open = |from: (usize, usize), (dx, dy, _): (i32, i32, char)| {
        grid::step(from, (dx, dy), w, h).filter(|&(x, y)| grid[y][x] != '#')
    };
    let mut id = vec![vec![u16::MAX; w]; h];
    let mut cells = vec![start];
    id[start.1][start.0] = 0;
    let mut i = 0;
    while i < cells.len() {
        let from = cells[i];
        i += 1;
        for m in MOVES {
            if let Some((nx, ny)) = open(from, m)
                && id[ny][nx] == u16::MAX
            {
                id[ny][nx] = cells.len() as u16;
                cells.push((nx, ny));
            }
        }
    }
    let next: Vec<[u16; 4]> = cells
        .iter()
        .map(|&(x, y)| {
            let mut n = [0u16; 4];
            for (d, m) in MOVES.iter().enumerate() {
                n[d] = match open((x, y), *m) {
                    Some((nx, ny)) => id[ny][nx],
                    None => id[y][x],
                };
            }
            n
        })
        .collect();
    // Reverse BFS from the shelters over the (symmetric) move graph.
    let mut dist = vec![u16::MAX; cells.len()];
    let mut q = VecDeque::new();
    for (c, &(x, y)) in cells.iter().enumerate() {
        if grid[y][x] == 'S' {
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

type State = [u16; MAX_ROBOTS];

/// A* over joint robot positions. Heuristic: the largest single-robot distance to a
/// shelter (admissible and consistent with unit-cost moves). Returns the instruction string.
fn broadcast(grid: &Grid) -> Result<Option<String>> {
    let regions: Vec<Region> = robots(grid).into_iter().map(|r| build_region(grid, r)).collect();
    let n = regions.len();
    if n > MAX_ROBOTS {
        return Err(format!("{n} robots in one grid; at most {MAX_ROBOTS} supported").into());
    }
    let h = |s: &State| (0..n).map(|i| regions[i].dist[s[i] as usize]).max().unwrap_or(0) as usize;

    let mut start: State = [0; MAX_ROBOTS];
    for (i, r) in regions.iter().enumerate() {
        start[i] = r.start;
    }
    // arena of (state, parent index, move, g)
    let mut arena: Vec<(State, u32, u8, u32)> = vec![(start, u32::MAX, 0, 0)];
    let mut best: FxMap<State, u32> = HashMap::default();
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
                return Ok(Some(path.iter().rev().collect()));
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
    Ok(None)
}

/// Per-grid instruction counts, and their product.
fn solve_broadcast(text: &str) -> Result<(Vec<usize>, u64)> {
    let steps = grid::parse_blocks(text)
        .iter()
        .map(|g| Ok(broadcast(g)?.ok_or("no solution")?.len()))
        .collect::<Result<Vec<usize>>>()?;
    let total = product(&steps)?;
    Ok((steps, total))
}

pub fn part1(input: &str) -> Result<String> {
    Ok(solve_separately(input)?.1.to_string())
}

pub fn part2(input: &str) -> Result<String> {
    Ok(solve_broadcast(input)?.1.to_string())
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

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn grid_one_paths() {
        let grids = grid::parse_blocks(EXAMPLE);
        assert_eq!(grids.len(), 3);
        // The sample gives one optimal string per robot; check lengths, then that the
        // strings really walk from the robot to a shelter.
        let p = paths(&grids[0]).unwrap();
        assert_eq!(p.iter().map(String::len).collect::<Vec<_>>(), vec![8, 8, 12]);
        assert_eq!(p[0], "DDDDRRRR");
        assert_eq!(p[1], "RRRRDDDD");
    }

    #[test]
    fn puzzle1_example_totals() {
        let (sums, product) = solve_separately(EXAMPLE).unwrap();
        assert_eq!(sums, vec![28, 36, 48]);
        assert_eq!(product, 48384);
    }

    #[test]
    fn paths_end_on_shelters() {
        for g in grid::parse_blocks(EXAMPLE) {
            for (r, p) in robots(&g).into_iter().zip(paths(&g).unwrap()) {
                let (mut x, mut y) = (r.0 as i32, r.1 as i32);
                for c in p.chars() {
                    let (dx, dy, _) = MOVES.iter().find(|m| m.2 == c).unwrap();
                    x += dx;
                    y += dy;
                    assert_ne!(g[y as usize][x as usize], '#');
                }
                assert_eq!(g[y as usize][x as usize], 'S');
            }
        }
    }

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
    fn puzzle2_example_is_21() {
        let g = &grid::parse_blocks(EXAMPLE)[0];
        let p = broadcast(g).unwrap().unwrap();
        assert_eq!(p.len(), 21);
        assert!(all_sheltered(g, &p));
    }

    #[test]
    fn given_answer_replays() {
        let g = &grid::parse_blocks(EXAMPLE)[0];
        assert!(all_sheltered(g, "RRRRDLLLLDDDDRRUURRDD"));
    }
}
