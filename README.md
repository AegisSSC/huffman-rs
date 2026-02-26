# huffman-rs

A pedagogical yet production-viable Huffman coding implementation in Rust.

Companion project for the article **"The 72-Year-Old Algorithm That Changed The World"** from the [ML in Plain Sight]() series.

## Project Structure

```
huffman-rs/
├── huffman-core/       # Library — the algorithm, heavily commented
├── huffman-cli/        # Binary — a real compression tool
├── huffman-bench/      # Benchmarks — vs minimum_redundancy crate
├── examples/           # Article walkthrough companions
└── testdata/           # Sample files
```

### Two Purposes

1. **Walkthrough** — Each module in `huffman-core` maps to a section of the article.
   The examples in `examples/` are numbered to match. Read the article, run the code.

2. **Real tool** — `huffman-cli` is a functioning compression utility you can
   install and use. It compresses, decompresses, and analyzes files.

## Quick Start

```bash
# Run the article walkthrough examples
cargo run --example 01_abracadabra
cargo run --example 02_entropy
cargo run --example 03_compression

# Use the CLI tool
cargo run -p huffman-cli -- compress testdata/english_sample.txt -o out.huff -v
cargo run -p huffman-cli -- decompress out.huff -o restored.txt
cargo run -p huffman-cli -- analyze testdata/english_sample.txt

# Run benchmarks (vs minimum_redundancy)
cargo bench -p huffman-bench
```

## Module → Article Map

| Module               | Article Section                          | Status |
|----------------------|------------------------------------------|--------|
| `frequency.rs`       | How It Actually Works                    | ✅     |
| `tree.rs`            | How It Actually Works                    | ✅     |
| `bitstream.rs`       | How It Actually Works (internal)         | ✅     |
| `codec.rs`           | How It Actually Works                    | ✅     |
| `canonical.rs`       | How It Actually Works (serialization)    | 🔲     |
| `entropy.rs`         | Why It Works — Enter Shannon's Entropy   | ✅     |
| `markov.rs`          | The Markov Bridge                        | 🔲     |
| `adaptive.rs`        | The Markov Bridge (Vitter's algorithm)   | 🔲     |

## Benchmarks

The `huffman-bench` crate compares this implementation against
[`minimum_redundancy`](https://crates.io/crates/minimum_redundancy), the most
optimized Huffman crate in the Rust ecosystem (backed by academic publication).

Benchmark axes:
- **Construction** — building the code table from frequencies
- **Encoding** — throughput in MB/s
- **Decoding** — throughput in MB/s
- **Roundtrip** — full compress → decompress cycle

This isn't about "beating" `minimum_redundancy` — their treeless canonical
approach is specifically optimized for speed and memory. This implementation
*explicitly builds the tree* because that's the pedagogical point. The
benchmark proves it's production-viable despite the teaching-first design.

```bash
# Run all benchmarks
cargo bench -p huffman-bench

# Run a specific benchmark
cargo bench -p huffman-bench -- construction

# Generate HTML report
cargo bench -p huffman-bench -- --output-format html
```

## License

MIT OR Apache-2.0
