//! The state every literal model reads: [`Context`], advanced alike by an
//! encode and a decode pass over one token stream, and the mixing-weight
//! key [`bit_mix::BitMix`] selects a weight vector by.
//!
//! Every literal codes through [`bit_mix::BitMix`]: a `Method::Lz` frame's
//! since version 23 (ADR-0085), a `Method::Cm` frame's walk since version
//! 30 (ADR-0094). The six-expert model both replaced left main with issue
//! #2260 (`research/JOURNAL.md` S2-A212).

/// Width of a byte's high nibble, the part of the previous byte the weight
/// key reads.
const NIBBLE_BITS: u32 = 4;

/// Values of a byte's high nibble.
const NIBBLES: usize = 1 << NIBBLE_BITS;

/// Number of distinct mixing-weight keys: one per `(prev-byte nibble,
/// after-copy)` pair.
const WEIGHT_CONTEXTS: usize = NIBBLES * 2;

/// Per-byte modeling context a literal model reads at this position: the
/// previous two bytes (`0` before the start of output) and whether the
/// previous token was a copy (LZ match or rep) rather than a literal.
///
/// [`Self::after_literal`]/[`Self::after_copy`] compute the next context,
/// so an encode pass and a decode pass over the same token stream share one
/// update rule instead of two copies that could drift apart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Context {
    /// The byte immediately before this one, or `0` at the start of
    /// output.
    pub prev1: u8,
    /// The byte two before this one, or `0` near the start of output.
    pub prev2: u8,
    /// Whether the token immediately before this byte was a copy (match
    /// or rep) rather than a literal.
    pub after_copy: bool,
}

impl Context {
    /// The context for the byte after `byte` was coded as a literal.
    #[must_use]
    pub fn after_literal(self, byte: u8) -> Self {
        Self {
            prev1: byte,
            prev2: self.prev1,
            after_copy: false,
        }
    }

    /// The context for the byte after a copy (match or rep) token that
    /// replayed `bytes`. Reads at most the last two of them, so a long copy
    /// costs no more than a short one.
    #[must_use]
    pub fn after_copy(self, bytes: &[u8]) -> Self {
        let (prev1, prev2) = match *bytes {
            [] => (self.prev1, self.prev2),
            [only] => (only, self.prev1),
            [.., second_last, last] => (last, second_last),
        };
        Self {
            prev1,
            prev2,
            after_copy: true,
        }
    }
}

/// The mixing-weight key, in `0..WEIGHT_CONTEXTS`: the previous byte's high
/// nibble and whether a copy preceded this byte.
fn weight_index(context: Context) -> usize {
    usize::from(context.prev1 >> NIBBLE_BITS) | (usize::from(context.after_copy) * NIBBLES)
}

/// One gradient step of a logistic mixer's weight vector for a single
/// bit-tree node: the node's error, target bit minus the pre-refine mix
/// `p`, nudges each weight by `rate` scaled by that weight's own stretched
/// input. [`crate::cm_path::CmPath::walk`]'s mixer learns by it; split out
/// so the arithmetic is checkable against directly-chosen values,
/// independent of the walk's chained state.
pub(crate) fn logistic_gradient_step<const N: usize>(
    weights: &mut [f64; N],
    stretched: &[f64; N],
    rate: f64,
    bit: bool,
    p: f64,
) {
    let error = f64::from(u8::from(bit)) - p;
    for (weight, &s) in weights.iter_mut().zip(stretched) {
        *weight += rate * error * s;
    }
}

pub mod bit_mix;

#[cfg(test)]
mod tests;
