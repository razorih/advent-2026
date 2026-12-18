use std::{
    collections::{HashMap, HashSet, VecDeque},
    io,
};

use advent_2026::read_input_from_env;

/// Adjancency list backed undirected graph
#[derive(Debug)]
struct UndirectedGraph {
    pub map: HashMap<usize, HashSet<usize>>,
}

impl UndirectedGraph {
    fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    fn push_edge(&mut self, a: usize, b: usize) {
        self.map.entry(a).or_default().insert(b);
        self.map.entry(b).or_default().insert(a);
    }

    /// Get an iterator over all this node's neighbours
    fn neighbours(&self, node: usize) -> Option<impl Iterator<Item = usize>> {
        if let Some(set) = self.map.get(&node) {
            Some(set.iter().copied())
        } else {
            None
        }
    }
}

fn parse_line(line: &str) -> (usize, impl Iterator<Item = usize>) {
    let (id, connected) = line.split_once('-').expect("invalid input line");

    let id = id.parse::<usize>().expect("invalid light id");
    let connected = connected
        .split(',')
        .map(|num| num.parse::<usize>().expect("invalid connection id"));

    (id, connected)
}

fn parse(input: &str) -> UndirectedGraph {
    let mut graph = UndirectedGraph::new();

    for line in input.lines() {
        let (a, others) = parse_line(line);
        for b in others {
            graph.push_edge(a, b);
        }
    }

    graph
}

/// Run Dijkstra on given graph starting from `source` node.
/// Returns map of distances to all other nodes.
fn dijkstra(graph: &UndirectedGraph, source: usize) -> HashMap<usize, usize> {
    let mut dists = HashMap::new();

    let mut frontier: VecDeque<(usize, usize)> = VecDeque::new();
    frontier.push_back((source, 0));

    while let Some((current, dist)) = frontier.pop_front() {
        if let Some(_old_dist) = dists.insert(current, dist) {
            // debug_assert_eq!(_old_dist, dist); // unweighted graph
            // println!(
            //     "dist from {source}->{current} is already in the map: old={_old_dist} | new={dist}"
            // );
            continue;
        }

        // expand neighbourhood
        let Some(neigh_iter) = graph.neighbours(current) else {
            continue;
        };

        for neighbour in neigh_iter {
            if !dists.contains_key(&neighbour) {
                // println!("expanding {}->{}", current, neighbour);
                frontier.push_back((neighbour, dist + 1));
            }
        }
    }

    dists
}

fn silver(graph: &UndirectedGraph) -> usize {
    // since this is a square and assuming there's no "holes", each corner has two adjacent nodes
    let corners = graph
        .map
        .iter()
        .filter(|(_, adjacents)| adjacents.len() == 2);

    // somewhat janky way to find the center:
    //   1. find distances from each corner to all other nodes (Dijkstra)
    //   2. convert `node->dist` maps to `(node, dist)` tuples and gather them to sets
    //   3. take intersection of all sets
    //   4. middle point then the only point left
    let midpoint = corners
        .map(|(source, _)| {
            let dists = dijkstra(graph, *source);
            HashSet::<(usize, usize)>::from_iter(dists.into_iter())
        })
        .reduce(|acc, set| acc.intersection(&set).copied().collect());

    if let Some(midpoint) = midpoint
        && let Some((middle_node_id, _dist)) = midpoint.into_iter().next()
    {
        middle_node_id
    } else {
        0 // somehow empty set was produced above
    }
}

fn main() -> io::Result<()> {
    let input = read_input_from_env()?;
    let graph = parse(&input);

    let silver = silver(&graph);
    println!("silver: {}", silver);

    Ok(())
}
