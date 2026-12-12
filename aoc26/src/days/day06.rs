//! Day 6: lights wired as an undirected graph that is secretly a square grid.
//! Corners have exactly two neighbours; BFS distances from the corners recover
//! the geometry. Puzzle 1 finds the centre light, puzzle 2 places a light on
//! the plane given three known positions.

use crate::util::{Result, parse};
use std::collections::{HashMap, VecDeque};

/// Light whose position puzzle 2 asks for.
const TARGET: u32 = 2026;
/// Lights whose positions the puzzle states.
const KNOWN: [(u32, (i64, i64)); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

/// Undirected graph over arbitrary node labels.
struct Graph {
    labels: Vec<u32>,
    adj: Vec<Vec<usize>>,
}

fn parse_graph(text: &str) -> Result<Graph> {
    let mut index: HashMap<u32, usize> = HashMap::new();
    let mut labels = Vec::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();
    let mut id = |label: u32, adj: &mut Vec<Vec<usize>>| {
        *index.entry(label).or_insert_with(|| {
            labels.push(label);
            adj.push(Vec::new());
            labels.len() - 1
        })
    };

    for line in parse::lines(text) {
        let (node, rest) = line
            .split_once('-')
            .ok_or_else(|| format!("bad line [{line}]"))?;
        let a = id(node.trim().parse()?, &mut adj);
        for part in rest.split(',') {
            let b = id(part.trim().parse()?, &mut adj);
            // Edges may be listed from either end, so de-duplicate.
            if !adj[a].contains(&b) {
                adj[a].push(b);
                adj[b].push(a);
            }
        }
    }
    Ok(Graph { labels, adj })
}

fn bfs(graph: &Graph, start: usize) -> Vec<usize> {
    let mut dist = vec![usize::MAX; graph.adj.len()];
    let mut queue = VecDeque::from([start]);
    dist[start] = 0;
    while let Some(n) = queue.pop_front() {
        for &m in &graph.adj[n] {
            if dist[m] == usize::MAX {
                dist[m] = dist[n] + 1;
                queue.push_back(m);
            }
        }
    }
    dist
}

/// Side length of the square grid, and its four corner nodes.
fn square_and_corners(graph: &Graph) -> Result<(usize, Vec<usize>)> {
    let count = graph.adj.len();
    let side = (count as f64).sqrt().round() as usize;
    if side * side != count {
        return Err(format!("{count} nodes is not a square").into());
    }
    let corners: Vec<usize> = (0..count).filter(|&n| graph.adj[n].len() == 2).collect();
    if corners.len() != 4 {
        return Err(format!("expected 4 corners, found {}", corners.len()).into());
    }
    Ok((side, corners))
}

/// The label of the node equidistant from all four corners of a square grid.
fn center(graph: &Graph) -> Result<u32> {
    let (side, corners) = square_and_corners(graph)?;
    if side % 2 == 0 {
        return Err(format!("{} nodes is not an odd-sided square", graph.adj.len()).into());
    }
    let dists: Vec<Vec<usize>> = corners.iter().map(|&c| bfs(graph, c)).collect();
    let target = side - 1;
    let mut middles = (0..graph.adj.len()).filter(|&n| dists.iter().all(|d| d[n] == target));
    match (middles.next(), middles.next()) {
        (Some(n), None) => Ok(graph.labels[n]),
        _ => Err("no unique center".into()),
    }
}

/// Grid (x, y) for every node label, in an arbitrary orientation with
/// the origin at one corner. Returns the side length too.
fn layout(graph: &Graph) -> Result<(usize, HashMap<u32, (usize, usize)>)> {
    let (side, corners) = square_and_corners(graph)?;

    // Corner a is the origin; b is an adjacent corner (not the opposite one).
    let a = corners[0];
    let da = bfs(graph, a);
    let b = *corners[1..]
        .iter()
        .find(|&&c| da[c] == side - 1)
        .ok_or("no adjacent corner")?;
    let db = bfs(graph, b);

    // With a=(0,0), b=(side-1,0): da = x+y, db = (side-1-x)+y.
    let k = side - 1;
    let coords = (0..graph.adj.len())
        .map(|n| {
            let x = (da[n] + k - db[n]) / 2;
            let y = (da[n] + db[n] - k) / 2;
            (graph.labels[n], (x, y))
        })
        .collect();
    Ok((side, coords))
}

/// Apply one of the 8 symmetries of the square (swap, flip x, flip y).
fn orient(p: (usize, usize), side: usize, t: u8) -> (usize, usize) {
    let (mut x, mut y) = if t & 1 != 0 { (p.1, p.0) } else { p };
    if t & 2 != 0 {
        x = side - 1 - x;
    }
    if t & 4 != 0 {
        y = side - 1 - y;
    }
    (x, y)
}

/// Find the orientation plus translation that places every known light, then
/// return where the target light lands.
fn locate(graph: &Graph, known: &[(u32, (i64, i64))], target: u32) -> Result<(i64, i64)> {
    let (side, coords) = layout(graph)?;
    let place = |id: u32, t: u8| {
        let (x, y) = orient(coords[&id], side, t);
        (x as i64, y as i64)
    };
    let fits: Vec<(u8, (i64, i64))> = (0..8)
        .filter_map(|t| {
            let (id, p) = known[0];
            let (x, y) = place(id, t);
            let shift = (p.0 - x, p.1 - y);
            known
                .iter()
                .all(|&(id, p)| {
                    let (x, y) = place(id, t);
                    (x + shift.0, y + shift.1) == p
                })
                .then_some((t, shift))
        })
        .collect();
    match fits.as_slice() {
        [(t, shift)] => {
            let (x, y) = place(target, *t);
            Ok((x + shift.0, y + shift.1))
        }
        _ => Err(format!("{} orientations fit (side {side})", fits.len()).into()),
    }
}

pub fn part1(input: &str) -> Result<String> {
    Ok(format!("center: {}", center(&parse_graph(input)?)?))
}

pub fn part2(input: &str) -> Result<String> {
    let (x, y) = locate(&parse_graph(input)?, &KNOWN, TARGET)?;
    Ok(format!("light {TARGET}: {x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn example_center() {
        assert_eq!(center(&parse_graph(EXAMPLE).unwrap()).unwrap(), 6);
    }

    #[test]
    fn rejects_non_grid() {
        let graph = parse_graph("1-2\n2-3\n").unwrap();
        assert!(center(&graph).is_err());
    }

    #[test]
    fn example_orientation() {
        // Picture: 4 9 2 / 1 6 5 / 3 8 7, with 4 at (0,0), x right, y down.
        let graph = parse_graph(EXAMPLE).unwrap();
        let known = [(4, (0, 0)), (2, (2, 0)), (3, (0, 2))];
        assert_eq!(locate(&graph, &known, 7).unwrap(), (2, 2));
        assert_eq!(locate(&graph, &known, 6).unwrap(), (1, 1));
        // Mirrored request: 4 at top-right.
        let known = [(4, (2, 0)), (2, (0, 0)), (3, (2, 2))];
        assert_eq!(locate(&graph, &known, 7).unwrap(), (0, 2));
    }
}
