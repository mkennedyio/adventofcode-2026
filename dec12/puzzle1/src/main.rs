use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::env;
use std::fs;

const INF: u64 = u64::MAX;

// Sides: 0 = top, 1 = bottom, 2 = left, 3 = right.
type Portal = (u8, u64); // (side, index along the side)

struct Room {
    layout: Vec<Vec<char>>,
    form: Vec<Vec<char>>,
}

fn parse(text: &str) -> HashMap<char, Room> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim_end()).collect();
    let mut rooms = HashMap::new();
    let mut i = 0;
    while i < lines.len() {
        if let Some(rest) = lines[i].strip_prefix("Room \"") {
            let name = rest.chars().next().unwrap();
            i += 1;
            let mut grids: Vec<Vec<Vec<char>>> = Vec::new();
            for _ in 0..2 {
                while i < lines.len() && lines[i].is_empty() {
                    i += 1;
                }
                let mut g = Vec::new();
                while i < lines.len() && !lines[i].is_empty() {
                    g.push(lines[i].chars().collect());
                    i += 1;
                }
                grids.push(g);
            }
            let form = grids.pop().unwrap();
            let layout = grids.pop().unwrap();
            rooms.insert(name, Room { layout, form });
        } else {
            i += 1;
        }
    }
    rooms
}

/// Boundary distance table for one room expanded to some depth.
struct Table {
    width: u64,
    portals: Vec<Portal>,
    index: HashMap<Portal, usize>,
    dist: Vec<u64>, // portals.len()^2
}

impl Table {
    fn d(&self, a: usize, b: usize) -> u64 {
        self.dist[a * self.portals.len() + b]
    }
}

fn cell_of(p: Portal, w: u64) -> (u64, u64) {
    match p.0 {
        0 => (0, p.1),
        1 => (w - 1, p.1),
        2 => (p.1, 0),
        _ => (p.1, w - 1),
    }
}

/// Drop portals that reach no other cell of the boundary, then pack the table.
fn finish(width: u64, portals: Vec<Portal>, dist: Vec<u64>) -> Table {
    let n = portals.len();
    let keep: Vec<usize> = (0..n)
        .filter(|&a| {
            (0..n).any(|b| {
                dist[a * n + b] != INF && cell_of(portals[a], width) != cell_of(portals[b], width)
            })
        })
        .collect();
    let m = keep.len();
    let mut nd = vec![INF; m * m];
    for (x, &a) in keep.iter().enumerate() {
        for (y, &b) in keep.iter().enumerate() {
            nd[x * m + y] = dist[a * n + b];
        }
    }
    let portals: Vec<Portal> = keep.iter().map(|&a| portals[a]).collect();
    let index = portals.iter().enumerate().map(|(i, &p)| (p, i)).collect();
    Table { width, portals, index, dist: nd }
}

fn base_table(form: &[Vec<char>]) -> Table {
    let n = form.len();
    let mut portals: Vec<Portal> = Vec::new();
    for k in 0..n {
        if form[0][k] == '.' {
            portals.push((0, k as u64));
        }
        if form[n - 1][k] == '.' {
            portals.push((1, k as u64));
        }
        if form[k][0] == '.' {
            portals.push((2, k as u64));
        }
        if form[k][n - 1] == '.' {
            portals.push((3, k as u64));
        }
    }
    let p = portals.len();
    let mut dist = vec![INF; p * p];
    for a in 0..p {
        let (sr, sc) = cell_of(portals[a], n as u64);
        let mut seen = vec![vec![INF; n]; n];
        seen[sr as usize][sc as usize] = 0;
        let mut q = VecDeque::from([(sr as usize, sc as usize)]);
        while let Some((r, c)) = q.pop_front() {
            let d = seen[r][c];
            for (dr, dc) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)] {
                let (nr, nc) = (r as i32 + dr, c as i32 + dc);
                if nr < 0 || nc < 0 || nr >= n as i32 || nc >= n as i32 {
                    continue;
                }
                let (nr, nc) = (nr as usize, nc as usize);
                if form[nr][nc] == '.' && seen[nr][nc] == INF {
                    seen[nr][nc] = d + 1;
                    q.push_back((nr, nc));
                }
            }
        }
        for b in 0..p {
            let (r, c) = cell_of(portals[b], n as u64);
            dist[a * p + b] = seen[r as usize][c as usize];
        }
    }
    finish(n as u64, portals, dist)
}

/// Compose a room's table from the tables of its children (one level down).
fn compose(layout: &[Vec<char>], children: &HashMap<char, Table>) -> Table {
    let n = layout.len();
    let cw = children[&layout[0][0]].width;
    let width = cw * n as u64;

    // Node numbering: child (i, j) portal p -> offset[i*n+j] + p.
    let mut offset = vec![0usize; n * n + 1];
    for i in 0..n {
        for j in 0..n {
            let t = &children[&layout[i][j]];
            offset[i * n + j + 1] = offset[i * n + j] + t.portals.len();
        }
    }
    let total = offset[n * n];

    // Seam neighbour of each node (weight 1), and the parent boundary portal if any.
    let mut seam = vec![usize::MAX; total];
    let mut boundary: Vec<(usize, Portal)> = Vec::new();
    for i in 0..n {
        for j in 0..n {
            let t = &children[&layout[i][j]];
            for (p, &(side, idx)) in t.portals.iter().enumerate() {
                let me = offset[i * n + j] + p;
                let (ni, nj, other_side, pidx) = match side {
                    0 => (i as i64 - 1, j as i64, 1u8, j as u64 * cw + idx),
                    1 => (i as i64 + 1, j as i64, 0u8, j as u64 * cw + idx),
                    2 => (i as i64, j as i64 - 1, 3u8, i as u64 * cw + idx),
                    _ => (i as i64, j as i64 + 1, 2u8, i as u64 * cw + idx),
                };
                if ni < 0 || nj < 0 || ni >= n as i64 || nj >= n as i64 {
                    boundary.push((me, (side, pidx)));
                } else {
                    let (ni, nj) = (ni as usize, nj as usize);
                    let nt = &children[&layout[ni][nj]];
                    if let Some(&q) = nt.index.get(&(other_side, idx)) {
                        seam[me] = offset[ni * n + nj] + q;
                    }
                }
            }
        }
    }

    // Which child does a node belong to, and its local portal number.
    let mut owner = vec![0usize; total];
    for c in 0..n * n {
        for x in offset[c]..offset[c + 1] {
            owner[x] = c;
        }
    }

    let b = boundary.len();
    let mut dist = vec![INF; b * b];
    let mut best = vec![INF; total];
    for (si, &(src, _)) in boundary.iter().enumerate() {
        best.iter_mut().for_each(|x| *x = INF);
        best[src] = 0;
        let mut heap = BinaryHeap::from([Reverse((0u64, src))]);
        while let Some(Reverse((d, u))) = heap.pop() {
            if d > best[u] {
                continue;
            }
            if seam[u] != usize::MAX {
                let v = seam[u];
                if d + 1 < best[v] {
                    best[v] = d + 1;
                    heap.push(Reverse((d + 1, v)));
                }
            }
            let c = owner[u];
            let t = &children[&layout[c / n][c % n]];
            let pu = u - offset[c];
            for q in 0..t.portals.len() {
                let w = t.d(pu, q);
                if w != INF && q != pu {
                    let v = offset[c] + q;
                    if d + w < best[v] {
                        best[v] = d + w;
                        heap.push(Reverse((d + w, v)));
                    }
                }
            }
        }
        for (ti, &(dst, _)) in boundary.iter().enumerate() {
            dist[si * b + ti] = best[dst];
        }
    }
    let portals: Vec<Portal> = boundary.iter().map(|&(_, p)| p).collect();
    finish(width, portals, dist)
}

/// Tables for every room letter after `levels` substitutions (levels = 0: the bare forms).
fn tables(rooms: &HashMap<char, Room>, levels: usize, verbose: bool) -> HashMap<char, Table> {
    let mut cur: HashMap<char, Table> = rooms.iter().map(|(&c, r)| (c, base_table(&r.form))).collect();
    for lvl in 1..=levels {
        let next: HashMap<char, Table> = rooms
            .iter()
            .map(|(&c, r)| (c, compose(&r.layout, &cur)))
            .collect();
        if verbose {
            let mx = next.values().map(|t| t.portals.len()).max().unwrap();
            eprintln!("level {lvl}: max portals {mx}");
        }
        cur = next;
    }
    cur
}

/// Fewest steps from any open cell in the left column to any open cell in the right column.
fn solve(rooms: &HashMap<char, Room>, start: char, recursions: usize, verbose: bool) -> Option<u64> {
    let t = &tables(rooms, recursions + 1, verbose)[&start];
    let mut best = INF;
    for (a, pa) in t.portals.iter().enumerate() {
        for (b, pb) in t.portals.iter().enumerate() {
            if pa.0 == 2 && pb.0 == 3 {
                best = best.min(t.d(a, b));
            }
        }
    }
    (best != INF).then_some(best)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".to_string());
    let start = env::args().nth(2).and_then(|s| s.chars().next()).unwrap_or('T');
    let recursions: usize = env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(8);
    let text = fs::read_to_string(&path).expect("cannot read input");
    let rooms = parse(&text);
    match solve(&rooms, start, recursions, true) {
        Some(d) => println!("{d}"),
        None => println!("no path"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    /// Literally expand the room into a grid and BFS it.
    fn expand(rooms: &HashMap<char, Room>, c: char, depth: usize) -> Vec<Vec<char>> {
        if depth == 0 {
            return rooms[&c].form.clone();
        }
        let layout = &rooms[&c].layout;
        let n = layout.len();
        let subs: Vec<Vec<Vec<Vec<char>>>> = layout
            .iter()
            .map(|row| row.iter().map(|&k| expand(rooms, k, depth - 1)).collect())
            .collect();
        let w = subs[0][0].len();
        let mut g = vec![vec!['#'; w * n]; w * n];
        for i in 0..n {
            for j in 0..n {
                for r in 0..w {
                    for k in 0..w {
                        g[i * w + r][j * w + k] = subs[i][j][r][k];
                    }
                }
            }
        }
        g
    }

    fn brute(g: &[Vec<char>]) -> Option<u64> {
        let n = g.len();
        let mut dist = vec![vec![INF; n]; n];
        let mut q = VecDeque::new();
        for r in 0..n {
            if g[r][0] == '.' {
                dist[r][0] = 0;
                q.push_back((r, 0));
            }
        }
        while let Some((r, c)) = q.pop_front() {
            if c == n - 1 {
                return Some(dist[r][c]);
            }
            for (dr, dc) in [(0i32, 1i32), (1, 0), (0, -1), (-1, 0)] {
                let (nr, nc) = (r as i32 + dr, c as i32 + dc);
                if nr < 0 || nc < 0 || nr >= n as i32 || nc >= n as i32 {
                    continue;
                }
                let (nr, nc) = (nr as usize, nc as usize);
                if g[nr][nc] == '.' && dist[nr][nc] == INF {
                    dist[nr][nc] = dist[r][c] + 1;
                    q.push_back((nr, nc));
                }
            }
        }
        None
    }

    #[test]
    fn example_no_recursion_is_40() {
        let rooms = parse(EXAMPLE);
        assert_eq!(solve(&rooms, 'T', 0, false), Some(40));
        assert_eq!(brute(&expand(&rooms, 'T', 1)), Some(40));
    }

    #[test]
    fn matches_brute_force_on_small_levels() {
        let rooms = parse(EXAMPLE);
        for (rec, depth) in [(1usize, 2usize), (2, 3)] {
            for c in ['T', 't', '9', '2'] {
                assert_eq!(
                    solve(&rooms, c, rec, false),
                    brute(&expand(&rooms, c, depth)),
                    "room {c}, {rec} recursions"
                );
            }
        }
    }

    /// Skipped when the gitignored input.txt is absent (fresh clone).
    #[test]
    fn real_input_matches_brute_force_on_small_levels() {
        let Ok(text) = fs::read_to_string("input.txt") else { return };
        let rooms = parse(&text);
        for (rec, depth) in [(0usize, 1usize), (1, 2)] {
            assert_eq!(
                solve(&rooms, 'T', rec, false),
                brute(&expand(&rooms, 'T', depth)),
                "{rec} recursions"
            );
        }
    }

    #[test]
    fn example_eight_recursions() {
        let rooms = parse(EXAMPLE);
        assert_eq!(solve(&rooms, 'T', 8, false), Some(19472200));
    }
}
