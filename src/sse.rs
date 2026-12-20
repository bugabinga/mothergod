//! Secondary symbol estimation (Mahoney 2005, also called an APM): [`Table`],
//! an adaptive probability calibration primitive. It takes a primary model's
//! probability for one outcome plus a small side context and looks up a
//! separately adapted probability for that `(context, estimate)` pair,
//! correcting the primary model's systematic bias ("when the mixer says 70%,
//! the true rate in this context is 85%").
//!
//! Calibration quantizes `p` into two neighboring bins, interpolates for a
//! read, and nudges both toward the observed outcome on a write. [`Spacing`]
//! is the only axis the two tables differ on: [`Sse`] spaces its bins evenly
//! in linear probability, [`LogitSse`] evenly in [`stretch`]-space, which
//! concentrates resolution near 0 and 1.
//!
//! Every probability here feeds the coder, so it must be bit-exact between
//! encoder and decoder: the arithmetic is `+ - * /`, [`f64::clamp`],
//! [`f64::mul_add`] (correctly rounded, so exact on every target) and
//! [`crate::logistic`]'s deterministic `stretch`/`squash`, never a libm
//! transcendental (ADR-0024).
//!
//! Consumers: [`crate::bittree`]'s binary walk ([`Sse`]) and
//! [`crate::literal::SurpriseLogisticMix`] ([`LogitSse`]).

use std::marker::PhantomData;
use std::sync::LazyLock;

use crate::logistic::{squash, stretch};

/// Bins per context: 33 points across `[0.0, 1.0]` (32 intervals, the classic
/// APM count), so under [`Linear`] bin `i` starts at exactly `i / 32.0`.
const BINS: usize = 33;

/// Index of the last bin as a float: the span `[0.0, 1.0]` covers in bin
/// units.
#[allow(clippy::cast_precision_loss, reason = "BINS - 1 is 32: exact in f64")]
const LAST_BIN: f64 = (BINS - 1) as f64;

/// How far a bin moves toward each observed outcome per update: an
/// exponential moving average, favoring recent evidence over a lifetime mean
/// because compressible data is rarely stationary.
const LEARNING_RATE: f64 = 1.0 / 32.0;

/// The smallest probability [`Table::refine`] returns; `1.0` minus this is
/// the largest. Exactly `0.0` or `1.0` costs infinite bits when wrong, a
/// claim no table fed by finite evidence may make. It is [`stretch`]'s own
/// floor, so a clamped probability is never distinguished further.
pub(crate) const MIN_PROBABILITY: f64 = crate::logistic::STRETCH_FLOOR;
const MAX_PROBABILITY: f64 = 1.0 - MIN_PROBABILITY;

/// `p` clamped to `[MIN_PROBABILITY, MAX_PROBABILITY]`, the one range every
/// probability this crate stretches or codes lives in.
///
/// `#[inline]` because a walk built in another crate calls it per bit
/// (`research/JOURNAL.md` S2-A164).
#[inline]
pub(crate) fn clamp_probability(p: f64) -> f64 {
    p.clamp(MIN_PROBABILITY, MAX_PROBABILITY)
}

/// A probability's bin pair under one [`Spacing`]: the lower bin index in
/// a context's row and the fraction past it ([`Spacing::position`]).
pub(crate) type Position = (usize, f64);

/// How a calibration table spaces its `BINS` bins across `[0.0, 1.0]`:
/// the only thing [`Sse`] and [`LogitSse`] differ in. Construction, the
/// interpolating read and the nudging write are [`Table`]'s, once.
pub trait Spacing {
    /// Names the table in its caller-bug panic messages.
    const NAME: &'static str;

    /// The two adjacent bin indices `p` falls between, and how far past
    /// the lower one it sits (`0.0` at the lower bin, `1.0` at the upper).
    /// `p` outside `[0.0, 1.0]` is clamped rather than treated as an
    /// error: a primary model's probability estimate is a caller-computed
    /// float that floating-point rounding could nudge a hair past either
    /// end, and clamping is a strictly better response than a panic or an
    /// out-of-bounds bin index for that case.
    fn position(p: f64) -> (usize, f64);

    /// One context's fresh bins: the identity mapping under this spacing,
    /// so a fresh table is (approximately) a no-op.
    fn identity() -> [f64; BINS];
}

/// Splits `scaled`, a position in `[0.0, BINS - 1]` bin units, into the
/// lower bin index and the fraction past it. The last bin pairs with its
/// predecessor (fraction `1.0`) so `lower + 1` is always a valid index.
fn split_position(scaled: f64) -> (usize, f64) {
    // The truncating cast is `floor` for every `scaled` either spacing
    // produces: both clamp first, so `scaled` is never below `0.0`, and the
    // cast saturates a NaN or a negative to 0, where `floor` would agree
    // anyway.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "scaled is in [0.0, 32.0], so its integer part always fits usize"
    )]
    let lower = (scaled as usize).min(BINS - 2);
    #[allow(
        clippy::cast_precision_loss,
        reason = "lower < BINS - 1 (32): exact in f64"
    )]
    let fraction = scaled - lower as f64;
    (lower, fraction)
}

/// `bin / LAST_BIN`: bin `bin`'s position as a fraction of `[0.0, 1.0]`.
fn bin_fraction(bin: usize) -> f64 {
    #[allow(clippy::cast_precision_loss, reason = "bin < BINS (33): exact in f64")]
    {
        bin as f64 / LAST_BIN
    }
}

/// Evenly spaced bins in linear probability space.
#[derive(Debug, Clone)]
pub struct Linear;

impl Spacing for Linear {
    const NAME: &'static str = "Sse";

    fn position(p: f64) -> (usize, f64) {
        split_position(p.clamp(0.0, 1.0) * LAST_BIN)
    }

    fn identity() -> [f64; BINS] {
        std::array::from_fn(bin_fraction)
    }
}

/// [`stretch`]'s value at [`MAX_PROBABILITY`], the positive half of the
/// bounded logit-domain range [`Logit`] spaces its bins across (`stretch`
/// is odd, so [`MIN_PROBABILITY`]'s value is its negation). Evaluated once
/// per process rather than a `const`, because [`stretch`] is not `const fn`,
/// and once rather than per [`Logit::position`] call because a `stretch`
/// was a share of every literal node's decode (issue #1928).
static STRETCH_BOUND: LazyLock<f64> = LazyLock::new(|| stretch(MAX_PROBABILITY));

/// Evenly spaced bins in [`stretch`]-space, concentrating resolution near
/// 0 and 1.
#[derive(Debug, Clone)]
pub struct Logit;

impl Spacing for Logit {
    const NAME: &'static str = "LogitSse";

    /// `p` is clamped to [`MIN_PROBABILITY`]/[`MAX_PROBABILITY`] first
    /// (same range [`Table::refine`]'s own output is clamped to) so
    /// `stretch` never sees an input outside the domain its own bound was
    /// computed from.
    fn position(p: f64) -> (usize, f64) {
        let bound = *STRETCH_BOUND;
        let s = stretch(clamp_probability(p)).clamp(-bound, bound);
        split_position((s + bound) / (2.0 * bound) * LAST_BIN)
    }

    /// Bin `i` starts at [`squash`] of the evenly spaced *stretch*-domain
    /// point, so a fresh table is still (approximately) a no-op under this
    /// spacing.
    fn identity() -> [f64; BINS] {
        let bound = *STRETCH_BOUND;
        std::array::from_fn(|bin| squash(-bound + bin_fraction(bin) * (2.0 * bound)))
    }
}

/// Adaptive probability calibration table, `BINS` bins per context, spaced
/// by `S`.
///
/// Every context's bins start at `S`'s identity mapping, so a freshly
/// constructed table is a no-op: [`Self::refine`] returns (approximately)
/// its input `p` until [`Self::update`] has adapted that context's bins
/// away from identity.
#[derive(Debug, Clone)]
pub struct Table<S> {
    contexts: usize,
    /// `contexts * BINS` calibrated probabilities, context-major.
    bins: Vec<f64>,
    spacing: PhantomData<S>,
}

/// [`Table`] over [`Linear`] bins.
pub type Sse = Table<Linear>;

/// [`Table`] over [`Logit`] bins.
pub type LogitSse = Table<Logit>;

impl<S: Spacing> Table<S> {
    /// A fresh table over `contexts` independent contexts, every bin
    /// initialized to `S`'s identity mapping (see the struct docs), returning
    /// `Err` instead of aborting if the allocator cannot satisfy
    /// `contexts * BINS` entries. [`crate::literal::Literal::try_new`] uses
    /// this on the real decode path (hard rule 2, `rust-craft` skill's
    /// allocation-discipline, `tests/torture.rs`, #453).
    ///
    /// # Panics
    ///
    /// Panics if `contexts` is zero: a table with no contexts could
    /// calibrate nothing, which is a caller bug fixed at construction,
    /// never something adversarial input can trigger.
    pub(crate) fn try_new(contexts: usize) -> Result<Self, std::collections::TryReserveError> {
        assert!(contexts > 0, "{} must have at least one context", S::NAME);
        let mut bins = crate::try_filled_vec(contexts * BINS, 0.0)?;
        let identity = S::identity();
        for row in bins.as_chunks_mut::<BINS>().0 {
            *row = identity;
        }
        Ok(Self {
            contexts,
            bins,
            spacing: PhantomData,
        })
    }

    /// `context`'s lower bin index for `p` into `self.bins`, and the
    /// fraction past it.
    fn locate(&self, context: usize, p: f64) -> (usize, f64) {
        self.place(context, S::position(p))
    }

    /// [`Self::locate`] for a `position` already computed: the bin pair is
    /// a function of `p` and `S` alone, so tables of one spacing that
    /// calibrate one `p` share it.
    fn place(&self, context: usize, (lower, fraction): Position) -> (usize, f64) {
        assert!(context < self.contexts, "{} context out of range", S::NAME);
        (context * BINS + lower, fraction)
    }

    /// Where `p` falls among the bins, for [`Self::refine_at`] and
    /// [`Self::update_at`]: [`Logit`] pays a [`stretch`] to find it, so a
    /// walk that calibrates one `p` in several tables finds it once
    /// (`research/JOURNAL.md`, charter #2131).
    pub(crate) fn position(p: f64) -> Position {
        S::position(p)
    }

    /// [`Self::refine`] at a [`Self::position`] already found.
    ///
    /// # Panics
    ///
    /// Panics as [`Self::refine`] does.
    #[must_use]
    pub(crate) fn refine_at(&self, context: usize, position: Position) -> f64 {
        let (lower, fraction) = self.place(context, position);
        self.interpolate(lower, fraction)
    }

    /// [`Self::update`] at a [`Self::position`] already found.
    ///
    /// # Panics
    ///
    /// Panics as [`Self::refine`] does.
    pub(crate) fn update_at(&mut self, context: usize, position: Position, outcome: bool) {
        let (lower, fraction) = self.place(context, position);
        self.learn(lower, fraction, outcome);
    }

    /// Calibrated probability for `context`'s current table at input
    /// probability `p`: linear interpolation between the two bins `p`
    /// falls between, clamped to `[MIN_PROBABILITY, MAX_PROBABILITY]`.
    ///
    /// # Panics
    ///
    /// Panics if `context` is at or past the `contexts` the table was built
    /// with: contexts come from a caller's own fixed indexing scheme, the
    /// same bound the token frequency table (`model::Model`, replaced at
    /// version 25) documented for out-of-range symbols, not from adversarial input.
    #[must_use]
    #[cfg_attr(
        not(test),
        allow(
            dead_code,
            reason = "the reference [`Self::refine_at`] is held to bit for bit, and the vocabulary this module's docs and tests use"
        )
    )]
    pub fn refine(&self, context: usize, p: f64) -> f64 {
        let (lower, fraction) = self.locate(context, p);
        self.interpolate(lower, fraction)
    }

    /// Adapts `context`'s two bins nearest `p` toward the observed
    /// `outcome` (`1.0` if true, `0.0` if false) by `LEARNING_RATE`,
    /// weighted by how close `p` sits to each bin ([`Spacing::position`]'s
    /// `fraction`). Independent of [`Self::refine`]: a caller decides for
    /// itself whether to refine before observing the outcome, same shape
    /// as the token frequency table (`model::Model`, replaced at version 25)
    /// coded a symbol and updated its table in the same call.
    ///
    /// # Panics
    ///
    /// Panics as [`Self::refine`] does.
    #[cfg_attr(
        not(test),
        allow(
            dead_code,
            reason = "the reference [`Self::update_at`] is held to bit for bit, and the vocabulary this module's docs and tests use"
        )
    )]
    pub fn update(&mut self, context: usize, p: f64, outcome: bool) {
        let (lower, fraction) = self.locate(context, p);
        self.learn(lower, fraction, outcome);
    }

    /// [`Self::refine`] at `(context, p)`, `decide` on the refined
    /// probability, then [`Self::update`] at the same `(context, p)` on the
    /// outcome `decide` returns, which this returns: a binary walk's node
    /// step, bit-identical to the two calls in sequence because nothing
    /// writes the bins between the read and the write. `p`'s bins are
    /// located once instead of twice, which [`Logit`] pays for in a
    /// [`stretch`] per locate (issue #1928).
    ///
    /// # Panics
    ///
    /// Panics as [`Self::refine`] does.
    pub fn refine_then_update(
        &mut self,
        context: usize,
        p: f64,
        decide: impl FnOnce(f64) -> bool,
    ) -> bool {
        let (lower, fraction) = self.locate(context, p);
        let outcome = decide(self.interpolate(lower, fraction));
        self.learn(lower, fraction, outcome);
        outcome
    }

    /// The read half of [`Self::refine`], at a [`Self::locate`]d bin pair.
    fn interpolate(&self, lower: usize, fraction: f64) -> f64 {
        clamp_probability(self.bins[lower].mul_add(1.0 - fraction, self.bins[lower + 1] * fraction))
    }

    /// The write half of [`Self::update`], at a [`Self::locate`]d bin pair.
    fn learn(&mut self, lower: usize, fraction: f64, outcome: bool) {
        let target = if outcome { 1.0 } else { 0.0 };
        self.bins[lower] += LEARNING_RATE * (1.0 - fraction) * (target - self.bins[lower]);
        self.bins[lower + 1] += LEARNING_RATE * fraction * (target - self.bins[lower + 1]);
    }
}

#[cfg(test)]
mod tests;
