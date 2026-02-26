//! # Markov Chain Context Modeling
//!
//! **Article Section:** *The Markov Bridge*
//!
//! Basic Huffman coding treats each symbol as independent. But real data
//! (especially text) has *structure*: after 'q', you almost always see 'u'.
//! After "th", you usually see 'e', 'a', or 'i'.
//!
//! A Markov model captures these dependencies by maintaining a separate
//! frequency table for each *context* (the preceding N symbols).
//!
//! - Order-0: no context (standard Huffman)
//! - Order-1: previous 1 symbol → 256 possible frequency tables for bytes
//! - Order-N: previous N symbols → 256^N possible tables (explodes fast)
//!
//! This module implements order-1 and order-2 context models that can feed
//! into the Huffman encoder for context-dependent compression.
//!
//! ## The ML Connection
//!
//! This is where compression meets language modeling. A Markov chain that
//! predicts the next symbol given context is *exactly* what a language model
//! does — just with a very simple model class. The jump from here to GPT
//! is "replace the Markov chain with a neural network."
//!
//! ## TODO
//!
//! - [ ] `MarkovModel<const ORDER: usize>` — generic over context order
//! - [ ] `transition_matrix()` — build the NxN transition probability matrix
//! - [ ] `context_frequencies()` — per-context frequency tables for Huffman
//! - [ ] `compress_with_context()` — encode using context-dependent codes
//! - [ ] Comparison benchmark: order-0 vs order-1 vs order-2 on English text

// TODO: implement Markov context modeling
