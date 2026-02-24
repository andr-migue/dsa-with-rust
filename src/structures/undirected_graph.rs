/// Undirected graph using adjacency list representation.
///
/// Efficient for sparse graphs. Each node maintains a list of its neighbors.
///
/// # Example
///
/// ```
/// use dsa_with_rust::structures::undirected_graph::ListGraph;
///
/// let mut graph = ListGraph::new(5);
/// graph.connect(0, 1);
/// graph.connect(1, 2);
/// assert_eq!(graph.list[1].len(), 2); // neighbors: 0 and 2
/// ```
pub struct ListGraph {
    pub n: usize,
    pub list: Vec<Vec<usize>>,
}

impl ListGraph {
    /// Creates a new graph with `n` nodes and no edges.
    pub fn new(n: usize) -> ListGraph {
        let list = vec![Vec::<usize>::new(); n];
        ListGraph { n, list }
    }

    /// Adds a new node to the graph and returns its index.
    pub fn add_node(&mut self) -> usize {
        let index = self.n;
        self.n += 1;
        self.list.push(Vec::<usize>::new());
        index
    }

    /// Connects nodes `u` and `v` with an undirected edge.
    ///
    /// Returns `true` if the edge was added, `false` if nodes are out of bounds.
    pub fn connect(&mut self, u: usize, v: usize) -> bool {
        if u < self.n && v < self.n {
            self.list[u].push(v);
            self.list[v].push(u);
            return true;
        }

        false
    }
}

/// Undirected graph using adjacency matrix representation.
///
/// More efficient for dense graphs. Uses O(n²) space.
///
/// # Example
///
/// ```
/// use dsa_with_rust::structures::undirected_graph::MatrixGraph;
///
/// let mut graph = MatrixGraph::new(3);
/// graph.connect(0, 1);
/// assert!(graph.matrix[0][1]);
/// assert!(graph.matrix[1][0]);
/// ```
pub struct MatrixGraph {
    pub n: usize,
    pub matrix: Vec<Vec<bool>>,
}

impl MatrixGraph {
    /// Creates a new graph with `n` nodes and no edges.
    pub fn new(n: usize) -> MatrixGraph {
        let matrix = vec![vec![false; n]; n];
        MatrixGraph { n, matrix }
    }

    /// Connects nodes `u` and `v` with an undirected edge.
    ///
    /// Returns `true` if the edge was added, `false` if nodes are out of bounds.
    pub fn connect(&mut self, u: usize, v: usize) -> bool {
        if u < self.n && v < self.n {
            self.matrix[u][v] = true;
            self.matrix[v][u] = true;
            return true;
        }

        false
    }
}
