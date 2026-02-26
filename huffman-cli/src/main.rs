//! # huffman-cli
//!
//! A command-line Huffman compression tool.
//!
//! ## Usage
//!
//! ```bash
//! # Compress a file
//! huffman compress input.txt -o output.huff
//!
//! # Decompress a file
//! huffman decompress output.huff -o restored.txt
//!
//! # Analyze a file (show entropy, frequency table, theoretical bounds)
//! huffman analyze input.txt
//!
//! # Compress from stdin
//! cat input.txt | huffman compress -o output.huff
//! ```

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

use huffman_core::entropy;
use huffman_core::frequency::FrequencyTable;
use huffman_core::tree::HuffmanTree;

// ---------------------------------------------------------------------------
// CLI definition
// ---------------------------------------------------------------------------

#[derive(Parser)]
#[command(
    name = "huffman",
    version,
    about = "Huffman coding — compress, decompress, and analyze files",
    long_about = "A pedagogical yet production-viable Huffman compression tool.\n\
                   Companion to the article: \"The 72-Year-Old Algorithm That Changed The World\""
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Compress a file using Huffman coding
    Compress {
        /// Input file (omit for stdin)
        input: Option<PathBuf>,

        /// Output file
        #[arg(short, long)]
        output: PathBuf,

        /// Show verbose stats after compression
        #[arg(short, long)]
        verbose: bool,
    },

    /// Decompress a .huff file
    Decompress {
        /// Input .huff file
        input: PathBuf,

        /// Output file
        #[arg(short, long)]
        output: PathBuf,
    },

    /// Analyze a file without compressing it
    ///
    /// Shows: frequency table, Shannon entropy, theoretical minimum size,
    /// Huffman average code length, efficiency, and compression ratio estimate.
    Analyze {
        /// Input file to analyze
        input: PathBuf,

        /// Show full frequency table (default: top 20 symbols)
        #[arg(long)]
        full: bool,
    },
}

// ---------------------------------------------------------------------------
// File format
// ---------------------------------------------------------------------------

/// Magic bytes identifying a huffman-rs compressed file.
const MAGIC: &[u8; 4] = b"HUFF";

/// File format version. Increment when the format changes.
const FORMAT_VERSION: u8 = 1;

/// File header layout:
///
/// | Offset | Size    | Field                              |
/// |--------|---------|------------------------------------|
/// | 0      | 4 bytes | Magic: "HUFF"                      |
/// | 4      | 1 byte  | Format version                     |
/// | 5      | 8 bytes | Original size (u64 LE)             |
/// | 13     | 1 byte  | Padding bits in last byte (0..7)   |
/// | 14     | 2 bytes | Number of unique symbols (u16 LE)  |
/// | 16     | N × 9   | Frequency table entries:            |
/// |        |         |   1 byte symbol + 8 bytes count LE  |
/// | 16+N×9 | ...     | Compressed data                     |

fn write_header(
    buf: &mut Vec<u8>,
    original_size: u64,
    padding_bits: u8,
    freq: &FrequencyTable<u8>,
) {
    buf.extend_from_slice(MAGIC);
    buf.push(FORMAT_VERSION);
    buf.extend_from_slice(&original_size.to_le_bytes());
    buf.push(padding_bits);

    let sorted = freq.sorted();
    let num_symbols = sorted.len() as u16;
    buf.extend_from_slice(&num_symbols.to_le_bytes());

    for (symbol, count) in &sorted {
        buf.push(*symbol);
        buf.extend_from_slice(&count.to_le_bytes());
    }
}

fn read_header(data: &[u8]) -> Result<(u64, u8, FrequencyTable<u8>, usize)> {
    anyhow::ensure!(data.len() >= 16, "File too small to be a valid .huff file");
    anyhow::ensure!(&data[0..4] == MAGIC, "Invalid magic bytes — not a .huff file");
    anyhow::ensure!(data[4] == FORMAT_VERSION, "Unsupported format version {}", data[4]);

    let original_size = u64::from_le_bytes(data[5..13].try_into()?);
    let padding_bits = data[13];
    let num_symbols = u16::from_le_bytes(data[14..16].try_into()?) as usize;

    let table_size = num_symbols * 9;
    anyhow::ensure!(
        data.len() >= 16 + table_size,
        "File truncated: expected {} bytes of frequency table",
        table_size
    );

    // Reconstruct frequency table.
    let mut symbols = Vec::with_capacity(num_symbols);
    for i in 0..num_symbols {
        let offset = 16 + i * 9;
        let symbol = data[offset];
        let count = u64::from_le_bytes(data[offset + 1..offset + 9].try_into()?);
        symbols.push((symbol, count));
    }

    let freq = FrequencyTable::from_symbols(
        symbols
            .iter()
            .flat_map(|(s, c)| std::iter::repeat(*s).take(*c as usize)),
    );

    let data_offset = 16 + table_size;
    Ok((original_size, padding_bits, freq, data_offset))
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

fn cmd_compress(input: Option<PathBuf>, output: PathBuf, verbose: bool) -> Result<()> {
    let data = match input {
        Some(path) => fs::read(&path).with_context(|| format!("reading {}", path.display()))?,
        None => {
            use std::io::Read;
            let mut buf = Vec::new();
            std::io::stdin().read_to_end(&mut buf)?;
            buf
        }
    };

    anyhow::ensure!(!data.is_empty(), "Input is empty — nothing to compress");

    let freq = FrequencyTable::from_bytes(&data);
    let tree = HuffmanTree::from_frequencies(&freq)?;
    let (compressed, padding) = huffman_core::codec::encode_bytes(&data, &tree);

    let mut output_buf = Vec::new();
    write_header(&mut output_buf, data.len() as u64, padding, &freq);
    output_buf.extend_from_slice(&compressed);

    fs::write(&output, &output_buf)
        .with_context(|| format!("writing {}", output.display()))?;

    if verbose {
        let ratio = output_buf.len() as f64 / data.len() as f64;
        let h = entropy::shannon_entropy(&freq);
        let avg = tree.avg_code_len(&freq);
        eprintln!("Original:    {} bytes", data.len());
        eprintln!("Compressed:  {} bytes ({:.1}%)", output_buf.len(), ratio * 100.0);
        eprintln!("Entropy:     {:.4} bits/symbol", h);
        eprintln!("Avg code:    {:.4} bits/symbol", avg);
        eprintln!("Efficiency:  {:.2}%", entropy::efficiency(&freq, avg) * 100.0);
    }

    Ok(())
}

fn cmd_decompress(input: PathBuf, output: PathBuf) -> Result<()> {
    let data = fs::read(&input).with_context(|| format!("reading {}", input.display()))?;
    let (original_size, _padding, freq, data_offset) = read_header(&data)?;

    let tree = HuffmanTree::from_frequencies(&freq)?;
    let decoded =
        huffman_core::codec::decode_bytes(&data[data_offset..], &tree, original_size as usize)?;

    fs::write(&output, &decoded).with_context(|| format!("writing {}", output.display()))?;

    eprintln!("Decompressed: {} bytes → {}", data.len(), decoded.len());
    Ok(())
}

fn cmd_analyze(input: PathBuf, full: bool) -> Result<()> {
    let data = fs::read(&input).with_context(|| format!("reading {}", input.display()))?;
    anyhow::ensure!(!data.is_empty(), "File is empty");

    let freq = FrequencyTable::from_bytes(&data);
    let tree = HuffmanTree::from_frequencies(&freq)?;
    let h = entropy::shannon_entropy(&freq);
    let avg = tree.avg_code_len(&freq);
    let eff = entropy::efficiency(&freq, avg);
    let theoretical_min = entropy::theoretical_min_bytes(&freq);

    println!("=== Huffman Analysis: {} ===", input.display());
    println!();
    println!("File size:        {} bytes", data.len());
    println!("Unique symbols:   {}", freq.unique_symbols());
    println!("Shannon entropy:  {:.4} bits/symbol", h);
    println!("Avg code length:  {:.4} bits/symbol", avg);
    println!("Redundancy:       {:.4} bits/symbol", entropy::redundancy(&freq, avg));
    println!("Efficiency:       {:.2}%", eff * 100.0);
    println!("Theoretical min:  {} bytes", theoretical_min);
    println!("Max code length:  {} bits", tree.max_code_len());
    println!();

    // Frequency table
    let sorted = freq.sorted();
    let show_count = if full { sorted.len() } else { sorted.len().min(20) };
    println!("--- Frequency Table (top {}) ---", show_count);
    println!("{:<8} {:<10} {:<10} {:<6}", "Symbol", "Count", "Prob", "Bits");

    for (sym, count) in sorted.iter().rev().take(show_count) {
        let p = *count as f64 / freq.total() as f64;
        let code = tree.code_for(sym);
        let code_len = code.map_or(0, |c| c.len);

        // Display printable ASCII nicely, hex for the rest.
        let sym_display = if sym.is_ascii_graphic() || *sym == b' ' {
            format!("'{}'", *sym as char)
        } else {
            format!("0x{:02X}", sym)
        };

        println!(
            "{:<8} {:<10} {:<10.6} {:<6}",
            sym_display, count, p, code_len
        );
    }

    if !full && sorted.len() > 20 {
        println!("... ({} more symbols, use --full to show all)", sorted.len() - 20);
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Compress { input, output, verbose } => cmd_compress(input, output, verbose),
        Commands::Decompress { input, output } => cmd_decompress(input, output),
        Commands::Analyze { input, full } => cmd_analyze(input, full),
    }
}
