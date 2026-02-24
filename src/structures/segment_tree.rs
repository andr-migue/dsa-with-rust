/// Segment tree for efficient range queries and point updates.
///
/// Supports sum queries over ranges with O(log n) time complexity.
///
/// # Example
///
/// ```
/// use dsa_with_rust::structures::segment_tree::SegmentTree;
///
/// let arr = vec![1, 3, 5, 7, 9, 11];
/// let mut tree = SegmentTree::new(&arr);
/// assert_eq!(tree.query(1, 3), 15); // 3 + 5 + 7
/// tree.update(2, 6);
/// assert_eq!(tree.query(1, 3), 16); // 3 + 6 + 7
/// ```
pub struct SegmentTree {
    pub n: usize,
    pub tree: Vec<i32>,
}

impl SegmentTree {
    /// Creates a new segment tree from the given array.
    pub fn new(arr: &[i32]) -> SegmentTree {
        let n = arr.len();
        let tree = vec![0; 4 * n + 4];
        let mut segment = SegmentTree { n, tree };

        if n > 0 {
            segment.build(arr, 1, 0, n - 1);
        }

        segment
    }

    /// Queries the sum of elements in the range [left, right].
    pub fn query(&self, left: usize, right: usize) -> i32 {
        self.aux_query(1, 0, self.n - 1, left, right)
    }

    /// Updates the value at the given index.
    pub fn update(&mut self, index: usize, value: i32) {
        self.aux_update(1, 0, self.n - 1, index, value);
    }

    fn build(&mut self, arr: &[i32], node: usize, t_left: usize, t_right: usize) {
        if t_left == t_right {
            self.tree[node] = arr[t_left];
            return;
        }

        let mid = (t_left + t_right) / 2;

        self.build(arr, 2 * node, t_left, mid);
        self.build(arr, 2 * node + 1, mid + 1, t_right);

        self.tree[node] = self.tree[2 * node] + self.tree[2 * node + 1];
    }

    fn aux_query(
        &self,
        node: usize,
        t_left: usize,
        t_right: usize,
        left: usize,
        right: usize,
    ) -> i32 {
        if right < t_left || t_right < left {
            return 0;
        }

        if left <= t_left && t_right <= right {
            return self.tree[node];
        }

        let mid = (t_left + t_right) / 2;

        let left_result = self.aux_query(2 * node, t_left, mid, left, right);
        let right_result = self.aux_query(2 * node + 1, mid + 1, t_right, left, right);

        left_result + right_result
    }

    fn aux_update(
        &mut self,
        node: usize,
        t_left: usize,
        t_right: usize,
        index: usize,
        value: i32,
    ) {
        if t_left == t_right {
            self.tree[node] = value;
            return;
        }

        let mid = (t_left + t_right) / 2;

        if index <= mid {
            self.aux_update(2 * node, t_left, mid, index, value);
        } else {
            self.aux_update(2 * node + 1, mid + 1, t_right, index, value);
        }

        self.tree[node] = self.tree[2 * node] + self.tree[2 * node + 1];
    }
}
