//! # Roundtrip Benchmarks
//!
//! Full compress → decompress cycle. This is the most realistic benchmark:
//! it measures what users actually experience.

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use huffman_core::frequency::FrequencyTable;
use huffman_core::tree::HuffmanTree;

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

fn bench_roundtrip(c: &mut Criterion) {
    let mut group = c.benchmark_group("roundtrip");

    for size in [1_000, 10_000, 100_000, 1_000_000] {
        let data = generate_english_like(size);
        group.throughput(Throughput::Bytes(size as u64));

        group.bench_with_input(
            BenchmarkId::new("huffman-core", size),
            &data,
            |b, data| {
                b.iter(|| {
                    let freq = FrequencyTable::from_bytes(black_box(data));
                    let tree = HuffmanTree::from_frequencies(&freq).unwrap();
                    let (encoded, _padding) = huffman_core::codec::encode_bytes(data, &tree);
                    let decoded =
                        huffman_core::codec::decode_bytes(&encoded, &tree, data.len()).unwrap();
                    black_box(decoded)
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_roundtrip);
criterion_main!(benches);
