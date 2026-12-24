//! The binary tree a literal walk descends to pin down one byte: 8 top-down
//! decisions, each splitting the candidate range `[lo, hi)` at its midpoint
//! and resolving whether the byte lies in the upper half
//! (`research/JOURNAL.md` S1-P1). [`crate::literal::bit_mix::BitMix::walk`]
//! walks it by heap index, one adaptive slot per internal node.

/// Byte alphabet the tree's leaves span.
pub(crate) const ALPHABET: usize = 256;

/// `log2(ALPHABET)`: number of binary decisions that pin down one
/// symbol out of 256.
const LEVELS: u32 = 8;

/// One slot per internal node of the depth-`LEVELS` tree: `2^LEVELS - 1`.
/// A node at heap index `h`, `1` at the root and `2h + bit` below `h`, is
/// slot `h - 1`, so every root-to-leaf path visits `LEVELS` distinct slots.
pub(crate) const NODES: usize = (1 << LEVELS) - 1;

const _: () = assert!(
    NODES == ALPHABET - 1,
    "a full binary tree over the alphabet has one internal node fewer than leaves"
);
