//! # Shannon Entropy
//!
//! **Article Section:** *Why It Works — Enter Shannon's Entropy*
//!
//! Entropy is the theoretical minimum average bits per symbol. Huffman's
//! algorithm gets provably close to this bound (within 1 bit per symbol
//! for symbol-by-symbol coding).
//!
//! ## The Intuition
//!
//! Information is *surprise*. If someone tells you the sun rose today,
//! that's not surprising — it carries almost no information. If someone
//! tells you it snowed in July in Miami, that's very surprising — it
//! carries a lot of information.
//!
//! Formally: the information content of an event with probability `p` is
//! `-log₂(p)` bits. Shannon entropy is the *expected* information content
//! across all symbols in the source.

use crate::frequency::FrequencyTable;
use std::hash::Hash;

/// Calculate the Shannon entropy H(X) of a frequency distribution.
///
/// H(X) = -Σ p(x) * log₂(p(x))
///
/// This is the theoretical lower bound on average bits per symbol
/// for any lossless compression of this source.
///
/// ```rust
/// use huffman_core::frequency::FrequencyTable;
/// use huffman_core::entropy;
///
/// let freq = FrequencyTable::from_symbols("abracadabra".chars());
/// let h = entropy::shannon_entropy(&freq);
/// // Entropy of abracadabra ≈ 2.04 bits per symbol
/// assert!(h > 2.0 && h < 2.1);
/// ```
pub fn shannon_entropy<T: Eq + Hash + Clone + Ord>(freq: &FrequencyTable<T>) -> f64 {
    freq.probabilities()
        .iter()
        .map(|(_, p)| {
            if *p > 0.0 {
                -p * p.log2()
            } else {
                0.0
            }
        })
        .sum()
}

/// Calculate the self-information (surprisal) of a single symbol.
///
/// I(x) = -log₂(p(x))
///
/// High probability → low surprise → few bits needed.
/// Low probability → high surprise → many bits needed.
pub fn self_information<T: Eq + Hash + Clone + Ord>(
    freq: &FrequencyTable<T>,
    symbol: &T,
) -> f64 {
    let total = freq.total() as f64;
    let count = freq.count(symbol) as f64;
    if count == 0.0 || total == 0.0 {
        return f64::INFINITY; // undefined / impossible event
    }
    let p = count / total;
    -p.log2()
}

/// The *redundancy* of a code: the gap between the average code length
/// and the entropy. Lower is better.
///
/// R = L_avg - H(X)
///
/// For Huffman coding, 0 ≤ R < 1 (always within 1 bit of optimal).
pub fn redundancy<T: Eq + Hash + Clone + Ord>(
    freq: &FrequencyTable<T>,
    avg_code_len: f64,
) -> f64 {
    avg_code_len - shannon_entropy(freq)
}

/// The *efficiency* of a code: how close the average code length is
/// to the theoretical minimum (entropy).
///
/// η = H(X) / L_avg
///
/// A perfect code has η = 1.0.
pub fn efficiency<T: Eq + Hash + Clone + Ord>(
    freq: &FrequencyTable<T>,
    avg_code_len: f64,
) -> f64 {
    let h = shannon_entropy(freq);
    if avg_code_len == 0.0 {
        return 0.0;
    }
    h / avg_code_len
}

/// Theoretical minimum compressed size in bytes for a given source.
///
/// This is `ceil(H(X) * N / 8)` where N is the total number of symbols.
pub fn theoretical_min_bytes<T: Eq + Hash + Clone + Ord>(freq: &FrequencyTable<T>) -> usize {
    let h = shannon_entropy(freq);
    let total_bits = h * freq.total() as f64;
    (total_bits / 8.0).ceil() as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frequency::FrequencyTable;

    #[test]
    fn entropy_uniform_distribution() {
        // 4 equally frequent symbols → entropy = log₂(4) = 2.0 bits
        let freq = FrequencyTable::from_symbols("abcdabcdabcdabcd".chars());
        let h = shannon_entropy(&freq);
        assert!((h - 2.0).abs() < 1e-10);
    }

    #[test]
    fn entropy_single_symbol() {
        // One symbol → entropy = 0 (no surprise, no information)
        let freq = FrequencyTable::from_symbols("aaaaaaa".chars());
        let h = shannon_entropy(&freq);
        assert!((h - 0.0).abs() < 1e-10);
    }

    #[test]
    fn entropy_binary_fair_coin() {
        // Two equally frequent symbols → entropy = 1.0 bit
        let freq = FrequencyTable::from_symbols("ababababab".chars());
        let h = shannon_entropy(&freq);
        assert!((h - 1.0).abs() < 1e-10);
    }

    #[test]
    fn self_information_common_vs_rare() {
        let freq = FrequencyTable::from_symbols("abracadabra".chars());
        let info_a = self_information(&freq, &'a'); // p = 5/11
        let info_d = self_information(&freq, &'d'); // p = 1/11
        // Rare symbols carry more information
        assert!(info_d > info_a);
    }

    #[test]
    fn efficiency_is_bounded() {
        let freq = FrequencyTable::from_symbols("abracadabra".chars());
        let tree = crate::tree::HuffmanTree::from_frequencies(&freq).unwrap();
        let avg = tree.avg_code_len(&freq);
        let eff = efficiency(&freq, avg);
        assert!(eff > 0.0 && eff <= 1.0);
    }
}
