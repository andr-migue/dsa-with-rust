//! String algorithms including KMP pattern matching.
//!
//! Contains prefix function, KMP search, and all-prefix-suffix computation.

/// Computes the prefix function (failure function) for KMP.
///
/// The prefix function `pi\[i\]` is the length of the longest proper prefix
/// of `pat\[0..i\]` that is also a suffix.
///
/// # Example
///
/// ```
/// use dsa_with_rust::algorithms::strings::prefix_function;
///
/// let pi = prefix_function("ababa");
/// assert_eq!(pi, vec![0, 0, 1, 2, 3]);
/// ```
pub fn prefix_function(pat: &str) -> Vec<usize> {
    let bytes = pat.as_bytes();
    let n = bytes.len();
    let mut pi = vec![0usize; n];

    for i in 1..n {
        let mut j = pi[i - 1];

        while j > 0 && bytes[i] != bytes[j] {
            j = pi[j - 1];
        }

        if bytes[i] == bytes[j] {
            j += 1;
        }

        pi[i] = j;
    }

    pi
}

/// Counts occurrences of pattern in text using KMP algorithm.
///
/// Returns the number of times `pat` appears in `txt`.
///
/// # Example
///
/// ```
/// use dsa_with_rust::algorithms::strings::kmp;
///
/// let count = kmp("ab", "ababab");
/// assert_eq!(count, 3);
/// ```
pub fn kmp(pat: &str, txt: &str) -> usize {
    let n = pat.len();
    let combined = format!("{}${}", pat, txt);
    let pi = prefix_function(&combined);

    let mut ans = 0usize;
    for i in (n + 1)..pi.len() {
        if pi[i] == n {
            ans += 1;
        }
    }

    ans
}

/// Finds all proper prefixes that are also suffixes.
///
/// Returns lengths of all such prefixes in descending order.
///
/// # Example
///
/// ```
/// use dsa_with_rust::algorithms::strings::aps;
///
/// let result = aps("abcab");
/// assert_eq!(result, vec![2]);
/// ```
pub fn aps(s: &str) -> Vec<usize> {
    let n = s.len();
    let mut ans = Vec::new();
    if n == 0 {
        return ans;
    }

    let pi = prefix_function(s);
    let mut len = pi[n - 1];

    while len > 0 {
        ans.push(len);
        len = pi[len - 1];
    }

    ans
}
