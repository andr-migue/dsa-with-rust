/// Trie (prefix tree) for efficient string operations.
///
/// Supports insertion, search, and prefix queries for lowercase English words.
///
/// # Example
///
/// ```
/// use dsa_with_rust::structures::trie::Trie;
///
/// let mut trie = Trie::new();
/// trie.insert("hello");
/// trie.insert("world");
/// assert!(trie.searh("hello"));
/// assert!(trie.starts_with("hel"));
/// assert!(!trie.searh("hel"));
/// ```
pub struct Trie {
    pub nodes: usize,
    pub tree: Vec<Vec<i32>>,
    pub end: Vec<bool>,
    pub count: Vec<usize>,
    pub words: Vec<String>,
}

impl Trie {
    /// Creates a new empty trie.
    pub fn new() -> Trie {
        let nodes = 1;
        let tree = vec![vec![-1; 26]];
        let end = vec![false];
        let count = vec![0];
        let words = Vec::<String>::new();

        Trie {
            nodes,
            tree,
            end,
            count,
            words,
        }
    }

    /// Inserts a word into the trie.
    pub fn insert(&mut self, s: &str) {
        let mut node = 0usize;

        for c in s.bytes() {
            let index = (c - b'a') as usize;

            if self.tree[node][index] == -1 {
                self.tree[node][index] = self.nodes as i32;
                self.nodes += 1;
                self.tree.push(vec![-1; 26]);
                self.end.push(false);
                self.count.push(0);
            }

            node = self.tree[node][index] as usize;
            self.count[node] += 1;
        }

        self.end[node] = true;
        self.words.push(s.to_string());
    }

    /// Searches for a complete word in the trie.
    ///
    /// Returns `true` if the word exists, `false` otherwise.
    pub fn searh(&self, s: &str) -> bool {
        let mut node = 0usize;

        for c in s.bytes() {
            let index = (c - b'a') as usize;

            if self.tree[node][index] == -1 {
                return false;
            }

            node = self.tree[node][index] as usize;
        }

        self.end[node]
    }

    /// Checks if any word in the trie starts with the given prefix.
    pub fn starts_with(&self, prefix: &str) -> bool {
        let mut node = 0usize;

        for c in prefix.bytes() {
            let index = (c - b'a') as usize;

            if self.tree[node][index] == -1 {
                return false;
            }

            node = self.tree[node][index] as usize;
        }

        true
    }

    /// Returns the number of words with the given prefix.
    pub fn prefix_query(&self, prefix: &str) -> usize {
        let mut node = 0usize;

        for c in prefix.bytes() {
            let index = (c - b'a') as usize;

            if self.tree[node][index] == -1 {
                return 0;
            }

            node = self.tree[node][index] as usize;
        }

        self.count[node]
    }

    /// Returns all words in lexicographic order.
    pub fn lexicographic_order(&mut self) -> Vec<String> {
        self.words.clear();
        self.dfs(0, String::new());
        self.words.clone()
    }

    fn dfs(&mut self, node: usize, current: String) {
        if self.end[node] {
            self.words.push(current.clone());
        }

        for i in 0..26 {
            if self.tree[node][i] != -1 {
                let mut next = current.clone();
                next.push((b'a' + i as u8) as char);
                self.dfs(self.tree[node][i] as usize, next);
            }
        }
    }
}
