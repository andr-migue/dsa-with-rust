# DSA with Rust

A comprehensive library of data structures and algorithms implemented in Rust.

## Features

### Data Structures

- **DSU (Disjoint Set Union)**: Union-find with path compression and union by size
- **Trie**: Prefix tree for efficient string operations
- **Segment Tree**: Range query and point update operations with O(log n) complexity
- **Undirected Graph**: Both adjacency list and matrix representations

### Algorithms

- **BFS**: Breadth-first search for shortest paths
- **DFS**: Depth-first search for graph traversal
- **String Algorithms**: KMP pattern matching, prefix function, and prefix-suffix analysis

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
dsa-with-rust = { path = "../dsa-with-rust" }
```

## Examples

### Disjoint Set Union

```rust
use dsa_with_rust::structures::dsu::Dsu;

let mut dsu = Dsu::new(5);
dsu.merge(0, 1);
dsu.merge(1, 2);
assert!(dsu.same(0, 2));
assert_eq!(dsu.get_size(0), 3);
```

### Graph BFS

```rust
use dsa_with_rust::structures::undirected_graph::ListGraph;
use dsa_with_rust::algorithms::bfs::bfs;

let mut graph = ListGraph::new(5);
graph.connect(0, 1);
graph.connect(1, 2);
let distances = bfs(&graph, 0);
assert_eq!(distances[2], 2);
```

### Trie

```rust
use dsa_with_rust::structures::trie::Trie;

let mut trie = Trie::new();
trie.insert("hello");
trie.insert("world");
assert!(trie.searh("hello"));
assert!(trie.starts_with("hel"));
```

### Segment Tree

```rust
use dsa_with_rust::structures::segment_tree::SegmentTree;

let arr = vec![1, 3, 5, 7, 9, 11];
let mut tree = SegmentTree::new(&arr);
assert_eq!(tree.query(1, 3), 15); // 3 + 5 + 7
tree.update(2, 6);
assert_eq!(tree.query(1, 3), 16); // 3 + 6 + 7
```

### String Algorithms

```rust
use dsa_with_rust::algorithms::strings::{kmp, prefix_function};

// KMP pattern matching
let count = kmp("ab", "ababab");
assert_eq!(count, 3);

// Prefix function
let pi = prefix_function("ababa");
assert_eq!(pi, vec![0, 0, 1, 2, 3]);
```

## Documentation

Run `cargo doc --open` to view the full documentation.

## Testing

Run tests with:

```bash
cargo test
cargo test --doc
```
