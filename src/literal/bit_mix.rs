//! Charter #1922's literal coder class (b): two bit-level
//! experts mixed in the logit domain, lpaq1's shape cut to two small
//! contexts (`research/JOURNAL.md` S2-A159). Version 26 dropped the APM
//! and the alignment expert for decode speed (`research/JOURNAL.md`
//! S2-A190).
//!
//! ```text
//!   order 1: previous byte, node ─── p ─┐ stretch; weighted sum with the
//!   byte two back, node ──────────── p ─┤ bias, weights selected by depth
//!                         bias 1/4 ─────┘ and weight key;
//!                                         squash ─> p ─> coder
//! ```
//!
//! Each expert is an adaptive probability per bit-tree node of its key,
//! lpaq1's `StateMap` rule, no hashing: every key is a byte, so the two
//! tables hold 512 keys of 255 nodes. Per byte the walk reads eight slots
//! per expert and builds no per-symbol table.
//!
//! The walk is integer arithmetic, lpaq1's fixed point: a slot's
//! probability, the stretch the mixer reads, its weights and dot, and the
//! squashed and coded probability are integers, and the coded probability
//! reaches the coder as one, in [`crate::coder::binary`]'s fixed point. Float-to-integer conversions
//! and their saturation were most of the walk's instructions
//! (`research/JOURNAL.md` S2-A168), and a float hand-off cost the coder a
//! conversion and a rounding a bit (`research/JOURNAL.md` S2-A173). [`stretch`]
//! and [`squash`] are table lookups, built once per process from
//! `crate::logistic`'s series and rounded to the fixed point
//! (`research/JOURNAL.md` S2-A160).
//!
//! Every `Method::Lz` frame's literals code through it since version 23
//! (ADR-0085); `mothergod_bench` prices [`BitMix::walk`] against
//! [`super::Literal::walk_logit_sse`] on the literal stream. The tables come from [`crate::logistic`]'s vendored
//! [`stretch`] and [`squash`], never libm (ADR-0024), and the walk is
//! integer operations and one exact division by a power of two, so the
//! walk an encoder and a decoder run is bit-identical.

use super::{Context, WEIGHT_CONTEXTS, clamp_probability, weight_index};
use crate::bittree::{self, SSE_CONTEXTS};
use crate::cm_path::COUNTER_LIMIT;
use crate::logistic::{squash, stretch};
use crate::sse::MIN_PROBABILITY;
use std::sync::LazyLock;

/// The experts, in mixer order: order 1, the byte two back.
const EXPERTS: usize = 2;

/// Mixer inputs: each expert's stretch, then [`BIAS`].
const INPUTS: usize = EXPERTS + 1;

/// Bit-tree depths, the first half of a weight set's key.
const DEPTHS: usize = 8;

/// Keys of the two byte-keyed experts.
const BYTE_KEYS: usize = 256;

/// Fraction bits of a fixed-point stretch: the mixer's inputs and its dot.
const STRETCH_BITS: u32 = 8;

/// Fraction bits of a fixed-point mixer weight.
const WEIGHT_BITS: u32 = 16;

/// Fraction bits of a fixed-point probability: the squash table's entries
/// and the coded probability, which the coder reads in its own unit, so
/// the two are one constant.
const UNIT_BITS: u32 = crate::coder::binary::PROBABILITY_BITS;

/// One in fixed-point probability units.
const UNIT: i64 = 1 << UNIT_BITS;

/// [`clamp_probability`]'s floor in fixed-point probability units, exact:
/// the floor is `2^-12`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "2^24 is exact in f64, and MIN_PROBABILITY * 2^24 is 4096, exact"
)]
const MIN_UNITS: i64 = (MIN_PROBABILITY * (1u64 << UNIT_BITS) as f64) as i64;

/// [`clamp_probability`]'s ceiling in fixed-point probability units.
const MAX_UNITS: i64 = UNIT - MIN_UNITS;

/// The mixer's constant input, one quarter in fixed-point stretch units,
/// so each weight set learns an offset.
const BIAS: i32 = 1 << (STRETCH_BITS - 2);

/// Every weight's starting value, 0.2 in fixed-point weight units,
/// truncated; 0.3 and 0.5 priced higher on train (`research/JOURNAL.md`
/// S2-A159).
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "2^16 is exact in f64, and 0.2 * 2^16 is about 13107"
)]
const INITIAL_WEIGHT: i32 = (0.2 * (1u64 << WEIGHT_BITS) as f64) as i32;

/// The mixer's gradient step, per unit of error and of input: 0.01 and
/// 0.02 priced higher on train.
const MIXER_RATE: f64 = 0.04;

/// Fraction bits of the mixer's fixed-point error.
const ERROR_BITS: u32 = 10;

/// Shift of the mixer's error from probability units.
const MIXER_K_BITS: u32 = 30;

/// [`MIXER_RATE`] carried from probability units to the error's, scaled by
/// `2^MIXER_K_BITS`, truncated.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "2^24 is exact in f64, and 0.04 * 2^24 is about 671089"
)]
const MIXER_K: i64 =
    (MIXER_RATE * (1u64 << (MIXER_K_BITS + STRETCH_BITS + ERROR_BITS - UNIT_BITS)) as f64) as i64;

/// Half the squash table's span, nine units of stretch in fixed point:
/// past it the coded probability sits on its clamp either way.
const SQUASH_HALF: i64 = 9 << STRETCH_BITS;

/// Entries of the stretch table's `[0, 1]` domain, lpaq1's 12 bits.
const STRETCH_STEPS: u32 = 4096;

/// `p` in fixed-point probability units, rounded.
#[allow(
    clippy::cast_possible_truncation,
    reason = "p is in [0, 1], so p * 2^24 fits i32"
)]
fn to_units(p: f64) -> i32 {
    (p * f64::from(1u32 << UNIT_BITS)).round() as i32
}

/// `x`, a fixed-point stretch, as a real.
#[allow(
    clippy::cast_precision_loss,
    reason = "every stretch a table is built at is below 2^12 in magnitude"
)]
fn from_stretch(x: i64) -> f64 {
    x as f64 / f64::from(1u32 << STRETCH_BITS)
}

/// Entries of the squash table: its span, `2 * SQUASH_HALF`.
const SQUASH_LEN: usize = 2 * (9 << STRETCH_BITS);

#[allow(
    clippy::cast_possible_wrap,
    reason = "SQUASH_LEN is 4608, far below i64::MAX"
)]
const _: () = assert!(
    SQUASH_LEN as i64 == 2 * SQUASH_HALF,
    "the squash table spans exactly [-SQUASH_HALF, SQUASH_HALF)"
);

/// The two lookup tables every [`BitMix`] reads. They are functions of
/// constants alone, so one copy serves the process: building them costs
/// two transcendental calls an entry, which a 180-byte frame paid per
/// model, more than the rest of the model's construction
/// (`research/JOURNAL.md` S2-A199).
///
/// Invariant: held inline in [`TABLES`], never behind an allocation, so the
/// decoder's first model build has no allocation to refuse (hard rule 2).
#[derive(Debug)]
struct Tables {
    /// [`stretch`] at each multiple of `1 / STRETCH_STEPS`, clamped like every
    /// coded probability, in fixed-point stretch units, rounded.
    stretch: [i32; STRETCH_STEPS as usize + 1],
    /// [`squash`] at each fixed-point stretch in `[-SQUASH_HALF,
    /// SQUASH_HALF)`, clamped like every coded probability, in fixed-point
    /// probability units.
    squash: [i32; SQUASH_LEN],
}

impl Tables {
    #[allow(
        clippy::large_stack_arrays,
        reason = "two 18 KiB arrays built once into a static; heap would put an allocation the decoder cannot refuse gracefully ahead of its first model"
    )]
    fn build() -> Self {
        let mut stretch_table = [0; STRETCH_STEPS as usize + 1];
        for (i, entry) in (0..=STRETCH_STEPS).zip(&mut stretch_table) {
            let p = f64::from(i) / f64::from(STRETCH_STEPS);
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a clamped stretch times 2^8 is within +-2200"
            )]
            let value =
                (stretch(clamp_probability(p)) * f64::from(1u32 << STRETCH_BITS)).round() as i32;
            *entry = value;
        }
        let mut squash_table = [0; SQUASH_LEN];
        for (x, entry) in (-SQUASH_HALF..SQUASH_HALF).zip(&mut squash_table) {
            *entry = to_units(clamp_probability(squash(from_stretch(x))));
        }
        Self {
            stretch: stretch_table,
            squash: squash_table,
        }
    }
}

/// The process's one [`Tables`], built by the first model to walk or be
/// built.
static TABLES: LazyLock<Tables> = LazyLock::new(Tables::build);

/// The squash table's index of a fixed-point `dot`, clamped into the
/// table.
///
/// `#[inline]` here and on every helper the walk calls: a builder of
/// [`BitMix::walk`] in another crate sees a non-generic helper as a call,
/// and this walk makes each of them per bit (`research/JOURNAL.md`
/// S2-A164).
#[inline]
fn squash_index(dot: i64) -> usize {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the clamped dot plus SQUASH_HALF is in [0, 2 * SQUASH_HALF)"
    )]
    let index = (dot.clamp(-SQUASH_HALF, SQUASH_HALF - 1) + SQUASH_HALF) as usize;
    index
}

/// Fraction bits of a [`Slots`] probability, lpaq1's `StateMap` width.
const PROBABILITY_BITS: u32 = 22;

/// Low bits of a slot holding its update count.
const COUNT_BITS: u32 = 10;

const _: () = assert!(
    (COUNTER_LIMIT as u32) < 1 << COUNT_BITS,
    "a count at the limit fits its field"
);

const _: () = assert!(
    PROBABILITY_BITS <= UNIT_BITS,
    "a slot's probability widens to the coder's fixed point by a left shift"
);

/// Fraction bits of a [`RECIPROCALS`] entry.
const RECIPROCAL_BITS: u32 = 24;

/// `2^RECIPROCAL_BITS / (count + 1.5)` rounded, per count: a slot moves
/// this share of the way to the bit, `cm_path::Counter`'s rule in
/// integers.
const RECIPROCALS: [i64; 1 << COUNT_BITS] = {
    let mut table = [0; 1 << COUNT_BITS];
    let mut count = 0;
    while count < table.len() {
        #[allow(clippy::cast_possible_wrap, reason = "count is below 2^10")]
        let halves = 2 * count as i64 + 3;
        table[count] = ((1 << (RECIPROCAL_BITS + 1)) + halves / 2) / halves;
        count += 1;
    }
    table
};

/// An expert's adaptive bit probabilities, one `u32` a slot: the
/// probability in the high [`PROBABILITY_BITS`], the count in the low
/// [`COUNT_BITS`], lpaq1's `StateMap` entry. No float touches a slot: the
/// stretch table is indexed by a shift of it. The token stream's decisions
/// are slots too ([`crate::model::Decisions`]), so a rate change here moves
/// both.
#[derive(Debug, Clone)]
pub(crate) struct Slots(Vec<u32>);

impl Slots {
    /// Probability one half, count zero.
    const FRESH: u32 = 1 << 31;

    pub(crate) fn try_new(slots: usize) -> Result<Self, std::collections::TryReserveError> {
        crate::try_filled_vec(slots, Self::FRESH).map(Self)
    }

    /// The stretch table index of the slot's probability, rounded to the
    /// nearest `1 / STRETCH_STEPS`: at most `STRETCH_STEPS`.
    #[inline]
    fn stretch_index(&self, slot: usize) -> usize {
        let shift = PROBABILITY_BITS - STRETCH_STEPS.trailing_zeros();
        (((self.0[slot] >> COUNT_BITS) + (1 << (shift - 1))) >> shift) as usize
    }

    /// The probability that the slot's next bit is `1`, in
    /// [`crate::coder::binary::PROBABILITY_BITS`] fixed point.
    #[inline]
    pub(crate) fn probability_of_one(&self, slot: usize) -> u32 {
        (self.0[slot] >> COUNT_BITS) << (UNIT_BITS - PROBABILITY_BITS)
    }

    /// Moves the slot `1 / (count + 1.5)` of the way to `bit`, rounding
    /// the step toward minus infinity, and counts the update up to
    /// [`COUNTER_LIMIT`].
    #[inline]
    pub(crate) fn update(&mut self, slot: usize, bit: bool) {
        let value = self.0[slot];
        let count = value % (1 << COUNT_BITS);
        let p = i64::from(value >> COUNT_BITS);
        let target = if bit { (1 << PROBABILITY_BITS) - 1 } else { 0 };
        let moved = p + (((target - p) * RECIPROCALS[count as usize]) >> RECIPROCAL_BITS);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "moved lies between p and target, both in [0, 2^PROBABILITY_BITS)"
        )]
        let moved = moved as u32;
        self.0[slot] = (moved << COUNT_BITS) | (count + 1).min(u32::from(COUNTER_LIMIT));
    }
}

/// The fixed-point dot of a weight set and its inputs, in stretch units.
#[inline]
fn mix(weights: &[i32; INPUTS], inputs: &[i32; INPUTS]) -> i64 {
    let mut dot = 0i64;
    for (w, s) in weights.iter().zip(inputs) {
        dot += i64::from(*w) * i64::from(*s);
    }
    dot >> WEIGHT_BITS
}

/// The mixer's gradient step after `target` met the squashed `p`, both in
/// probability units: each weight moves [`MIXER_RATE`] times the error
/// times its input, the logistic mixer's rule in fixed point. A weight
/// wraps rather than panics, deterministically on both sides.
#[inline]
fn train(weights: &mut [i32; INPUTS], inputs: &[i32; INPUTS], target: i64, p: i64) {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the error is within MIXER_RATE * 2^(STRETCH_BITS + ERROR_BITS) in magnitude"
    )]
    let error = (((target - p) * MIXER_K) >> MIXER_K_BITS) as i32;
    for (w, s) in weights.iter_mut().zip(inputs) {
        *w = w.wrapping_add((s * error) >> ERROR_BITS);
    }
}

/// Charter #1922's class (b) literal model, one per literal stream.
#[derive(Debug, Clone)]
pub struct BitMix {
    /// Order 1: a slot per previous byte and node.
    order1: Slots,
    /// A slot per byte two back and node, skipping the previous byte.
    back2: Slots,
    /// One weight vector per depth and [`weight_index`] key.
    weights: Vec<[i32; INPUTS]>,
    /// The process's lookup tables, read at every node.
    tables: &'static Tables,
}

impl Default for BitMix {
    fn default() -> Self {
        Self::new()
    }
}

impl BitMix {
    /// A fresh model: every slot at one half and count zero, every weight
    /// at [`INITIAL_WEIGHT`].
    #[must_use]
    pub fn new() -> Self {
        crate::abort_on_oom(Self::try_new())
    }

    /// [`Self::new`], returning `Err` if the allocator refuses a table
    /// (hard rule 2): the decoder's constructor.
    pub(crate) fn try_new() -> Result<Self, std::collections::TryReserveError> {
        Ok(Self {
            order1: Slots::try_new(BYTE_KEYS * SSE_CONTEXTS)?,
            back2: Slots::try_new(BYTE_KEYS * SSE_CONTEXTS)?,
            weights: crate::try_filled_vec(DEPTHS * WEIGHT_CONTEXTS, [INITIAL_WEIGHT; INPUTS])?,
            tables: &TABLES,
        })
    }

    /// One byte's walk under `context`, the shape of
    /// [`super::Literal::walk_logit_sse`]: `code_bit` receives each node's
    /// midpoint and the probability that the node's bit is `1`, in
    /// [`crate::coder::binary::PROBABILITY_BITS`] fixed point, and returns
    /// the bit the node resolved to; every table learns that bit before
    /// the next node. Returns the landed byte.
    ///
    /// The coded probability lies in
    /// [`clamp_probability`]'s range, so a node costs at most 12
    /// bits.
    pub fn walk(&mut self, context: Context, mut code_bit: impl FnMut(usize, u32) -> bool) -> u8 {
        let bases = [
            usize::from(context.prev1) * SSE_CONTEXTS,
            usize::from(context.prev2) * SSE_CONTEXTS,
        ];
        let key = weight_index(context);
        // The tree `bittree::walk_nodes` walks, by heap index: one at the
        // root, `2h + bit` below `h`. A node's slot `h - 1` is
        // `bittree::sse_context` of its depth and prefix, and its midpoint
        // is its right child's leftmost leaf, less the alphabet. Shifts
        // only: `walk_nodes`'s `lo / width` compiles to a `div` a node, on
        // the walk's serial chain (`research/JOURNAL.md` S2-A170).
        let mut heap = 1usize;
        for depth in 0..DEPTHS {
            let node = heap - 1;
            let mid = ((2 * heap + 1) << (DEPTHS - 1 - depth)) - bittree::ALPHABET;
            let slots = bases.map(|base| base + node);
            let table = &self.tables.stretch;
            let stretched = [
                table[self.order1.stretch_index(slots[0])],
                table[self.back2.stretch_index(slots[1])],
                BIAS,
            ];
            let weights = &mut self.weights[depth * WEIGHT_CONTEXTS + key];
            let dot = mix(weights, &stretched);
            let p = i64::from(self.tables.squash[squash_index(dot)]);
            let coded = p.clamp(MIN_UNITS, MAX_UNITS);
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "coded is clamped into MIN_UNITS..=MAX_UNITS, positive and below 2^24"
            )]
            let bit = code_bit(mid, coded as u32);

            let target = if bit { UNIT } else { 0 };
            train(weights, &stretched, target, p);
            self.order1.update(slots[0], bit);
            self.back2.update(slots[1], bit);
            heap = 2 * heap + usize::from(bit);
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "after DEPTHS levels heap is in [ALPHABET, 2 * ALPHABET), so heap - ALPHABET fits u8"
        )]
        let byte = (heap - bittree::ALPHABET) as u8;
        byte
    }
}

#[cfg(test)]
mod tests;
