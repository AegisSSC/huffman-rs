//! # Codec — Encode & Decode
//!
//! **Article Section:** *How It Actually Works*
//!
//! This module ties together the tree and bitstream to actually compress
//! and decompress data. The encode path looks up each byte's code and
//! writes it to a bitstream. The decode path walks the tree bit-by-bit
//! to recover original symbols.
//!
//! ## File Format (for the CLI)
//!
//! The codec itself is format-agnostic — it works on byte slices and
//! returns byte vectors. The CLI's file format (magic bytes, headers,
//! code table serialization) lives in `huffman-cli`, not here.

use std::collections::HashMap;
use std::hash::Hash;
use std::io::Cursor;

use crate::bitstream::{BitReader, BitWriter};
use crate::tree::{HuffmanCode, HuffmanNode, HuffmanTree};

/// Encode a slice of symbols into a compressed byte vector.
///
/// Returns `(compressed_bytes, padding_bits)` where `padding_bits` is the
/// number of trailing zero bits in the last byte (0..7).
///
/// ```rust
/// use huffman_core::frequency::FrequencyTable;
/// use huffman_core::tree::HuffmanTree;
/// use huffman_core::codec;
///
/// let data = b"abracadabra";
/// let freq = FrequencyTable::from_bytes(data);
/// let tree = HuffmanTree::from_frequencies(&freq).unwrap();
/// let (encoded, padding) = codec::encode_bytes(data, &tree);
///
/// // Compressed should be smaller than the original
/// assert!(encoded.len() <= data.len());
/// ```
pub fn encode_bytes(data: &[u8], tree: &HuffmanTree<u8>) -> (Vec<u8>, u8) {
    // Build a lookup table for O(1) encoding.
    let mut lookup = [const{None}; 256];
    for (sym, code) in tree.code_table() {
        lookup[*sym as usize] = Some(code.clone());
    }

    let mut output = Vec::new();
    let mut writer = BitWriter::new(&mut output);

    for &byte in data {
        if let Some(ref code) = lookup[byte as usize] {
            writer.write_bits(code.bits, code.len).unwrap();
        }
    }

    let padding = writer.flush_with_padding().unwrap();
    (output, padding)
}

/// Generic encode for any symbol type.
pub fn encode<T: Clone + Ord + Hash + Eq>(
    symbols: &[T],
    tree: &HuffmanTree<T>,
) -> (Vec<u8>, u8) {
    let lookup: HashMap<&T, &HuffmanCode> = tree
        .code_table()
        .iter()
        .map(|(s, c)| (s, c))
        .collect();

    let mut output = Vec::new();
    let mut writer = BitWriter::new(&mut output);

    for sym in symbols {
        if let Some(code) = lookup.get(sym) {
            writer.write_bits(code.bits, code.len).unwrap();
        }
    }

    let padding = writer.flush_with_padding().unwrap();
    (output, padding)
}

/// Decode compressed bytes back into the original byte sequence.
///
/// `original_len` is the number of symbols to decode (needed because the
/// last byte may contain padding bits).
pub fn decode_bytes(
    compressed: &[u8],
    tree: &HuffmanTree<u8>,
    original_len: usize,
) -> crate::Result<Vec<u8>> {
    let mut reader = BitReader::new(Cursor::new(compressed));
    let mut output = Vec::with_capacity(original_len);

    for _ in 0..original_len {
        let symbol = decode_one_symbol(&mut reader, &tree.root)?;
        output.push(symbol);
    }

    Ok(output)
}

/// Generic decode for any symbol type.
pub fn decode<T: Clone>(
    compressed: &[u8],
    tree: &HuffmanTree<T>,
    original_len: usize,
) -> crate::Result<Vec<T>> {
    let mut reader = BitReader::new(Cursor::new(compressed));
    let mut output = Vec::with_capacity(original_len);

    for _ in 0..original_len {
        let symbol = decode_one_symbol(&mut reader, &tree.root)?;
        output.push(symbol);
    }

    Ok(output)
}

/// Walk the tree from root to leaf, consuming one bit per edge.
fn decode_one_symbol<T: Clone, R: std::io::Read>(
    reader: &mut BitReader<R>,
    root: &HuffmanNode<T>,
) -> crate::Result<T> {
    let mut current = root;
    loop {
        match current {
            HuffmanNode::Leaf { symbol, .. } => return Ok(symbol.clone()),
            HuffmanNode::Internal { left, right, .. } => {
                match reader.read_bit().map_err(crate::HuffmanError::Io)? {
                    Some(false) => current = left,
                    Some(true) => current = right,
                    None => return Err(crate::HuffmanError::UnexpectedEndOfStream),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frequency::FrequencyTable;
    use crate::tree::HuffmanTree;

    #[test]
    fn roundtrip_abracadabra() {
        let data = b"abracadabra";
        let freq = FrequencyTable::from_bytes(data);
        let tree = HuffmanTree::from_frequencies(&freq).unwrap();

        let (encoded, _padding) = encode_bytes(data, &tree);
        let decoded = decode_bytes(&encoded, &tree, data.len()).unwrap();

        assert_eq!(data.to_vec(), decoded);
    }

    #[test]
    fn roundtrip_single_byte_repeated() {
        let data = vec![0xAA; 1000];
        let freq = FrequencyTable::from_bytes(&data);
        let tree = HuffmanTree::from_frequencies(&freq).unwrap();

        let (encoded, _) = encode_bytes(&data, &tree);
        let decoded = decode_bytes(&encoded, &tree, data.len()).unwrap();

        assert_eq!(data, decoded);
    }

    #[test]
    fn roundtrip_all_byte_values() {
        let data: Vec<u8> = (0..=255).collect();
        let freq = FrequencyTable::from_bytes(&data);
        let tree = HuffmanTree::from_frequencies(&freq).unwrap();

        let (encoded, _) = encode_bytes(&data, &tree);
        let decoded = decode_bytes(&encoded, &tree, data.len()).unwrap();

        assert_eq!(data, decoded);
    }

    #[test]
    fn compression_ratio_skewed_input() {
        // Heavily skewed input should compress well.
        let mut data = vec![b'a'; 900];
        data.extend_from_slice(&[b'b'; 50]);
        data.extend_from_slice(&[b'c'; 30]);
        data.extend_from_slice(&[b'd'; 20]);

        let freq = FrequencyTable::from_bytes(&data);
        let tree = HuffmanTree::from_frequencies(&freq).unwrap();
        let (encoded, _) = encode_bytes(&data, &tree);

        let ratio = encoded.len() as f64 / data.len() as f64;
        assert!(
            ratio < 0.5,
            "Expected significant compression for skewed input, got ratio {}",
            ratio
        );
    }
}
