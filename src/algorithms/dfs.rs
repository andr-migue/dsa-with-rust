//! Depth-first search algorithm.
//!
//! Explores graph nodes recursively, useful for connectivity and traversal.

use crate::structures::undirected_graph::ListGraph;

/// Performs DFS starting from the given node.
///
/// Marks all reachable nodes as visited.
pub fn dfs(graph: &ListGraph, visited: &mut [bool], node: usize) {
    visited[node] = true;

    for &adj in &graph.list[node] {
        if !visited[adj] {
            dfs(graph, visited, adj);
        }
    }
}

/// Performs DFS on all connected components of the graph.
pub fn init(graph: &ListGraph) {
    let mut visited = vec![false; graph.n];

    for i in 0..graph.n {
        if !visited[i] {
            dfs(graph, &mut visited, i);
        }
    }
}
