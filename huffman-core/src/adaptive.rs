//! # Adaptive Huffman Coding (Vitter's Algorithm)
//!
//! **Article Section:** *The Markov Bridge*
//!
//! Standard Huffman requires two passes: one to build the frequency table,
//! one to encode. Adaptive Huffman does it in a single pass — the tree
//! updates dynamically as each symbol is processed.
//!
//! Vitter's algorithm (1987) is the most efficient version. It maintains
//! the *sibling property*: nodes at each level are ordered by weight,
//! and swaps are performed to preserve this invariant after each update.
//!
//! ## Why This Matters
//!
//! Adaptive coding is the bridge between static compression and streaming.
//! It's also closer to how language models work: they update their
//! "understanding" (probability distribution) with each new token.
//!
//! ## TODO
//!
//! - [ ] `AdaptiveTree` — tree with sibling property tracking
//! - [ ] `AdaptiveEncoder` — streaming single-pass encoder
//! - [ ] `AdaptiveDecoder` — streaming single-pass decoder
//! - [ ] NYT (Not Yet Transmitted) node handling for new symbols

// TODO: implement Vitter's adaptive Huffman algorithm
