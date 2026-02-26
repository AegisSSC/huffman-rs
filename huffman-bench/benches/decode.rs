//! # Decoding Throughput Benchmarks
//!
//! Measures MB/s decoding performance. Data is pre-encoded — this
//! isolates the decode path (tree walking for huffman-core,
//! fragment-based decoding for minimum_redundancy).

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use huffman_core::frequency::FrequencyTable;
use huffman_core::tree::HuffmanTree;
use minimum_redundancy::{BitsPerFragment, Coding};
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

fn bench_decode(c: &mut Criterion) {
    let mut group = c.benchmark_group("decode");

    for size in [1_000, 10_000, 100_000] {
        let data = generate_english_like(size);

        // Throughput is measured in terms of *decoded* bytes.
        group.throughput(Throughput::Bytes(size as u64));

        // --- huffman-core decoding ---
        let freq = FrequencyTable::from_bytes(&data);
        let tree = HuffmanTree::from_frequencies(&freq).unwrap();
        let (encoded, _padding) = huffman_core::codec::encode_bytes(&data, &tree);

        group.bench_with_input(
            BenchmarkId::new("huffman-core", size),
            &encoded,
            |b, encoded| {
                b.iter(|| {
                    huffman_core::codec::decode_bytes(black_box(encoded), &tree, size)
                        .unwrap()
                });
            },
        );

        // --- minimum_redundancy decoding ---
        // minimum_redundancy decodes one fragment at a time via a state machine.
        // We build the coding, encode with it, then benchmark decoding.
        let mut counts: HashMap<u8, u32> = HashMap::new();
        for &byte in &data {
            *counts.entry(byte).or_insert(0) += 1;
        }
        let coding = Coding::from_frequencies(BitsPerFragment(1), counts);

        // Encode with minimum_redundancy's codes for a fair comparison.
        let code_map = coding.codes_for_values();
        let mut encoded_bits: Vec<bool> = Vec::new();
        for &byte in &data {
            if let Some(code) = code_map.get(&byte) {
                for i in (0..code.len).rev() {
                    encoded_bits.push((code.content >> i) & 1 == 1);
                }
            }
        }

        group.bench_with_input(
            BenchmarkId::new("minimum_redundancy", size),
            &encoded_bits,
            |b, bits| {
                b.iter(|| {
                    let mut decoded = Vec::with_capacity(size);
                    let mut decoder = coding.decoder();
                    for &bit in black_box(bits) {
                        match decoder.consume(bit as u32) {
                            minimum_redundancy::DecodingResult::Value(v) => {
                                decoded.push(*v);
                                decoder = coding.decoder(); // reset for next symbol
                            }
                            minimum_redundancy::DecodingResult::Incomplete => {}
                            minimum_redundancy::DecodingResult::Invalid => {
                                panic!("Invaldi code encountered during decoding.")
                            }
                        }
                    }
                    black_box(decoded)
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_decode);
criterion_main!(benches);
