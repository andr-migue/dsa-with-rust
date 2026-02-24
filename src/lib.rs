//! # DSA with Rust
//!
//! A comprehensive library of data structures and algorithms implemented in Rust.
//!
//! ## Structures
//!
//! - **DSU (Disjoint Set Union)**: Union-find with path compression and union by size
//! - **Trie**: Prefix tree for string operations
//! - **Segment Tree**: Range query and update operations
//! - **Undirected Graph**: List and matrix representations
//!
//! ## Algorithms
//!
//! - **BFS**: Breadth-first search
//! - **DFS**: Depth-first search
//! - **Strings**: KMP pattern matching, prefix function, and more
//!
//! ## Example
//!
//! ```rust
//! use dsa_with_rust::structures::dsu::Dsu;
//!
//! let mut dsu = Dsu::new(5);
//! dsu.merge(0, 1);
//! assert!(dsu.same(0, 1));
//! ```

pub mod algorithms;
pub mod structures;
