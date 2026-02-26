//! # Huffman Tree
//!
//! **Article Section:** *How It Actually Works*
//!
//! This is the heart of the algorithm. We build a binary tree bottom-up:
//! 1. Start with each symbol as a leaf node, weighted by frequency
//! 2. Repeatedly merge the two lowest-weight nodes into a parent
//! 3. The last remaining node is the root
//!
//! The tree implicitly assigns codes: left edges are `0`, right edges are `1`.
//! A symbol's code is the sequence of bits from root to its leaf.
//!
//! ## Why We Explicitly Build a Tree
//!
//! The `minimum_redundancy` crate avoids building a tree entirely — it
//! computes code lengths directly using an in-place algorithm. That's faster
//! and more memory-efficient. We build the tree explicitly because:
//! - It's the pedagogical point (this is what Huffman actually described)
//! - It enables visualization for the article
//! - It makes the connection to tries and prefix trees concrete
//! - The performance cost is modest for most inputs

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::hash::Hash;

use crate::frequency::FrequencyTable;

// ---------------------------------------------------------------------------
// Node types
// ---------------------------------------------------------------------------

/// A node in the Huffman tree.
///
/// We use an enum rather than Option-based children so the structure is
/// self-documenting: a node is either a Leaf (symbol) or an Internal
/// (two children, no symbol).
#[derive(Debug, Clone)]
pub enum HuffmanNode<T> {
    Leaf {
        symbol: T,
        weight: u64,
    },
    Internal {
        weight: u64,
        left: Box<HuffmanNode<T>>,
        right: Box<HuffmanNode<T>>,
    },
}

impl<T> HuffmanNode<T> {
    pub fn weight(&self) -> u64 {
        match self {
            HuffmanNode::Leaf { weight, .. } => *weight,
            HuffmanNode::Internal { weight, .. } => *weight,
        }
    }

    pub fn is_leaf(&self) -> bool {
        matches!(self, HuffmanNode::Leaf { .. })
    }
}

// ---------------------------------------------------------------------------
// Priority queue wrapper (min-heap via reversed Ord)
// ---------------------------------------------------------------------------

/// Wrapper to make `BinaryHeap` work as a min-heap.
///
/// Rust's `BinaryHeap` is a max-heap. We reverse the ordering so that
/// the *lowest* weight node is popped first — exactly what Huffman needs.
///
/// Tiebreaker: when weights are equal, we prefer the node inserted earlier
/// (tracked via `sequence`). This ensures deterministic tree construction
/// regardless of HashMap iteration order.
struct MinHeapEntry<T> {
    node: HuffmanNode<T>,
    sequence: usize, // insertion order for deterministic tiebreaking
}

impl<T> PartialEq for MinHeapEntry<T> {
    fn eq(&self, other: &Self) -> bool {
        self.node.weight() == other.node.weight() && self.sequence == other.sequence
    }
}

impl<T> Eq for MinHeapEntry<T> {}

impl<T> PartialOrd for MinHeapEntry<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for MinHeapEntry<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse weight for min-heap behavior.
        // On ties, lower sequence number wins (was inserted first).
        other
            .node
            .weight()
            .cmp(&self.node.weight())
            .then_with(|| other.sequence.cmp(&self.sequence))
    }
}

// ---------------------------------------------------------------------------
// The tree itself
// ---------------------------------------------------------------------------

/// A complete Huffman tree with a precomputed code table.
#[derive(Debug, Clone)]
pub struct HuffmanTree<T: Clone> {
    pub root: HuffmanNode<T>,
    codes: Vec<(T, HuffmanCode)>,
}

/// A single Huffman code: the bit pattern and its length.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HuffmanCode {
    /// The code bits stored in the least-significant positions.
    /// For a code of length 3 like `010`, bits = 0b010 = 2.
    pub bits: u64,
    /// Number of valid bits in `bits`.
    pub len: u8,
}

impl<T: Clone + Ord + Hash + Eq> HuffmanTree<T> {
    /// Build a Huffman tree from a frequency table.
    ///
    /// Returns `Err` if the frequency table is empty.
    ///
    /// ```rust
    /// use huffman_core::frequency::FrequencyTable;
    /// use huffman_core::tree::HuffmanTree;
    ///
    /// let freq = FrequencyTable::from_symbols("abracadabra".chars());
    /// let tree = HuffmanTree::from_frequencies(&freq).unwrap();
    ///
    /// // 'a' (most frequent) should get the shortest code
    /// let codes = tree.code_table();
    /// let a_code = codes.iter().find(|(s, _)| *s == 'a').unwrap();
    /// assert_eq!(a_code.1.len, 1); // single bit
    /// ```
    pub fn from_frequencies(freq: &FrequencyTable<T>) -> crate::Result<Self> {
        let sorted = freq.sorted();
        if sorted.is_empty() {
            return Err(crate::HuffmanError::EmptyInput);
        }

        // Edge case: single symbol. Create a trivial tree.
        if sorted.len() == 1 {
            let (symbol, weight) = sorted.into_iter().next().unwrap();
            let root = HuffmanNode::Leaf { symbol, weight };
            // Single-symbol tree: the code is just "0" (1 bit).
            let codes = vec![(
                root.symbol_ref().unwrap().clone(),
                HuffmanCode { bits: 0, len: 1 },
            )];
            return Ok(Self { root, codes });
        }

        // Populate the min-heap.
        let mut heap = BinaryHeap::with_capacity(sorted.len());
        for (seq, (symbol, weight)) in sorted.into_iter().enumerate() {
            heap.push(MinHeapEntry {
                node: HuffmanNode::Leaf { symbol, weight },
                sequence: seq,
            });
        }

        // Merge until one node remains.
        let mut next_seq = heap.len();
        while heap.len() > 1 {
            let left = heap.pop().unwrap();
            let right = heap.pop().unwrap();
            let merged_weight = left.node.weight() + right.node.weight();

            heap.push(MinHeapEntry {
                node: HuffmanNode::Internal {
                    weight: merged_weight,
                    left: Box::new(left.node),
                    right: Box::new(right.node),
                },
                sequence: next_seq,
            });
            next_seq += 1;
        }

        let root = heap.pop().unwrap().node;

        // Walk the tree to build the code table.
        let mut codes = Vec::new();
        Self::build_codes(&root, HuffmanCode { bits: 0, len: 0 }, &mut codes);
        codes.sort_by(|a, b| a.0.cmp(&b.0)); // deterministic order

        Ok(Self { root, codes })
    }

    /// Recursive code assignment: left = 0, right = 1.
    fn build_codes(node: &HuffmanNode<T>, current: HuffmanCode, out: &mut Vec<(T, HuffmanCode)>) {
        match node {
            HuffmanNode::Leaf { symbol, .. } => {
                out.push((symbol.clone(), current));
            }
            HuffmanNode::Internal { left, right, .. } => {
                // Left child: append 0
                Self::build_codes(
                    left,
                    HuffmanCode {
                        bits: current.bits << 1,
                        len: current.len + 1,
                    },
                    out,
                );
                // Right child: append 1
                Self::build_codes(
                    right,
                    HuffmanCode {
                        bits: (current.bits << 1) | 1,
                        len: current.len + 1,
                    },
                    out,
                );
            }
        }
    }

    /// Returns the precomputed code table.
    pub fn code_table(&self) -> &[(T, HuffmanCode)] {
        &self.codes
    }

    /// Lookup the code for a given symbol.
    /// Returns `None` if the symbol isn't in the tree.
    pub fn code_for(&self, symbol: &T) -> Option<&HuffmanCode> {
        self.codes
            .iter()
            .find(|(s, _)| s == symbol)
            .map(|(_, c)| c)
    }

    /// Maximum code length in bits (tree depth).
    pub fn max_code_len(&self) -> u8 {
        self.codes.iter().map(|(_, c)| c.len).max().unwrap_or(0)
    }

    /// Average code length weighted by frequency.
    /// This is the value we compare against Shannon entropy.
    pub fn avg_code_len(&self, freq: &FrequencyTable<T>) -> f64 {
        let total = freq.total() as f64;
        if total == 0.0 {
            return 0.0;
        }
        self.codes
            .iter()
            .map(|(sym, code)| {
                let p = freq.count(sym) as f64 / total;
                p * code.len as f64
            })
            .sum()
    }
}

// Helper to get a reference to the symbol inside a leaf.
impl<T> HuffmanNode<T> {
    fn symbol_ref(&self) -> Option<&T> {
        match self {
            HuffmanNode::Leaf { symbol, .. } => Some(symbol),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frequency::FrequencyTable;

    #[test]
    fn abracadabra_tree() {
        let freq = FrequencyTable::from_symbols("abracadabra".chars());
        let tree = HuffmanTree::from_frequencies(&freq).unwrap();

        // 'a' appears 5/11 times — should get a 1-bit code
        let a_code = tree.code_for(&'a').unwrap();
        assert_eq!(a_code.len, 1);

        // All codes should be prefix-free (no code is a prefix of another).
        // We verify this by checking that decoding is unambiguous.
        let codes = tree.code_table();
        for (i, (_, ci)) in codes.iter().enumerate() {
            for (j, (_, cj)) in codes.iter().enumerate() {
                if i == j {
                    continue;
                }
                // ci should not be a prefix of cj
                if ci.len <= cj.len {
                    let shifted = cj.bits >> (cj.len - ci.len);
                    if ci.len < cj.len {
                        assert_ne!(
                            shifted, ci.bits,
                            "code {} is a prefix of code {}",
                            i, j
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn single_symbol() {
        let freq = FrequencyTable::from_symbols("aaaa".chars());
        let tree = HuffmanTree::from_frequencies(&freq).unwrap();
        let a_code = tree.code_for(&'a').unwrap();
        assert_eq!(a_code.len, 1);
    }

    #[test]
    fn empty_input_errors() {
        let freq = FrequencyTable::from_symbols(std::iter::empty::<char>());
        assert!(HuffmanTree::from_frequencies(&freq).is_err());
    }

    #[test]
    fn avg_code_len_above_entropy() {
        // Huffman's average code length should be >= Shannon entropy
        // (and < entropy + 1 for symbol-by-symbol coding).
        let freq = FrequencyTable::from_symbols("abracadabra".chars());
        let tree = HuffmanTree::from_frequencies(&freq).unwrap();
        let avg = tree.avg_code_len(&freq);

        // Compute entropy manually
        let entropy: f64 = freq
            .probabilities()
            .iter()
            .map(|(_, p)| -p * p.log2())
            .sum();

        assert!(
            avg >= entropy - 0.001, // small epsilon for float
            "avg code len {} should be >= entropy {}",
            avg,
            entropy
        );
        assert!(
            avg < entropy + 1.0,
            "avg code len {} should be < entropy + 1 = {}",
            avg,
            entropy + 1.0
        );
    }
}
