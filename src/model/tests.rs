use super::*;
use crate::coder::binary::PROBABILITY_BITS;
use crate::test_support::Xorshift32;

impl Decisions {
    pub(crate) fn new(slots: usize) -> Self {
        Self::try_new(slots).expect("test tables fit in memory")
    }

    /// Bits it would cost to code `bit` at `slot` under its current
    /// probability, `-log2(p)`, then teaches the slot as [`Self::encode`]
    /// does. The probe for what a trained slot prices, no coder involved.
    pub(crate) fn ideal_cost_bit(&mut self, slot: usize, bit: bool) -> f64 {
        let p_one =
            f64::from(self.0.probability_of_one(slot)) / f64::from(1u32 << PROBABILITY_BITS);
        self.0.update(slot, bit);
        crate::surprisal(if bit { p_one } else { 1.0 - p_one })
    }

    /// [`Self::ideal_cost_bit`] summed down the unary run of `symbol`, the
    /// decisions [`Self::encode_unary`] codes.
    pub(crate) fn ideal_cost_unary(&mut self, base: usize, symbol: usize, max: usize) -> f64 {
        let mut cost = 0.0;
        for step in 0..max {
            let more = symbol > step;
            cost += self.ideal_cost_bit(base + step, more);
            if !more {
                break;
            }
        }
        cost
    }

    /// [`Self::ideal_cost_bit`] summed down the tree path of `symbol`, the
    /// decisions [`Self::encode_tree`] codes.
    pub(crate) fn ideal_cost_tree(&mut self, base: usize, symbol: usize) -> f64 {
        let mut node = 1usize;
        let mut cost = 0.0;
        for shift in (0..TREE_BITS).rev() {
            let bit = (symbol >> shift) % 2 == 1;
            cost += self.ideal_cost_bit(base + node, bit);
            node = 2 * node + usize::from(bit);
        }
        cost
    }
}

/// Pseudo-random symbols below `alphabet`, the fixture every round trip
/// below shares.
fn symbols(seed: u32, count: usize, alphabet: usize) -> Vec<usize> {
    Xorshift32::new(seed)
        .take(count)
        .map(|state| state as usize % alphabet)
        .collect()
}

pub(super) fn roundtrip_unary(symbols: &[usize], max: usize) {
    let mut table = Decisions::new(max.max(1));
    let mut encoder = BinaryEncoder::new();
    for &symbol in symbols {
        table.encode_unary(&mut encoder, 0, symbol, max);
    }
    let bytes = encoder.finish();

    let mut table = Decisions::new(max.max(1));
    let mut decoder = BinaryDecoder::new(&bytes);
    let got: Vec<usize> = symbols
        .iter()
        .map(|_| table.decode_unary(&mut decoder, 0, max))
        .collect();
    assert_eq!(got, symbols);
}

pub(super) fn roundtrip_tree(symbols: &[usize]) {
    let mut table = Decisions::new(TREE_NODES);
    let mut encoder = BinaryEncoder::new();
    for &symbol in symbols {
        table.encode_tree(&mut encoder, 0, symbol);
    }
    let bytes = encoder.finish();

    let mut table = Decisions::new(TREE_NODES);
    let mut decoder = BinaryDecoder::new(&bytes);
    let got: Vec<usize> = symbols
        .iter()
        .map(|_| table.decode_tree(&mut decoder, 0))
        .collect();
    assert_eq!(got, symbols);
}

#[test]
fn an_empty_stream_round_trips() {
    roundtrip_unary(&[], 2);
    roundtrip_tree(&[]);
}

#[test]
fn unary_symbols_round_trip_at_every_max() {
    for max in 1..=4 {
        roundtrip_unary(&symbols(0x1234_5678, 500, max + 1), max);
    }
}

#[test]
fn a_unary_max_of_zero_codes_nothing() {
    let mut table = Decisions::new(1);
    let mut encoder = BinaryEncoder::new();
    table.encode_unary(&mut encoder, 0, 0, 0);
    let mut decoder = BinaryDecoder::new(&[]);
    assert_eq!(table.decode_unary(&mut decoder, 0, 0), 0);
}

#[test]
fn tree_symbols_round_trip_over_every_leaf() {
    let every: Vec<usize> = (0..TREE_NODES).chain((0..TREE_NODES).rev()).collect();
    roundtrip_tree(&every);
    roundtrip_tree(&symbols(0x9E37_79B9, 3000, TREE_NODES));
}

#[test]
fn a_skewed_stream_round_trips() {
    // Symbol 0 dominates: the slots saturate toward the coder's clamp, the
    // near-degenerate intervals the binary coder meets hardest.
    let skewed: Vec<usize> = (0..5000).map(|i| usize::from(i % 97 == 0) * 17).collect();
    roundtrip_tree(&skewed);
    let run: Vec<usize> = (0..5000).map(|i| usize::from(i % 97 == 0)).collect();
    roundtrip_unary(&run, 2);
}

#[test]
fn trees_and_runs_interleave_on_one_coder() {
    // The real use: a flag run and a bucket tree, each in a table of its
    // own, alternating on one stream. A table must see only its own
    // decisions.
    let flags = symbols(7, 200, 3);
    let buckets = symbols(11, 200, 24);

    let mut flag = Decisions::new(2);
    let mut bucket = Decisions::new(TREE_NODES);
    let mut encoder = BinaryEncoder::new();
    for (&f, &b) in flags.iter().zip(&buckets) {
        flag.encode_unary(&mut encoder, 0, f, 2);
        bucket.encode_tree(&mut encoder, 0, b);
    }
    let bytes = encoder.finish();

    let mut flag = Decisions::new(2);
    let mut bucket = Decisions::new(TREE_NODES);
    let mut decoder = BinaryDecoder::new(&bytes);
    for (&f, &b) in flags.iter().zip(&buckets) {
        assert_eq!(flag.decode_unary(&mut decoder, 0, 2), f);
        assert_eq!(bucket.decode_tree(&mut decoder, 0), b);
    }
}

#[test]
fn a_fresh_decision_prices_either_bit_at_one_bit() {
    let mut table = Decisions::new(2);
    assert!((table.ideal_cost_bit(0, true) - 1.0).abs() < 1e-9);
    assert!((table.ideal_cost_bit(1, false) - 1.0).abs() < 1e-9);
}

#[test]
fn a_decision_gets_cheaper_as_its_bit_repeats() {
    let mut table = Decisions::new(1);
    let first = table.ideal_cost_bit(0, true);
    let second = table.ideal_cost_bit(0, true);
    let third = table.ideal_cost_bit(0, true);
    assert!(second < first);
    assert!(third < second);
}

#[test]
fn trees_at_different_bases_do_not_share_slots() {
    // Training the tree at 0 must leave the tree at TREE_NODES at its fresh
    // price: TREE_BITS decisions of one bit each.
    let mut table = Decisions::new(2 * TREE_NODES);
    for _ in 0..50 {
        let _ = table.ideal_cost_tree(0, 9);
    }
    let trained = table.ideal_cost_tree(0, 9);
    let fresh = table.ideal_cost_tree(TREE_NODES, 9);
    assert!(trained < 1.0, "trained tree costs {trained}");
    assert!(
        (fresh - f64::from(TREE_BITS)).abs() < 1e-9,
        "fresh tree costs {fresh}"
    );
}

#[test]
fn a_unary_runs_slots_are_its_own() {
    // Max 2 owns two slots: the run's second decision is only ever reached
    // after a one, so a run of zeros never trains it.
    let mut table = Decisions::new(2);
    for _ in 0..50 {
        let _ = table.ideal_cost_unary(0, 0, 2);
    }
    let second = table.ideal_cost_bit(1, true);
    assert!(
        (second - 1.0).abs() < 1e-9,
        "second decision costs {second}"
    );
}

#[test]
fn ideal_cost_updates_state_the_way_encode_does() {
    // Two tables over the same symbols, one driven by the pricing probe,
    // one by the real coder, must agree on the next symbol's price.
    let stream = symbols(5, 300, 24);
    let mut priced = Decisions::new(TREE_NODES);
    for &symbol in &stream {
        let _ = priced.ideal_cost_tree(0, symbol);
    }
    let mut coded = Decisions::new(TREE_NODES);
    let mut encoder = BinaryEncoder::new();
    for &symbol in &stream {
        coded.encode_tree(&mut encoder, 0, symbol);
    }
    assert!((priced.ideal_cost_tree(0, 3) - coded.ideal_cost_tree(0, 3)).abs() < 1e-9);
}

#[test]
fn ideal_cost_sum_tracks_the_real_coded_length() {
    // 5,000 pseudo-random symbols over the 24-wide alphabet of a far
    // reach's distance buckets (`Xorshift32` seed 0x1234_5678). The
    // summed price is an estimate: the coder quantizes probabilities to 16
    // bits and flushes four bytes, so the check is closeness, not
    // equality.
    let stream = symbols(0x1234_5678, 5000, 24);
    let mut priced = Decisions::new(TREE_NODES);
    let ideal: f64 = stream.iter().map(|&s| priced.ideal_cost_tree(0, s)).sum();

    let mut coded = Decisions::new(TREE_NODES);
    let mut encoder = BinaryEncoder::new();
    for &symbol in &stream {
        coded.encode_tree(&mut encoder, 0, symbol);
    }
    #[allow(
        clippy::cast_precision_loss,
        reason = "a few thousand bytes, far below f64's exact integer range (2^53)"
    )]
    let real = (encoder.finish().len() * 8) as f64;
    let relative = (ideal - real).abs() / real;
    assert!(
        relative <= 0.01,
        "priced {ideal} bits against {real} coded, {relative:.4} apart"
    );
}

#[test]
fn hostile_bytes_decode_inside_the_alphabet_without_panicking() {
    // Every stream is a valid stream to some decision sequence, so the
    // bound the callers lean on, a unary run at most `max` and a tree
    // symbol below its leaves, holds on any bytes.
    for seed in 1..40u32 {
        let bytes: Vec<u8> = Xorshift32::new(seed)
            .take(64)
            .map(|state| state.to_le_bytes()[0])
            .collect();
        let mut run = Decisions::new(2);
        let mut tree = Decisions::new(TREE_NODES);
        let mut decoder = BinaryDecoder::new(&bytes);
        for _ in 0..200 {
            assert!(run.decode_unary(&mut decoder, 0, 2) <= 2);
            assert!(tree.decode_tree(&mut decoder, 0) < TREE_NODES);
        }
    }
}

#[test]
#[should_panic(expected = "past its max")]
fn a_unary_symbol_past_its_max_panics() {
    let mut table = Decisions::new(2);
    table.encode_unary(&mut BinaryEncoder::new(), 0, 3, 2);
}

#[test]
#[should_panic(expected = "past its")]
fn a_tree_symbol_past_its_leaves_panics() {
    let mut table = Decisions::new(TREE_NODES);
    table.encode_tree(&mut BinaryEncoder::new(), 0, TREE_NODES);
}
