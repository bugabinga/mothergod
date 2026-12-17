//! Charter #1922's literal coder class (b): three bit-level
//! experts mixed in the logit domain, lpaq1's shape cut to three small
//! contexts and one APM (`research/JOURNAL.md` S2-A159).
//!
//! ```text
//!   order 1: previous byte, node ─────────────────── p ─┐ stretch; weighted
//!   byte two back, node ──────────────────────────── p ─┤ sum with the bias,
//!   alignment: position phase, high nibble, node ─── p ─┤ weights selected by
//!                                         bias 1/4 ─────┘ depth and weight key;
//!                                                         squash ─> p
//!   dot ─ APM by node ─ a ─> (p + 3a) / 4 ─> coder
//! ```
//!
//! The APM's bin position reads the mixer's weighted sum, `stretch(p)`
//! before the squash and the clamp, so it does not wait on them: the
//! walk's nodes are one serial chain, and a lookup after the squash sat on
//! it (`research/JOURNAL.md` S2-A167).
//!
//! Each expert is an adaptive probability per bit-tree node of its key,
//! lpaq1's `StateMap` rule, no hashing: every key is a byte or less, so the
//! three tables hold 576 keys of 255 nodes. Per byte the walk reads eight
//! slots per expert and builds no per-symbol table.
//!
//! The walk is integer arithmetic, lpaq1's fixed point: a slot's
//! probability, the stretch the mixer reads, its weights and dot, the
//! squashed probability, the APM's bins and the coded probability are
//! integers, and the coded probability reaches the coder as one, in
//! [`crate::coder::binary`]'s fixed point. Float-to-integer conversions
//! and their saturation were most of the walk's instructions
//! (`research/JOURNAL.md` S2-A168), and a float hand-off cost the coder a
//! conversion and a rounding a bit (`research/JOURNAL.md` S2-A173). [`stretch`]
//! and [`squash`] are table lookups, built once per model from
//! `crate::logistic`'s series and rounded to the fixed point
//! (`research/JOURNAL.md` S2-A160).
//!
//! Every `Method::Lz` frame's literals code through it since version 23
//! (ADR-0085); `mothergod_bench` prices [`BitMix::walk`] against
//! [`super::Literal::walk_logit_sse`] on the literal stream. The tables come from [`crate::logistic`]'s vendored
//! [`stretch`] and [`squash`], never libm (ADR-0024), and the walk is
//! integer operations and one exact division by a power of two, so the
//! walk an encoder and a decoder run is bit-identical.

use super::{ALIGN_BANKS, Context, WEIGHT_CONTEXTS, align_key, clamp_probability, weight_index};
use crate::bittree::{self, SSE_CONTEXTS};
use crate::cm_path::COUNTER_LIMIT;
use crate::logistic::{squash, stretch};
use crate::sse::MIN_PROBABILITY;

/// The experts, in mixer order: order 1, the byte two back, alignment.
const EXPERTS: usize = 3;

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

/// Fraction bits of a fixed-point probability: the squash table's entries,
/// the APM's bins and the coded probability, which the coder reads in
/// its own unit, so the two are one constant.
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

/// Bins of the APM, over stretch `[-APM_RANGE, APM_RANGE]` a half unit
/// apart, lpaq1's shape.
const APM_BINS: usize = 33;

/// Half the width of the APM's stretch domain, in stretch units.
const APM_RANGE: i64 = 8;

/// Fixed-point stretch per APM bin, a half unit.
const APM_BIN_SHIFT: u32 = STRETCH_BITS - 1;

/// The largest fixed-point stretch magnitude the APM reads, one step
/// inside [`APM_RANGE`], so the bin pair it interpolates between stays
/// inside the row.
const APM_HELD: i64 = (APM_RANGE << STRETCH_BITS) - 1;

/// The APM's update step, each bin moved by its interpolation weight times
/// this: 0.02 and 0.04 priced higher on train.
const APM_RATE: f64 = 0.01;

/// Shift of the APM's update.
const APM_K_BITS: u32 = 30;

/// [`APM_RATE`] per unit of interpolation weight, scaled by
/// `2^APM_K_BITS`, truncated.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "2^23 is exact in f64, and 0.01 * 2^23 is about 83886"
)]
const APM_K: i64 = (APM_RATE * (1u64 << (APM_K_BITS - APM_BIN_SHIFT)) as f64) as i64;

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

/// `values` in a table the allocator may refuse (hard rule 2), where
/// `collect` would abort: the decoder builds every [`BitMix`] table
/// through here or [`crate::try_filled_vec`].
///
/// Invariant: `values`'s size hint is exact, as for a mapped integer
/// range, so `extend` fills the reserved capacity and never grows it
/// through `Vec`'s infallible path.
fn try_table(
    values: impl Iterator<Item = i32>,
) -> Result<Vec<i32>, std::collections::TryReserveError> {
    let mut table = crate::try_with_capacity(values.size_hint().0)?;
    table.extend(values);
    Ok(table)
}

/// [`stretch`] of `i / STRETCH_STEPS` in fixed-point stretch units,
/// rounded, the probability clamped like every coded probability.
fn fresh_stretch_table() -> Result<Vec<i32>, std::collections::TryReserveError> {
    try_table((0..=STRETCH_STEPS).map(|i| {
        let p = f64::from(i) / f64::from(STRETCH_STEPS);
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a clamped stretch times 2^8 is within +-2200"
        )]
        let value =
            (stretch(clamp_probability(p)) * f64::from(1u32 << STRETCH_BITS)).round() as i32;
        value
    }))
}

/// [`squash`] at each fixed-point stretch in `[-SQUASH_HALF,
/// SQUASH_HALF)`, clamped like every coded probability, in fixed-point
/// probability units.
fn fresh_squash_table() -> Result<Vec<i32>, std::collections::TryReserveError> {
    try_table(
        (-SQUASH_HALF..SQUASH_HALF).map(|x| to_units(clamp_probability(squash(from_stretch(x))))),
    )
}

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

/// A fresh APM row: each bin holds the [`squash`] of its own stretch, in
/// fixed-point probability units, so a fresh table maps a probability to
/// itself within its interpolation error.
fn fresh_apm_row() -> [i32; APM_BINS] {
    let mut row = [0; APM_BINS];
    for (bin, value) in (0i64..).zip(&mut row) {
        *value = to_units(squash(from_stretch(
            (bin << APM_BIN_SHIFT) - (APM_RANGE << STRETCH_BITS),
        )));
    }
    row
}

/// The lower APM bin of a fixed-point `dot` and the upper bin's
/// interpolation weight, in `[0, 2^APM_BIN_SHIFT)`: the lower bin is at
/// most `APM_BINS - 2`, so both read inside the row.
#[inline]
fn apm_position(dot: i64) -> (usize, i64) {
    let held = dot.clamp(-APM_HELD, APM_HELD) + APM_HELD + 1;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "held is in [1, 2 * APM_HELD + 1], so its bin is in [0, APM_BINS - 2]"
    )]
    let lower = (held >> APM_BIN_SHIFT) as usize;
    (lower, held % (1 << APM_BIN_SHIFT))
}

/// The APM's read of `row` at [`apm_position`]'s `lower` bin and
/// `upper_weight`, in probability units.
#[inline]
fn calibrate(row: &[i32; APM_BINS], lower: usize, upper_weight: i64) -> i64 {
    let lower_weight = (1 << APM_BIN_SHIFT) - upper_weight;
    (i64::from(row[lower]) * lower_weight + i64::from(row[lower + 1]) * upper_weight)
        >> APM_BIN_SHIFT
}

/// `bin` moved toward `target` by [`APM_RATE`] times its interpolation
/// `weight`, staying between the two.
#[inline]
fn nudge(bin: &mut i32, target: i64, weight: i64) {
    let value = i64::from(*bin);
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the result lies between the bin and target, both in [0, UNIT]"
    )]
    let moved = (value + (((target - value) * weight * APM_K) >> APM_K_BITS)) as i32;
    *bin = moved;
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
    /// A slot per [`align_key`] and node.
    align: Slots,
    /// One weight vector per depth and [`weight_index`] key.
    weights: Vec<[i32; INPUTS]>,
    /// One bin row per node, each bin a probability.
    apm: Vec<[i32; APM_BINS]>,
    /// [`stretch`] at each multiple of `1 / STRETCH_STEPS`.
    stretch_table: Vec<i32>,
    /// [`squash`] at each fixed-point stretch in `[-SQUASH_HALF,
    /// SQUASH_HALF)`.
    squash_table: Vec<i32>,
}

impl Default for BitMix {
    fn default() -> Self {
        Self::new()
    }
}

impl BitMix {
    /// A fresh model: every slot at one half and count zero, every weight
    /// at [`INITIAL_WEIGHT`], every APM row the identity.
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
            align: Slots::try_new(ALIGN_BANKS * SSE_CONTEXTS)?,
            weights: crate::try_filled_vec(DEPTHS * WEIGHT_CONTEXTS, [INITIAL_WEIGHT; INPUTS])?,
            apm: crate::try_filled_vec(SSE_CONTEXTS, fresh_apm_row())?,
            stretch_table: fresh_stretch_table()?,
            squash_table: fresh_squash_table()?,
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
            align_key(context) * SSE_CONTEXTS,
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
            let table = &self.stretch_table;
            let stretched = [
                table[self.order1.stretch_index(slots[0])],
                table[self.back2.stretch_index(slots[1])],
                table[self.align.stretch_index(slots[2])],
                BIAS,
            ];
            let weights = &mut self.weights[depth * WEIGHT_CONTEXTS + key];
            let dot = mix(weights, &stretched);
            let p = i64::from(self.squash_table[squash_index(dot)]);

            let row = &mut self.apm[node];
            let (lower, upper_weight) = apm_position(dot);
            let calibrated = calibrate(row, lower, upper_weight);
            // The APM carries three quarters of the coded probability,
            // lpaq1's blend.
            let coded = ((p + 3 * calibrated) >> 2).clamp(MIN_UNITS, MAX_UNITS);
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "coded is clamped into MIN_UNITS..=MAX_UNITS, positive and below 2^24"
            )]
            let bit = code_bit(mid, coded as u32);

            let target = if bit { UNIT } else { 0 };
            nudge(&mut row[lower], target, (1 << APM_BIN_SHIFT) - upper_weight);
            nudge(&mut row[lower + 1], target, upper_weight);
            train(weights, &stretched, target, p);
            self.order1.update(slots[0], bit);
            self.back2.update(slots[1], bit);
            self.align.update(slots[2], bit);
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
