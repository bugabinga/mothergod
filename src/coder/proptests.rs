use proptest::prelude::*;

use super::tests::{roundtrip_symbols, state};
use super::{BIT_SCALE, MASK};

/// Alphabet size 2..64, symbol stream length 0..300: cheap enough at
/// proptest's default case count without needing a
/// `PROPTEST_CASES`-scaled profile the way `lib.rs`'s heavier
/// `compress`-driven property does.
fn symbols_and_alphabet() -> impl Strategy<Value = (usize, Vec<usize>)> {
    (2usize..64).prop_flat_map(|alphabet| {
        proptest::collection::vec(0..alphabet, 0..300).prop_map(move |symbols| (alphabet, symbols))
    })
}

/// An interval `[low, high]` inside the coder's `[0, 2^32)` and a
/// `value` inside it, the invariant every reachable decoder state holds.
fn interval_and_value() -> impl Strategy<Value = (u64, u64, u64)> {
    (0..=MASK, 0..=MASK).prop_flat_map(|(a, b)| {
        let (low, high) = (a.min(b), a.max(b));
        (Just(low), Just(high), low..=high)
    })
}

proptest! {
    /// `target_below` is `target(BIT_SCALE) < cum` without the division,
    /// over any interval and value and every threshold the coder splits
    /// at, `BIT_SCALE / 2` included.
    #[test]
    fn target_below_agrees_with_target(
        (low, high, value) in interval_and_value(),
        cum in 0..=BIT_SCALE,
    ) {
        let decoder = state(low, high, value);
        prop_assert_eq!(
            decoder.target_below(cum, BIT_SCALE),
            decoder.target(BIT_SCALE) < cum
        );
    }

    /// Every symbol decoded back matches what was encoded, swept over
    /// arbitrary alphabets and streams instead of one example per shape
    /// (mirrors `mod tests`' `roundtrip_symbols`-based examples).
    #[test]
    fn roundtrip_holds_for_arbitrary_symbol_streams((alphabet, symbols) in symbols_and_alphabet()) {
        roundtrip_symbols(&symbols, alphabet);
    }
}
