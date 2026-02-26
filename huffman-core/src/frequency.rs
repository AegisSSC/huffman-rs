//! # Frequency Analysis
//!
//! **Article Section:** *How It Actually Works*
//!
//! Before we can build a Huffman tree, we need to know how often each symbol
//! appears. This module provides [`FrequencyTable`], which counts symbol
//! occurrences and exposes them as an ordered list of `(symbol, count)` pairs.
//!
//! ## Design Decision: Generic over Symbol Type
//!
//! The table is generic over `T: Ord + Clone + Hash`. This means the examples
//! can work with `char` for readability (the "abracadabra" walkthrough), while
//! the CLI uses `u8` for byte-level compression.

use std::collections::HashMap;
use std::hash::Hash;

/// A frequency table mapping symbols to their occurrence counts.
///
/// Internally this is a `HashMap<T, u64>`, but the public API exposes
/// sorted iteration so that tree construction is deterministic.
#[derive(Debug, Clone)]
pub struct FrequencyTable<T: Eq + Hash> {
    counts: HashMap<T, u64>,
}

impl<T: Eq + Hash + Clone + Ord> FrequencyTable<T> {
    /// Build a frequency table from an iterator of symbols.
    ///
    /// ```rust
    /// use huffman_core::frequency::FrequencyTable;
    ///
    /// let table = FrequencyTable::from_symbols("abracadabra".chars());
    /// assert_eq!(table.count(&'a'), 5);
    /// assert_eq!(table.count(&'b'), 2);
    /// ```
    pub fn from_symbols(symbols: impl IntoIterator<Item = T>) -> Self {
        let mut counts = HashMap::new();
        for symbol in symbols {
            *counts.entry(symbol).or_insert(0) += 1;
        }
        Self { counts }
    }

    /// Returns the count for a given symbol, or 0 if absent.
    pub fn count(&self, symbol: &T) -> u64 {
        self.counts.get(symbol).copied().unwrap_or(0)
    }

    /// Total number of symbols counted (sum of all frequencies).
    pub fn total(&self) -> u64 {
        self.counts.values().sum()
    }

    /// Number of distinct symbols.
    pub fn unique_symbols(&self) -> usize {
        self.counts.len()
    }

    /// Returns symbol-frequency pairs sorted by:
    /// 1. Ascending frequency (least common first — this is the order
    ///    the priority queue will consume them)
    /// 2. Symbol natural order as tiebreaker (for deterministic trees)
    pub fn sorted(&self) -> Vec<(T, u64)> {
        let mut pairs: Vec<_> = self.counts.iter().map(|(k, &v)| (k.clone(), v)).collect();
        pairs.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        pairs
    }

    /// Returns the probability distribution as (symbol, probability) pairs.
    /// Useful for entropy calculations.
    pub fn probabilities(&self) -> Vec<(T, f64)> {
        let total = self.total() as f64;
        if total == 0.0 {
            return vec![];
        }
        self.sorted()
            .into_iter()
            .map(|(sym, count)| (sym, count as f64 / total))
            .collect()
    }

    /// Expose the inner map for direct access when needed.
    pub fn as_map(&self) -> &HashMap<T, u64> {
        &self.counts
    }
}

/// Convenience constructor for the common case of byte-level compression.
impl FrequencyTable<u8> {
    pub fn from_bytes(data: &[u8]) -> Self {
        // Optimized path: fixed 256-entry array instead of HashMap overhead.
        let mut counts_arr = [0u64; 256];
        for &byte in data {
            counts_arr[byte as usize] += 1;
        }
        let mut counts = HashMap::with_capacity(256);
        for (byte, &count) in counts_arr.iter().enumerate() {
            if count > 0 {
                counts.insert(byte as u8, count);
            }
        }
        Self { counts }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abracadabra_frequencies() {
        let table = FrequencyTable::from_symbols("abracadabra".chars());
        assert_eq!(table.count(&'a'), 5);
        assert_eq!(table.count(&'b'), 2);
        assert_eq!(table.count(&'r'), 2);
        assert_eq!(table.count(&'c'), 1);
        assert_eq!(table.count(&'d'), 1);
        assert_eq!(table.unique_symbols(), 5);
        assert_eq!(table.total(), 11);
    }

    #[test]
    fn sorted_order() {
        let table = FrequencyTable::from_symbols("abracadabra".chars());
        let sorted = table.sorted();
        // c and d both have frequency 1; 'c' < 'd' alphabetically
        assert_eq!(sorted[0], ('c', 1));
        assert_eq!(sorted[1], ('d', 1));
        // b and r both have frequency 2
        assert_eq!(sorted[2], ('b', 2));
        assert_eq!(sorted[3], ('r', 2));
        // a has frequency 5
        assert_eq!(sorted[4], ('a', 5));
    }

    #[test]
    fn byte_frequency_fast_path() {
        let data = b"hello world";
        let table = FrequencyTable::from_bytes(data);
        assert_eq!(table.count(&b'l'), 3);
        assert_eq!(table.count(&b'o'), 2);
        assert_eq!(table.total(), 11);
    }

    #[test]
    fn probabilities_sum_to_one() {
        let table = FrequencyTable::from_symbols("abracadabra".chars());
        let probs = table.probabilities();
        let sum: f64 = probs.iter().map(|(_, p)| p).sum();
        assert!((sum - 1.0).abs() < 1e-10);
    }
}
