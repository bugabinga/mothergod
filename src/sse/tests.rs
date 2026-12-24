use super::*;

impl<S: Spacing> Table<S> {
    /// [`Self::try_new`] for a table that fits: the tests' constructor.
    pub(crate) fn new(contexts: usize) -> Self {
        crate::abort_on_oom(Self::try_new(contexts))
    }
}

#[test]
#[should_panic(expected = "at least one context")]
fn logit_sse_zero_contexts_panics() {
    let _ = LogitSse::new(0);
}

#[test]
fn logit_sse_fresh_table_is_near_identity() {
    let sse = LogitSse::new(1);
    for tenth in 1..10 {
        // Excludes the extremes (0.0, 1.0): stretch-domain bins bunch
        // tightly there, so a fresh table's interpolation error is
        // largest there, not a bug in the identity fill.
        let p = f64::from(tenth) / 10.0;
        let refined = sse.refine(0, p);
        assert!(
            (refined - p).abs() < 0.02,
            "p={p}, refined={refined}, expected near-identity on a fresh table"
        );
    }
}

#[test]
fn logit_sse_output_is_always_clamped_away_from_extremes() {
    let mut sse = LogitSse::new(1);
    for _ in 0..10_000 {
        sse.update(0, 1.0, true);
    }
    let refined = sse.refine(0, 1.0);
    assert!(
        (MIN_PROBABILITY..1.0).contains(&refined),
        "refined={refined} must stay inside (0.0, 1.0) even after 10_000 updates \
         all pushing toward 1.0"
    );

    let mut sse = LogitSse::new(1);
    for _ in 0..10_000 {
        sse.update(0, 0.0, false);
    }
    let refined = sse.refine(0, 0.0);
    assert!(
        refined > 0.0 && refined <= MAX_PROBABILITY,
        "refined={refined} must stay inside (0.0, 1.0) even after 10_000 updates \
         all pushing toward 0.0"
    );
}

#[test]
fn logit_sse_converges_toward_the_true_observed_rate() {
    let mut sse = LogitSse::new(1);
    let rng = crate::test_support::Xorshift32::new(0xA5A5_5A5A);
    for state in rng.take(20_000) {
        let outcome = state % 10 != 0; // true 90% of the time
        sse.update(0, 0.5, outcome);
    }
    let refined = sse.refine(0, 0.5);
    assert!(
        (refined - 0.9).abs() < 0.03,
        "refined={refined}, expected convergence near the true rate 0.9"
    );
}

#[test]
fn logit_sse_update_advances_the_lower_and_upper_bin_separately() {
    // `0.5` (every other `LogitSse` test's training input) lands
    // exactly on a bin boundary (`position`'s fraction is `0.0`), so
    // the neighbor bin's update term is multiplied by zero and its
    // index never matters. `0.6` lands strictly between two bins,
    // which is what it takes to tell `lower + 1` apart from a
    // mutant `lower * 1` (`lower + 1 == lower * 1` only at `lower ==
    // 1`, never true here): both update terms must land, one per
    // bin, for this test to match the independent hand simulation
    // below.
    let p = 0.6;
    let (lower_index, fraction) = Logit::position(p);
    assert!(
        fraction > 0.05 && fraction < 0.95,
        "need p=0.6 to split non-trivially between two neighboring bins, \
         got lower_index={lower_index}, fraction={fraction}"
    );

    let bound = *STRETCH_BOUND;
    #[allow(
        clippy::cast_precision_loss,
        reason = "lower_index < BINS - 1 (32): exact in f64"
    )]
    let lower_s = -bound + lower_index as f64 / (BINS - 1) as f64 * (2.0 * bound);
    #[allow(
        clippy::cast_precision_loss,
        reason = "lower_index + 1 <= BINS - 1 (32): exact in f64"
    )]
    let upper_s = -bound + (lower_index + 1) as f64 / (BINS - 1) as f64 * (2.0 * bound);
    // Oracle: `Logit::identity`'s own starting values for these
    // two bins, then update()'s documented per-bin recurrence
    // applied to each in isolation. If `update` really writes two
    // distinct slots, this must match `refine` reading the real
    // table back exactly, float for float.
    let mut lower_value = squash(lower_s);
    let mut upper_value = squash(upper_s);
    for _ in 0..1000 {
        lower_value += LEARNING_RATE * (1.0 - fraction) * (1.0 - lower_value);
        upper_value += LEARNING_RATE * fraction * (1.0 - upper_value);
    }
    let expected = lower_value
        .mul_add(1.0 - fraction, upper_value * fraction)
        .clamp(MIN_PROBABILITY, MAX_PROBABILITY);

    let mut sse = LogitSse::new(1);
    for _ in 0..1000 {
        sse.update(0, p, true);
    }
    let actual = sse.refine(0, p);

    assert!(
        (actual - expected).abs() < 1e-12,
        "actual={actual}, expected={expected}: update must advance the \
         lower bin (index {lower_index}) and the upper bin (index {}) \
         as two distinct slots, not collapse them into one",
        lower_index + 1
    );
}

#[test]
fn logit_sse_contexts_adapt_independently() {
    let mut sse = LogitSse::new(2);
    for _ in 0..5000 {
        sse.update(0, 0.5, true);
        sse.update(1, 0.5, false);
    }
    let refined0 = sse.refine(0, 0.5);
    let refined1 = sse.refine(1, 0.5);
    assert!(
        refined0 > 0.8,
        "context 0 saw only true outcomes, refined={refined0}"
    );
    assert!(
        refined1 < 0.2,
        "context 1 saw only false outcomes, refined={refined1}"
    );
}

#[test]
fn logit_sse_refine_is_monotonic_in_input_probability_on_a_fresh_table() {
    let sse = LogitSse::new(1);
    let mut previous = sse.refine(0, 0.0);
    for hundredth in 1..=100 {
        let p = f64::from(hundredth) / 100.0;
        let refined = sse.refine(0, p);
        assert!(
            refined >= previous,
            "refine must be non-decreasing in p on an untrained table: \
             p={p}, refined={refined}, previous={previous}"
        );
        previous = refined;
    }
}

#[test]
fn logit_sse_out_of_range_probability_is_clamped_not_a_panic() {
    let sse = LogitSse::new(1);
    let low = sse.refine(0, -1.0);
    let high = sse.refine(0, 2.0);
    assert!((low - MIN_PROBABILITY).abs() < 1e-6);
    assert!((high - MAX_PROBABILITY).abs() < 1e-6);
}

#[test]
#[should_panic(expected = "context out of range")]
fn logit_sse_refine_out_of_range_context_panics() {
    let sse = LogitSse::new(2);
    let _ = sse.refine(2, 0.5);
}

#[test]
#[should_panic(expected = "context out of range")]
fn logit_sse_update_out_of_range_context_panics() {
    let mut sse = LogitSse::new(2);
    sse.update(2, 0.5, true);
}

#[test]
fn logit_sse_bins_concentrate_resolution_near_the_extremes() {
    // The mechanism the spacing exists for: two probabilities close
    // together near 0.5 should fall in the same or adjacent bins
    // (coarse there), while two probabilities equally far apart near
    // 1.0 should land in more widely separated bins (fine there).
    #[allow(
        clippy::cast_precision_loss,
        reason = "bin indices here stay under BINS (33): exact in f64"
    )]
    fn gap(lo: (usize, f64), hi: (usize, f64)) -> f64 {
        (hi.0 as f64 + hi.1) - (lo.0 as f64 + lo.1)
    }
    let mid_gap = gap(Logit::position(0.50), Logit::position(0.52));
    let ext_gap = gap(Logit::position(0.96), Logit::position(0.98));

    assert!(
        ext_gap > mid_gap,
        "the same 0.02 probability step should cross more bin-space near 1.0 \
         (gap={ext_gap}) than near 0.5 (gap={mid_gap})"
    );
}

#[test]
fn split_position_truncation_is_floor_over_the_whole_bin_range() {
    // Every 1/4096 of a bin across [0, 32], the span the spacing clamps
    // `scaled` into, plus each bin edge's two neighbors in f64.
    let grid = (0..=32 * 4096).map(|i| f64::from(i) / 4096.0);
    let neighbors = (0..=32).flat_map(|edge| {
        let edge = f64::from(edge);
        [edge.next_down(), edge, edge.next_up()]
    });
    for scaled in grid
        .chain(neighbors)
        .filter(|s| (0.0..=LAST_BIN).contains(s))
    {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "scaled is in [0.0, 32.0]: the reference the cast replaced"
        )]
        let floor = (scaled.floor() as usize).min(BINS - 2);
        assert_eq!(split_position(scaled).0, floor, "scaled={scaled}");
    }
}

#[test]
fn clamp_probability_bounds_both_tails_and_passes_the_middle() {
    assert!((clamp_probability(0.0) - MIN_PROBABILITY).abs() < 1e-18);
    assert!((clamp_probability(1.0) - (1.0 - MIN_PROBABILITY)).abs() < 1e-18);
    assert!((clamp_probability(0.3) - 0.3).abs() < 1e-18);
}

/// The `_at` pair finds `p`'s bins once and must leave the table, and
/// answer every read, exactly as the `p` pair does: the walk that shares
/// one [`Table::position`] across tables is a bit-identical cut.
#[test]
fn refine_at_and_update_at_match_refine_and_update_bit_for_bit() {
    let mut by_p = LogitSse::new(3);
    let mut by_position = LogitSse::new(3);
    for i in 0..600_u32 {
        let p = (f64::from(i % 97) + 0.5) / 97.0;
        let context = usize::try_from(i % 3).expect("a small index");
        let outcome = i % 5 < 3;
        let position = LogitSse::position(p);
        assert_eq!(
            by_position.refine_at(context, position).to_bits(),
            by_p.refine(context, p).to_bits(),
            "i={i}"
        );
        by_p.update(context, p, outcome);
        by_position.update_at(context, position, outcome);
    }
    assert_eq!(by_p.bins, by_position.bins);
}
