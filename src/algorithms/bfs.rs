//! Breadth-first search algorithm.
//!
//! Computes shortest paths from a starting node in an unweighted graph.

use crate::structures::undirected_graph::ListGraph;
use std::collections::VecDeque;

/// Performs BFS from the given start node.
///
/// Returns a vector of distances where `dist[i]` is the shortest distance
/// from `start` to node `i`, or `i32::MAX` if unreachable.
///
/// # Example
///
/// ```
/// use dsa_with_rust::structures::undirected_graph::ListGraph;
/// use dsa_with_rust::algorithms::bfs::bfs;
///
/// let mut graph = ListGraph::new(5);
/// graph.connect(0, 1);
/// graph.connect(1, 2);
/// let dist = bfs(&graph, 0);
/// assert_eq!(dist[2], 2);
/// ```
pub fn bfs(graph: &ListGraph, start: usize) -> Vec<i32> {
    let mut dist = vec![i32::MAX; graph.n];
    if start >= graph.n {
        return dist;
    }

    let mut nodes = VecDeque::new();
    dist[start] = 0;
    nodes.push_back(start);

    while let Some(node) = nodes.pop_front() {
        for &adj in &graph.list[node] {
            if dist[adj] == i32::MAX {
                dist[adj] = dist[node] + 1;
                nodes.push_back(adj);
            }
        }
    }

    dist
}
