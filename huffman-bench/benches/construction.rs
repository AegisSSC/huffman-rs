//! # Construction Benchmarks
//!
//! Measures how fast each implementation builds its code table from a
//! frequency distribution. This is where `minimum_redundancy` should
//! have an edge — it avoids building an explicit tree.

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use huffman_core::frequency::FrequencyTable;
use huffman_core::tree::HuffmanTree;
use minimum_redundancy::{BitsPerFragment, Coding};
use std::collections::HashMap;

/// Generate test data with a given distribution shape.
fn generate_english_like(size: usize) -> Vec<u8> {
    // Rough English letter frequency distribution.
    // This gives a realistic, non-uniform byte distribution.
    use rand::distributions::{Distribution, WeightedIndex};
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let weights: Vec<(u8, u32)> = vec![
        (b'e', 127), (b't', 91), (b'a', 82), (b'o', 75), (b'i', 70),
        (b'n', 67), (b's', 63), (b'h', 61), (b'r', 60), (b'd', 43),
        (b'l', 40), (b'c', 28), (b'u', 28), (b'm', 24), (b'w', 24),
        (b'f', 22), (b'g', 20), (b'y', 20), (b'p', 19), (b'b', 15),
        (b'v', 10), (b'k', 8),  (b'j', 2),  (b'x', 2),  (b'q', 1),
        (b'z', 1),  (b' ', 180),
    ];

    let dist = WeightedIndex::new(weights.iter().map(|&(_, w)| w)).unwrap();
    let mut rng = StdRng::seed_from_u64(42); // deterministic

    (0..size).map(|_| weights[dist.sample(&mut rng)].0).collect()
}

fn bench_construction(c: &mut Criterion) {
    let mut group = c.benchmark_group("construction");

    for size in [1_000, 10_000, 100_000, 1_000_000] {
        let data = generate_english_like(size);

        // --- huffman-core ---
        group.bench_with_input(
            BenchmarkId::new("huffman-core", size),
            &data,
            |b, data| {
                b.iter(|| {
                    let freq = FrequencyTable::from_bytes(black_box(data));
                    let _tree = HuffmanTree::from_frequencies(&freq).unwrap();
                });
            },
        );

        // --- minimum_redundancy ---
        group.bench_with_input(
            BenchmarkId::new("minimum_redundancy", size),
            &data,
            |b, data| {
                b.iter(|| {
                    // Build a HashMap<u8, u32> frequency table (what minimum_redundancy expects).
                    let mut counts: HashMap<u8, u32> = HashMap::new();
                    for &byte in black_box(data) {
                        *counts.entry(byte).or_insert(0) += 1;
                    }
                    let _coding = Coding::from_frequencies(BitsPerFragment(1), counts);
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_construction);
criterion_main!(benches);
