//! # Example 01: Abracadabra
//!
//! **Pairs with article section:** *How It Actually Works*
//!
//! Run: `cargo run --example 01_abracadabra`
//!
//! Walks through building a Huffman tree for "abracadabra" step by step,
//! printing the frequency table, code assignments, and compression result.

use huffman_core::frequency::FrequencyTable;
use huffman_core::tree::HuffmanTree;

fn main() {
    let input = "abracadabra";
    println!("Input: \"{}\"", input);
    println!("Length: {} characters", input.len());
    println!();

    // Step 1: Count frequencies
    let freq = FrequencyTable::from_symbols(input.chars());
    println!("=== Step 1: Frequency Table ===");
    for (symbol, count) in freq.sorted() {
        let bar = "█".repeat(count as usize);
        println!("  '{}' → {} {}", symbol, count, bar);
    }
    println!();

    // Step 2: Build the Huffman tree
    let tree = HuffmanTree::from_frequencies(&freq).unwrap();
    println!("=== Step 2: Huffman Codes ===");
    println!("  {:<8} {:<8} {:<10} {}", "Symbol", "Freq", "Code", "Bits");
    println!("  {}", "-".repeat(40));

    for (symbol, code) in tree.code_table() {
        let code_str = (0..code.len)
            .rev()
            .map(|i| if (code.bits >> i) & 1 == 1 { '1' } else { '0' })
            .collect::<String>();
        println!(
            "  '{}'      {}        {:<10} {}",
            symbol,
            freq.count(symbol),
            code_str,
            code.len
        );
    }
    println!();

    // Step 3: Encode
    let symbols: Vec<char> = input.chars().collect();
    let (encoded, padding) = huffman_core::codec::encode(&symbols, &tree);
    let original_bits = input.len() * 8; // naive: 1 byte per char
    let fixed_bits = input.len() * 3;    // fixed-width: 3 bits for 5 symbols
    let huffman_bits = encoded.len() * 8 - padding as usize;

    println!("=== Step 3: Compression Result ===");
    println!("  Naive (8-bit ASCII):     {} bits", original_bits);
    println!("  Fixed-width (3 bits/sym): {} bits", fixed_bits);
    println!("  Huffman:                  {} bits", huffman_bits);
    println!(
        "  Savings vs naive:         {:.1}%",
        (1.0 - huffman_bits as f64 / original_bits as f64) * 100.0
    );
    println!();

    // Step 4: Decode and verify
    let decoded = huffman_core::codec::decode(&encoded, &tree, symbols.len()).unwrap();
    let decoded_str: String = decoded.into_iter().collect();
    assert_eq!(input, decoded_str);
    println!("=== Step 4: Verified ===");
    println!("  Decoded: \"{}\" ✓", decoded_str);
}
