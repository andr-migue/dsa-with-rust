/// Disjoint Set Union (Union-Find) data structure.
///
/// Supports efficient union and find operations with path compression
/// and union by size heuristics.
///
/// # Example
///
/// ```
/// use dsa_with_rust::structures::dsu::Dsu;
///
/// let mut dsu = Dsu::new(5);
/// dsu.merge(0, 1);
/// dsu.merge(1, 2);
/// assert!(dsu.same(0, 2));
/// assert_eq!(dsu.get_size(0), 3);
/// ```
pub struct Dsu {
    pub parent: Vec<usize>,
    pub size: Vec<usize>,
}

impl Dsu {
    /// Creates a new DSU with `n` elements, each in its own set.
    pub fn new(n: usize) -> Dsu {
        let mut parent = Vec::with_capacity(n);
        let mut size = Vec::with_capacity(n);

        for i in 0..n {
            parent.push(i);
            size.push(1);
        }

        Dsu { parent, size }
    }

    /// Finds the representative of the set containing `x`.
    ///
    /// Uses path compression to optimize future queries.
    pub fn set_of(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            let root = self.set_of(self.parent[x]);
            self.parent[x] = root;
        }
        self.parent[x]
    }

    /// Merges the sets containing `x` and `y`.
    ///
    /// Returns `true` if the sets were different and merged, `false` if already in the same set.
    pub fn merge(&mut self, x: usize, y: usize) -> bool {
        let mut x = self.set_of(x);
        let mut y = self.set_of(y);

        if x == y {
            return false;
        }

        if self.size[x] < self.size[y] {
            std::mem::swap(&mut x, &mut y);
        }

        self.parent[y] = x;
        self.size[x] += self.size[y];

        true
    }

    /// Checks if `x` and `y` are in the same set.
    pub fn same(&mut self, x: usize, y: usize) -> bool {
        self.set_of(x) == self.set_of(y)
    }

    /// Returns the size of the set containing `x`.
    pub fn get_size(&mut self, x: usize) -> usize {
        let root = self.set_of(x);
        self.size[root]
    }
}
