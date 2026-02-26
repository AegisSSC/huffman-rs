//! # Example 02: Shannon Entropy
//!
//! **Pairs with article section:** *Why It Works — Enter Shannon's Entropy*
//!
//! Run: `cargo run --example 02_entropy`
//!
//! Demonstrates the relationship between symbol probabilities, surprise
//! (self-information), and entropy. Shows that Huffman's average code
//! length sits between H(X) and H(X) + 1.

use huffman_core::entropy;
use huffman_core::frequency::FrequencyTable;
use huffman_core::tree::HuffmanTree;

fn analyze(label: &str, input: &str) {
    println!("=== {} ===", label);
    println!("  Input: \"{}\"", if input.len() > 60 { &input[..60] } else { input });

    let freq = FrequencyTable::from_symbols(input.chars());
    let tree = HuffmanTree::from_frequencies(&freq).unwrap();
    let h = entropy::shannon_entropy(&freq);
    let avg = tree.avg_code_len(&freq);
    let eff = entropy::efficiency(&freq, avg);
    let redundancy = entropy::redundancy(&freq, avg);

    println!("  Unique symbols:   {}", freq.unique_symbols());
    println!("  Entropy H(X):     {:.4} bits/symbol", h);
    println!("  Avg code length:  {:.4} bits/symbol", avg);
    println!("  Redundancy:       {:.4} bits/symbol", redundancy);
    println!("  Efficiency:       {:.2}%", eff * 100.0);
    println!(
        "  H(X) ≤ L_avg < H(X)+1: {:.4} ≤ {:.4} < {:.4} → {}",
        h,
        avg,
        h + 1.0,
        if avg >= h - 0.001 && avg < h + 1.0 { "✓" } else { "✗" }
    );
    println!();

    // Show self-information for each symbol
    println!("  {:<8} {:<8} {:<12} {}", "Symbol", "P(x)", "Surprise", "Code bits");
    println!("  {}", "-".repeat(44));
    for (sym, prob) in freq.probabilities().iter().rev() {
        let surprise = entropy::self_information(&freq, sym);
        let code_len = tree.code_for(sym).map_or(0, |c| c.len);
        println!(
            "  '{}'      {:<8.4} {:<12.4} {}",
            sym, prob, surprise, code_len
        );
    }
    println!();
}

fn main() {
    // Case 1: Skewed distribution (low entropy, compresses well)
    analyze("Skewed: abracadabra", "abracadabra");

    // Case 2: Uniform distribution (high entropy, compresses poorly)
    analyze("Uniform: abcdefghij", "abcdefghij");

    // Case 3: Single symbol (zero entropy)
    analyze("Single symbol: aaaaaaa", "aaaaaaa");

    // Case 4: Binary fair coin (entropy = 1.0)
    analyze("Fair coin: ababababab", "ababababab");

    // Case 5: Something more realistic
    let prose = "to be or not to be that is the question whether tis nobler in the mind";
    analyze("English prose", prose);
}
