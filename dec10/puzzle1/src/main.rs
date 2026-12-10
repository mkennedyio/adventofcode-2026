use std::collections::VecDeque;
use std::env;
use std::fs;

type Grid = Vec<Vec<char>>;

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

const MOVES: [(i32, i32, char); 4] = [(0, 1, 'D'), (1, 0, 'R'), (0, -1, 'U'), (-1, 0, 'L')];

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
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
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
        for (dx, dy, _) in MOVES {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if grid[ny][nx] != '#' && !seen[ny][nx] {
                seen[ny][nx] = true;
                stack.push((nx, ny));
            }
        }
    }
    (shelters, bots)
}

/// Move strings for each robot in the grid, left to right.
fn paths(grid: &Grid) -> Vec<String> {
    robots(grid)
        .into_iter()
        .map(|r| shortest(grid, r).expect("robot cannot reach a shelter"))
        .collect()
}

fn grid_steps(grid: &Grid) -> usize {
    paths(grid).iter().map(String::len).sum()
}

fn solve(text: &str) -> (Vec<usize>, u64) {
    let grids = parse(text);
    for (i, g) in grids.iter().enumerate() {
        for r in robots(g) {
            let (s, b) = region_contents(g, r);
            if s != 1 || b != 1 {
                eprintln!("warning: grid {i} robot {r:?} region has {s} shelters, {b} robots");
            }
        }
    }
    let sums: Vec<usize> = grids.iter().map(grid_steps).collect();
    let product = sums.iter().map(|&s| s as u64).product();
    (sums, product)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let text = fs::read_to_string(&path).expect("cannot read input");
    let (sums, product) = solve(&text);
    eprintln!("{} grids", sums.len());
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
        let grids = parse(EXAMPLE);
        assert_eq!(grids.len(), 3);
        // The sample gives one optimal string per robot; check lengths, then that the
        // strings really walk from the robot to a shelter.
        let p = paths(&grids[0]);
        assert_eq!(p.iter().map(String::len).collect::<Vec<_>>(), vec![8, 8, 12]);
        assert_eq!(p[0], "DDDDRRRR");
        assert_eq!(p[1], "RRRRDDDD");
    }

    #[test]
    fn example_totals() {
        let (sums, product) = solve(EXAMPLE);
        assert_eq!(sums, vec![28, 36, 48]);
        assert_eq!(product, 48384);
    }

    #[test]
    fn paths_end_on_shelters() {
        for g in parse(EXAMPLE) {
            for (r, p) in robots(&g).into_iter().zip(paths(&g)) {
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
}
