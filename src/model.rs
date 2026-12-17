//! Adaptive binary decisions for a `Method::Lz` frame's token stream
//! (`docs/adr/0088-token-symbols-code-through-the-binary-coder-version-25.md`):
//! [`Decisions`], a table of one [`Slots`] probability per decision, over
//! [`crate::coder::binary`]'s division-free coder.
//!
//! A token's flag, a length's or a distance's bucket and a rep slot are
//! symbols over small alphabets. Each codes as a short run of binary
//! decisions, one table slot a decision: a unary run for an alphabet of a
//! few symbols ([`Decisions::encode_unary`]), a [`TREE_BITS`]-deep tree for
//! the bucket alphabets ([`Decisions::encode_tree`]). A slot learns at
//! `1 / (count + 1.5)` down to the literal walk's counter limit, the one
//! rule [`Slots`] states, so no table here divides, scans or rescales.
//! Every slot starts at one half, so no decision is ever impossible to
//! code.

use crate::coder::binary::{BinaryDecoder, BinaryEncoder};
use crate::literal::bit_mix::Slots;

/// The depth of a symbol tree: it spans `1 << TREE_BITS` symbols, wide
/// enough for the widest bucket alphabet in use, [`crate::lz::Reach::Far`]'s
/// 24 distance buckets.
pub(crate) const TREE_BITS: u32 = 5;

/// The slots one symbol tree owns: a node per heap index, `1` at the root
/// and `2h + bit` below `h`. Index `0` is never read, so a tree's slots
/// start at a multiple of this.
pub(crate) const TREE_NODES: usize = 1 << TREE_BITS;

/// A table of adaptive binary decisions, addressed by slot.
///
/// The caller owns the layout: which slots form a unary run or a tree, and
/// which context each belongs to. A slot index past the table's length is
/// the caller's bug, never input, because every index is derived from a
/// fixed layout and a decoded symbol the caller has bounded.
#[derive(Debug)]
pub(crate) struct Decisions(Slots);

impl Decisions {
    /// A table of `slots` decisions at one half, or `Err` if the allocator
    /// refuses (hard rule 2, #453).
    pub(crate) fn try_new(slots: usize) -> Result<Self, std::collections::TryReserveError> {
        Slots::try_new(slots).map(Self)
    }

    /// Codes `bit` at `slot`'s probability, then teaches the slot.
    pub(crate) fn encode(&mut self, coder: &mut BinaryEncoder, slot: usize, bit: bool) {
        coder.encode(bit, self.0.probability_of_one(slot));
        self.0.update(slot, bit);
    }

    /// Inverse of [`Self::encode`]: the bit at `slot`, taught to the slot
    /// as the encoder did. Never panics on any `coder` state:
    /// [`BinaryDecoder::decode`] is total.
    #[must_use]
    pub(crate) fn decode(&mut self, coder: &mut BinaryDecoder<'_>, slot: usize) -> bool {
        let bit = coder.decode(self.0.probability_of_one(slot));
        self.0.update(slot, bit);
        bit
    }

    /// Codes `symbol`, at most `max`, as `symbol` ones and a zero, the zero
    /// left out at `max`: decision `i` is slot `base + i`, so a run owns
    /// `max` slots.
    ///
    /// # Panics
    ///
    /// Panics if `symbol > max`: the symbol is the encoder's own, never
    /// input.
    pub(crate) fn encode_unary(
        &mut self,
        coder: &mut BinaryEncoder,
        base: usize,
        symbol: usize,
        max: usize,
    ) {
        assert!(symbol <= max, "unary symbol {symbol} is past its max {max}");
        for step in 0..max {
            let more = symbol > step;
            self.encode(coder, base + step, more);
            if !more {
                break;
            }
        }
    }

    /// Inverse of [`Self::encode_unary`]: a symbol in `0..=max`, so a
    /// decoded value is always inside the alphabet, whatever the stream.
    #[must_use]
    pub(crate) fn decode_unary(
        &mut self,
        coder: &mut BinaryDecoder<'_>,
        base: usize,
        max: usize,
    ) -> usize {
        let mut symbol = 0;
        while symbol < max && self.decode(coder, base + symbol) {
            symbol += 1;
        }
        symbol
    }

    /// Codes `symbol` as [`TREE_BITS`] decisions, most significant bit
    /// first, down the tree whose [`TREE_NODES`] slots start at `base`.
    ///
    /// # Panics
    ///
    /// Panics if `symbol` is past the tree's `1 << TREE_BITS` leaves: the
    /// symbol is the encoder's own, never input.
    pub(crate) fn encode_tree(&mut self, coder: &mut BinaryEncoder, base: usize, symbol: usize) {
        assert!(
            symbol < TREE_NODES,
            "tree symbol {symbol} is past its {TREE_NODES} leaves"
        );
        let mut node = 1usize;
        for shift in (0..TREE_BITS).rev() {
            let bit = (symbol >> shift) & 1 == 1;
            self.encode(coder, base + node, bit);
            node = 2 * node + usize::from(bit);
        }
    }

    /// Inverse of [`Self::encode_tree`]: a symbol below `1 << TREE_BITS`.
    /// The caller bounds it by its alphabet, since a tree's leaves outnumber
    /// the symbols of every alphabet it codes.
    #[must_use]
    pub(crate) fn decode_tree(&mut self, coder: &mut BinaryDecoder<'_>, base: usize) -> usize {
        let mut node = 1usize;
        for _ in 0..TREE_BITS {
            node = 2 * node + usize::from(self.decode(coder, base + node));
        }
        node - TREE_NODES
    }
}

#[cfg(test)]
mod tests;

// Not under Miri: same rationale as `coder.rs`'s `mod proptests` header
// comment (interpretation cost, issue #456).
#[cfg(test)]
#[cfg(not(miri))]
mod proptests;
