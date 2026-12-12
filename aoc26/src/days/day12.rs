//! Day 12: recursive room tiling. Every room has an n x n layout of room letters
//! plus a final form. Expanding a room replaces each letter in its layout by that
//! room, and the last level is replaced by final forms. The task is the shortest
//! path from any open cell in the left column to any open cell in the right
//! column of the fully expanded starting room.
//!
//! The grid is never built. For each (room, level) we keep a table of shortest
//! distances between the open cells on its boundary. A level is composed from its
//! n x n children: unit-cost seams between matching boundary cells plus the
//! children's tables, then Dijkstra from each boundary cell. Boundary cells that
//! reach no other boundary cell are dropped, which keeps the tables small.
//!
//! Puzzle 2 of day 12 is not a puzzle, just a closing message.

use crate::util::{
    Result,
    grid::{self, Grid, UNREACHABLE},
};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

const INF: u64 = UNREACHABLE;
/// Room the expansion starts from.
const START_ROOM: char = 'T';
/// Substitutions applied on top of the first expansion of the starting room.
const RECURSIONS: usize = 8;

// Sides: 0 = top, 1 = bottom, 2 = left, 3 = right.
type Portal = (u8, u64); // (side, index along the side)

struct Room {
    layout: Grid,
    form: Grid,
}

fn parse_rooms(text: &str) -> Result<HashMap<char, Room>> {
    let lines: Vec<&str> = text.lines().map(|l| l.trim_end()).collect();
    let mut rooms = HashMap::new();
    let mut i = 0;
    while i < lines.len() {
        let Some(rest) = lines[i].strip_prefix("Room \"") else {
            i += 1;
            continue;
        };
        let name = rest.chars().next().ok_or("room has no name")?;
        i += 1;
        let mut grids: Vec<Grid> = Vec::new();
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
        let n = layout.len();
        if n == 0 || form.len() != n || layout.iter().chain(&form).any(|row| row.len() != n) {
            return Err(format!("room {name}: layout and form must both be {n} x {n}").into());
        }
        rooms.insert(name, Room { layout, form });
    }
    if rooms.is_empty() {
        return Err("no rooms found".into());
    }
    for (name, room) in &rooms {
        if let Some(bad) = room.layout.iter().flatten().find(|c| !rooms.contains_key(c)) {
            return Err(format!("room {name} refers to unknown room {bad}").into());
        }
    }
    Ok(rooms)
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

/// Table of a final form: BFS between its open border cells.
fn base_table(form: &Grid) -> Table {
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
        let seen = grid::bfs(form, (sc as usize, sr as usize), |c| c == '.');
        for b in 0..p {
            let (r, c) = cell_of(portals[b], n as u64);
            dist[a * p + b] = seen[r as usize][c as usize];
        }
    }
    finish(n as u64, portals, dist)
}

/// Compose a room's table from the tables of its children (one level down).
fn compose(layout: &Grid, children: &HashMap<char, Table>) -> Table {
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

    // Which child does a node belong to?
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
fn tables(rooms: &HashMap<char, Room>, levels: usize) -> HashMap<char, Table> {
    let mut cur: HashMap<char, Table> =
        rooms.iter().map(|(&c, r)| (c, base_table(&r.form))).collect();
    for _ in 0..levels {
        cur = rooms
            .iter()
            .map(|(&c, r)| (c, compose(&r.layout, &cur)))
            .collect();
    }
    cur
}

/// Fewest steps from any open cell in the left column to any open cell in the right column,
/// after expanding `start` once and then substituting `recursions` more times.
fn shortest_crossing(rooms: &HashMap<char, Room>, start: char, recursions: usize) -> Result<Option<u64>> {
    if !rooms.contains_key(&start) {
        return Err(format!("no room {start}").into());
    }
    let t = &tables(rooms, recursions + 1)[&start];
    let mut best = INF;
    for (a, pa) in t.portals.iter().enumerate() {
        for (b, pb) in t.portals.iter().enumerate() {
            if pa.0 == 2 && pb.0 == 3 {
                best = best.min(t.d(a, b));
            }
        }
    }
    Ok((best != INF).then_some(best))
}

pub fn part1(input: &str) -> Result<String> {
    let rooms = parse_rooms(input)?;
    Ok(match shortest_crossing(&rooms, START_ROOM, RECURSIONS)? {
        Some(d) => d.to_string(),
        None => "no path".to_string(),
    })
}

pub fn part2(_input: &str) -> Result<String> {
    Ok("Advent of Code 2026 is done, and it was fun!\n\
        The elves have delivered their supplies, and Santa is ready for Christmas."
        .to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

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

    /// Literally expand the room into a grid.
    fn expand(rooms: &HashMap<char, Room>, c: char, depth: usize) -> Grid {
        if depth == 0 {
            return rooms[&c].form.clone();
        }
        let layout = &rooms[&c].layout;
        let n = layout.len();
        let subs: Vec<Vec<Grid>> = layout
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

    /// BFS over a literal grid from the left column to the right column.
    fn brute(g: &Grid) -> Option<u64> {
        let n = g.len();
        let mut dist = vec![vec![INF; n]; n];
        let mut q = VecDeque::new();
        for r in 0..n {
            if g[r][0] == '.' {
                dist[r][0] = 0;
                q.push_back((0, r));
            }
        }
        while let Some((x, y)) = q.pop_front() {
            if x == n - 1 {
                return Some(dist[y][x]);
            }
            for (nx, ny) in grid::neighbors((x, y), n, n) {
                if g[ny][nx] == '.' && dist[ny][nx] == INF {
                    dist[ny][nx] = dist[y][x] + 1;
                    q.push_back((nx, ny));
                }
            }
        }
        None
    }

    #[test]
    fn example_no_recursion_is_40() {
        let rooms = parse_rooms(EXAMPLE).unwrap();
        assert_eq!(shortest_crossing(&rooms, 'T', 0).unwrap(), Some(40));
        assert_eq!(brute(&expand(&rooms, 'T', 1)), Some(40));
    }

    #[test]
    fn matches_brute_force_on_small_levels() {
        let rooms = parse_rooms(EXAMPLE).unwrap();
        for (rec, depth) in [(1usize, 2usize), (2, 3)] {
            for c in ['T', 't', '9', '2'] {
                assert_eq!(
                    shortest_crossing(&rooms, c, rec).unwrap(),
                    brute(&expand(&rooms, c, depth)),
                    "room {c}, {rec} recursions"
                );
            }
        }
    }

    #[test]
    fn example_eight_recursions() {
        let rooms = parse_rooms(EXAMPLE).unwrap();
        assert_eq!(shortest_crossing(&rooms, 'T', 8).unwrap(), Some(19472200));
    }

    #[test]
    fn rejects_unknown_rooms() {
        assert!(parse_rooms("").is_err());
        let rooms = parse_rooms(EXAMPLE).unwrap();
        assert!(shortest_crossing(&rooms, 'Z', 0).is_err());
    }

    #[test]
    fn closing_message() {
        assert!(part2("").unwrap().contains("Santa"));
    }
}
