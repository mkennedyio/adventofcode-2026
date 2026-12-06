use std::collections::{HashMap, VecDeque};
use std::error::Error;

/// Undirected graph over arbitrary node labels.
struct Graph {
    labels: Vec<u32>,
    adj: Vec<Vec<usize>>,
}

fn parse(text: &str) -> Result<Graph, Box<dyn Error>> {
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

    for line in text.lines().filter(|l| !l.trim().is_empty()) {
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

/// The label of the node equidistant from all four corners of a square grid.
fn center(graph: &Graph) -> Result<u32, Box<dyn Error>> {
    let count = graph.adj.len();
    let side = (count as f64).sqrt().round() as usize;
    if side * side != count || side % 2 == 0 {
        return Err(format!("{count} nodes is not an odd-sided square").into());
    }

    let corners: Vec<usize> = (0..count).filter(|&n| graph.adj[n].len() == 2).collect();
    if corners.len() != 4 {
        return Err(format!("expected 4 corners, found {}", corners.len()).into());
    }

    let dists: Vec<Vec<usize>> = corners.iter().map(|&c| bfs(graph, c)).collect();
    let target = side - 1;
    let mut middles = (0..count).filter(|&n| dists.iter().all(|d| d[n] == target));
    match (middles.next(), middles.next()) {
        (Some(n), None) => Ok(graph.labels[n]),
        _ => Err("no unique center".into()),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let graph = parse(&std::fs::read_to_string(&path)?)?;
    println!("center: {}", center(&graph)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let graph = parse("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n").unwrap();
        assert_eq!(center(&graph).unwrap(), 6);
    }

    #[test]
    fn rejects_non_grid() {
        let graph = parse("1-2\n2-3\n").unwrap();
        assert!(center(&graph).is_err());
    }
}
