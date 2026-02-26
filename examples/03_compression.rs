//! # Example 03: File Compression
//!
//! **Pairs with article section:** *How It Actually Works*
//!
//! Run: `cargo run --example 03_compression`
//!
//! Compresses the test data files and reports compression ratios,
//! demonstrating that Huffman works well on structured data and
//! poorly on random data.

use huffman_core::entropy;
use huffman_core::frequency::FrequencyTable;
use huffman_core::tree::HuffmanTree;

fn compress_and_report(label: &str, data: &[u8]) {
    let freq = FrequencyTable::from_bytes(data);
    let tree = HuffmanTree::from_frequencies(&freq).unwrap();
    let (encoded, _padding) = huffman_core::codec::encode_bytes(data, &tree);

    let h = entropy::shannon_entropy(&freq);
    let ratio = encoded.len() as f64 / data.len() as f64;
    let theoretical = entropy::theoretical_min_bytes(&freq);

    println!("  {:<24} {:>8} bytes → {:>8} bytes  ({:.1}%)  H={:.3}  theoretical_min={} bytes",
        label,
        data.len(),
        encoded.len(),
        ratio * 100.0,
        h,
        theoretical,
    );

    // Verify roundtrip
    let decoded = huffman_core::codec::decode_bytes(&encoded, &tree, data.len()).unwrap();
    assert_eq!(data, decoded.as_slice(), "Roundtrip failed for {}", label);
}

fn main() {
    println!("=== Huffman Compression Ratios ===");
    println!();

    // English-like text
    let english = b"to be or not to be that is the question whether tis nobler \
                    in the mind to suffer the slings and arrows of outrageous fortune \
                    or to take arms against a sea of troubles and by opposing end them";
    compress_and_report("English text", english);

    // Highly repetitive
    let repetitive = "aaaaaaaaaa".repeat(100);
    compress_and_report("Highly repetitive", repetitive.as_bytes());

    // All unique bytes
    let uniform: Vec<u8> = (0..=255).collect();
    compress_and_report("All 256 byte values", &uniform);

    // Pseudo-random (incompressible)
    let random: Vec<u8> = (0..1000).map(|i| ((i * 7 + 13) % 256) as u8).collect();
    compress_and_report("Pseudo-random", &random);

    // Binary with structure (simulated executable-like)
    let mut binary = vec![0x00u8; 500];
    binary.extend_from_slice(&[0xFF; 200]);
    binary.extend_from_slice(&[0x90; 300]); // NOP sled
    compress_and_report("Structured binary", &binary);

    println!();
    println!("All roundtrips verified ✓");
}
