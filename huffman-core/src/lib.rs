//! # huffman-core
//!
//! A pedagogical yet production-viable Huffman coding library.
//!
//! This crate is the companion implementation for the article
//! *"The 72-Year-Old Algorithm That Changed The World"* from the
//! **ML in Plain Sight** series.
//!
//! ## Module Map (mirrors the article)
//!
//! | Module        | Article Section                        |
//! |---------------|----------------------------------------|
//! | `frequency`   | How It Actually Works                  |
//! | `tree`        | How It Actually Works                  |
//! | `codec`       | How It Actually Works                  |
//! | `canonical`   | How It Actually Works (serialization)  |
//! | `bitstream`   | (internal plumbing for codec)          |
//! | `entropy`     | Enter Shannon's Entropy                |
//! | `markov`      | The Markov Bridge                      |
//! | `adaptive`    | The Markov Bridge (Vitter's algorithm) |
//!
//! ## Quick Start
//!
//! ```rust
//! use huffman_core::{frequency::FrequencyTable, tree::HuffmanTree, codec};
//!
//! let data = b"abracadabra";
//! let freq = FrequencyTable::from_bytes(data);
//! let tree = HuffmanTree::from_frequencies(&freq);
//! let encoded = codec::encode(data, &tree);
//! let decoded = codec::decode(&encoded, &tree, data.len());
//! assert_eq!(data.to_vec(), decoded);
//! ```

pub mod frequency;
pub mod tree;
pub mod bitstream;
pub mod codec;
pub mod canonical;
pub mod entropy;
pub mod markov;
pub mod adaptive;

/// Common error type for the crate.
#[derive(Debug, thiserror::Error)]
pub enum HuffmanError {
    #[error("empty input: cannot build Huffman tree from zero symbols")]
    EmptyInput,

    #[error("decode error: unexpected end of bitstream")]
    UnexpectedEndOfStream,

    #[error("decode error: invalid code encountered")]
    InvalidCode,

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, HuffmanError>;
