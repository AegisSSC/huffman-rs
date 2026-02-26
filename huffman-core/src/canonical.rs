//! # Canonical Huffman Codes
//!
//! **Article Section:** *How It Actually Works (serialization)*
//!
//! A regular Huffman tree can assign different bit patterns depending on
//! tiebreaking during construction. A *canonical* Huffman code normalizes
//! this: given the same set of code lengths, it assigns codes in a
//! deterministic, lexicographic way.
//!
//! This matters for the CLI because:
//! - We only need to store code *lengths* in the file header (not full codes)
//! - The decoder can reconstruct the exact same code table from just the lengths
//! - This is how DEFLATE, JPEG, and most real formats do it
//!
//! ## TODO
//!
//! - [ ] `from_code_lengths()` — reconstruct codes from lengths
//! - [ ] `to_code_lengths()` — extract lengths from a HuffmanTree
//! - [ ] Serialization/deserialization of the length table

// TODO: implement canonical Huffman encoding
// This is intentionally left as a stub — it's a natural extension point
// and makes a good "exercise for the reader" in the article.
