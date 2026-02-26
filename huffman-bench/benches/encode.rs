//! # Encoding Throughput Benchmarks
//!
//! Measures MB/s encoding performance. The frequency table and tree are
//! pre-built — this isolates the encoding path.

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use huffman_core::frequency::FrequencyTable;
use huffman_core::tree::HuffmanTree;
use minimum_redundancy::{BitsPerFragment, Coding, Code};
use std::collections::HashMap;

fn generate_english_like(size: usize) -> Vec<u8> {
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
    let mut rng = StdRng::seed_from_u64(42);
    (0..size).map(|_| weights[dist.sample(&mut rng)].0).collect()
}

fn bench_encode(c: &mut Criterion) {
    let mut group = c.benchmark_group("encode");

    for size in [1_000, 10_000, 100_000, 1_000_000] {
        let data = generate_english_like(size);

        group.throughput(Throughput::Bytes(size as u64));

        // --- huffman-core encoding ---
        let freq = FrequencyTable::from_bytes(&data);
        let tree = HuffmanTree::from_frequencies(&freq).unwrap();

        group.bench_with_input(
            BenchmarkId::new("huffman-core", size),
            &data,
            |b, data| {
                b.iter(|| {
                    huffman_core::codec::encode_bytes(black_box(data), &tree)
                });
            },
        );

        // --- minimum_redundancy encoding ---
        // minimum_redundancy gives us codes; we simulate an encoding loop
        // to measure equivalent throughput.
        let mut counts: HashMap<u8, u32> = HashMap::new();
        for &byte in &data {
            *counts.entry(byte).or_insert(0) += 1;
        }
        let coding = Coding::from_frequencies(BitsPerFragment(1), counts);
        let code_map: HashMap<u8, Code> = coding.codes_for_values();

        group.bench_with_input(
            BenchmarkId::new("minimum_redundancy", size),
            &data,
            |b, data| {
                b.iter(|| {
                    // Simulate encoding: look up each byte's code and accumulate bits.
                    // minimum_redundancy doesn't provide a bitstream writer, so we
                    // measure the lookup + bit accumulation cost.
                    let mut total_bits: u64 = 0;
                    for &byte in black_box(data) {
                        if let Some(code) = code_map.get(&byte) {
                            total_bits += code.len as u64;
                        }
                    }
                    black_box(total_bits)
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_encode);
criterion_main!(benches);
