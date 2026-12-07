use super::*;

/// Minimal order-0 adaptive frequency table: just enough to drive
/// [`Encoder`]/[`Decoder`] round-trip tests without depending on the
/// real entropy models this coder supports ([`crate::model::Model`],
/// [`crate::literal::Literal`], `JOURNAL` S2-D2). Mirrors the shape the
/// archive's own `Model` uses (`research/imports/session-1/mothergod.rs`):
/// a frequency per symbol, updated after every code.
struct FreqTable {
    freq: Vec<u32>,
    total: u32,
}

impl FreqTable {
    fn new(symbols: usize) -> Self {
        Self {
            freq: vec![1; symbols],
            total: u32::try_from(symbols).expect("test alphabets are tiny"),
        }
    }

    fn range(&self, symbol: usize) -> (u64, u64, u64) {
        let low: u32 = self.freq[..symbol].iter().sum();
        (
            u64::from(low),
            u64::from(low + self.freq[symbol]),
            u64::from(self.total),
        )
    }

    fn find(&self, target: u64) -> usize {
        let mut symbol = 0;
        let mut cum = 0u64;
        while cum + u64::from(self.freq[symbol]) <= target {
            cum += u64::from(self.freq[symbol]);
            symbol += 1;
        }
        symbol
    }

    fn update(&mut self, symbol: usize) {
        self.freq[symbol] += 8;
        self.total += 8;
    }
}

pub(super) fn roundtrip_symbols(symbols: &[usize], alphabet: usize) {
    let mut model = FreqTable::new(alphabet);
    let mut enc = Encoder::new();
    for &s in symbols {
        let (lo, hi, tot) = model.range(s);
        enc.encode(lo, hi, tot);
        model.update(s);
    }
    let bytes = enc.finish();

    let mut model = FreqTable::new(alphabet);
    let mut dec = Decoder::new(&bytes);
    let mut got = Vec::with_capacity(symbols.len());
    for _ in symbols {
        let target = dec.target(u64::from(model.total));
        let s = model.find(target);
        let (lo, hi, tot) = model.range(s);
        dec.decode(lo, hi, tot);
        model.update(s);
        got.push(s);
    }
    assert_eq!(got, symbols);
}

fn mask_for(bits: u32) -> u32 {
    if bits == 0 {
        0
    } else if bits >= 32 {
        u32::MAX
    } else {
        (1u32 << bits) - 1
    }
}

#[test]
fn empty_stream_round_trips() {
    roundtrip_symbols(&[], 4);
}

#[test]
fn single_symbol_round_trips() {
    roundtrip_symbols(&[0], 2);
}

#[test]
fn skewed_frequencies_round_trip() {
    // Symbol 0 dominates: exercises the near-degenerate intervals that
    // drive the HALF/QUARTER renormalization branches hardest.
    let symbols: Vec<usize> = (0..500).map(|i| usize::from(i % 17 == 0)).collect();
    roundtrip_symbols(&symbols, 2);
}

#[test]
fn full_alphabet_cycles_round_trip() {
    let symbols: Vec<usize> = (0..2000).map(|i| i % 256).collect();
    roundtrip_symbols(&symbols, 256);
}

#[test]
fn pseudo_random_symbols_round_trip() {
    let symbols: Vec<usize> = crate::test_support::Xorshift32::new(0x1234_5678)
        .take(5000)
        .map(|state| (state % 32) as usize)
        .collect();
    roundtrip_symbols(&symbols, 32);
}

#[test]
fn raw_bits_round_trip() {
    let values = [
        (0u32, 0u32),
        (1, 1),
        (0, 8),
        (0xFF, 8),
        (0xDEAD_BEEF, 32),
        (5, 3),
    ];
    let mut enc = Encoder::new();
    for &(v, n) in &values {
        enc.encode_bits(v, n);
    }
    let bytes = enc.finish();

    let mut dec = Decoder::new(&bytes);
    for &(v, n) in &values {
        assert_eq!(dec.decode_bits(n), v & mask_for(n));
    }
}

#[test]
fn mixed_symbols_and_raw_bits_round_trip() {
    // A length/offset model interleaves an adaptively-coded bucket
    // symbol with fixed-probability residual bits; this is that shape.
    let plan = [(3usize, 7u32, 0b101_1010u32), (0, 0, 0), (16, 16, 0xFFFF)];
    let mut model = FreqTable::new(17);
    let mut enc = Encoder::new();
    for &(sym, bits, val) in &plan {
        let (lo, hi, tot) = model.range(sym);
        enc.encode(lo, hi, tot);
        model.update(sym);
        enc.encode_bits(val, bits);
    }
    let bytes = enc.finish();

    let mut model = FreqTable::new(17);
    let mut dec = Decoder::new(&bytes);
    for &(sym, bits, val) in &plan {
        let target = dec.target(u64::from(model.total));
        let s = model.find(target);
        assert_eq!(s, sym);
        let (lo, hi, tot) = model.range(s);
        dec.decode(lo, hi, tot);
        model.update(s);
        assert_eq!(dec.decode_bits(bits), val & mask_for(bits));
    }
}

#[test]
fn decoding_truncated_stream_does_not_panic() {
    let symbols: Vec<usize> = (0..200).map(|i| i % 5).collect();
    let mut model = FreqTable::new(5);
    let mut enc = Encoder::new();
    for &s in &symbols {
        let (lo, hi, tot) = model.range(s);
        enc.encode(lo, hi, tot);
        model.update(s);
    }
    let bytes = enc.finish();
    let truncated = &bytes[..bytes.len() / 2];

    let mut model = FreqTable::new(5);
    let mut dec = Decoder::new(truncated);
    for _ in &symbols {
        let target = dec.target(u64::from(model.total));
        let s = model.find(target);
        let (lo, hi, tot) = model.range(s);
        dec.decode(lo, hi, tot);
        model.update(s);
    }
    // No panic is the assertion: decoded symbols past the real data are
    // whatever implicit-zero bits produce, never treated as ground
    // truth here.
}

#[test]
fn encode_bit_round_trips_across_a_range_of_probabilities() {
    let plan = [
        (true, 0.5),
        (false, 0.5),
        (true, 0.99),
        (true, 0.01),
        (false, 0.99),
        (false, 0.01),
        (true, 0.999_999),
        (false, 0.000_001),
    ];
    let mut enc = Encoder::new();
    for &(bit, p) in &plan {
        enc.encode_bit(bit, p);
    }
    let bytes = enc.finish();

    let mut dec = Decoder::new(&bytes);
    for &(bit, p) in &plan {
        assert_eq!(dec.decode_bit(p), bit);
    }
}

#[test]
fn encode_bit_round_trips_the_unlikely_outcome() {
    // The expensive but load-bearing case: a bit coded against a
    // probability that says it is almost impossible must still decode
    // exactly, not just the likely bit at the same probability.
    let mut enc = Encoder::new();
    enc.encode_bit(false, 0.999);
    let bytes = enc.finish();
    let mut dec = Decoder::new(&bytes);
    assert!(!dec.decode_bit(0.999));
}

#[test]
fn encode_bit_out_of_range_probability_clamps_not_panics() {
    let mut enc = Encoder::new();
    enc.encode_bit(true, 2.0);
    enc.encode_bit(false, -1.0);
    let bytes = enc.finish();

    let mut dec = Decoder::new(&bytes);
    assert!(dec.decode_bit(2.0));
    assert!(!dec.decode_bit(-1.0));
}

#[test]
fn encode_bit_at_a_skewed_probability_costs_far_fewer_bits_than_fixed_50_50() {
    // 2000 bits, true 99% of the time: coding them at the matching
    // skewed probability should compress far below encode_bits' fixed,
    // unmodeled 50/50 split on the same sequence.
    let bits: Vec<bool> = crate::test_support::Xorshift32::new(0x0BAD_F00D)
        .take(2000)
        .map(|state| state % 100 != 0)
        .collect();

    let mut skewed = Encoder::new();
    for &bit in &bits {
        skewed.encode_bit(bit, 0.99);
    }
    let skewed_bytes = skewed.finish();

    let mut fixed = Encoder::new();
    for &bit in &bits {
        fixed.encode_bits(u32::from(bit), 1);
    }
    let fixed_bytes = fixed.finish();

    assert!(
        skewed_bytes.len() < fixed_bytes.len() / 4,
        "skewed {} bytes should be far below fixed-50/50 {} bytes for a 99%-true sequence",
        skewed_bytes.len(),
        fixed_bytes.len()
    );
}

/// Codes each `(cum_low, cum_high, total)` range, then checks the decoder's
/// `target` lands inside the range it was coded from.
fn roundtrip_ranges(ranges: &[(u64, u64, u64)]) {
    let mut enc = Encoder::new();
    for &(lo, hi, tot) in ranges {
        enc.encode(lo, hi, tot);
    }
    let bytes = enc.finish();

    let mut dec = Decoder::new(&bytes);
    for &(lo, hi, tot) in ranges {
        let target = dec.target(tot);
        assert!((lo..hi).contains(&target), "{target} outside {lo}..{hi}");
        dec.decode(lo, hi, tot);
    }
}

/// A binary tail after the boundary symbol: it reads the interval the
/// boundary symbol left behind, so a coder that renormalized it wrongly
/// desyncs here.
const BINARY_TAIL: [(u64, u64, u64); 6] = [
    (0, 1, 2),
    (1, 2, 2),
    (1, 2, 2),
    (0, 1, 2),
    (0, 1, 2),
    (1, 2, 2),
];

fn roundtrip_boundary_then_tail(boundary: (u64, u64, u64)) {
    let mut ranges = vec![boundary];
    ranges.extend_from_slice(&BINARY_TAIL);
    roundtrip_ranges(&ranges);
}

/// The first symbol narrows `[0, MASK]` to `[0, HALF]`: `high` equals
/// `HALF` exactly, so the interval still straddles the midpoint and no
/// leading bit is fixed. Renormalizing it as "top half empty"
/// (`high <= HALF`) emits a 0 that `HALF` itself contradicts.
#[test]
fn interval_ending_exactly_at_half_is_not_renormalized() {
    roundtrip_boundary_then_tail((0, HALF + 1, MASK));
}

/// The first symbol narrows `[0, MASK]` to `[QUARTER, THREE_QUARTERS]`:
/// `high` equals `THREE_QUARTERS` exactly, one past the middle-straddle
/// test's range, so the underflow shift must not fire. The mutated
/// comparison (`<=`) shifts, and the decoder desyncs from the encoder.
#[test]
fn interval_ending_exactly_at_three_quarters_is_not_shifted() {
    roundtrip_boundary_then_tail((QUARTER, THREE_QUARTERS + 1, MASK));
}

/// A decoder over no input at interval `[low, high]` holding `value`, the
/// state the decision arithmetic reads, built directly so a test reaches
/// the interval's edges without a stream that lands there.
pub(super) fn state(low: u64, high: u64, value: u64) -> Decoder<'static> {
    Decoder {
        low,
        high,
        value,
        data: &[],
        bit_pos: 0,
    }
}

/// `target_below` answers `target(BIT_SCALE) < cum` at every threshold the
/// coder can split at, on both sides of the one value where `target`'s
/// division is exact: an interval `2^30` wide puts `target`'s step from
/// `cum - 1` to `cum` between `value = cum * 2^14 - 1` and `cum * 2^14`.
/// Random states almost never land there, and `<` in place of `<=` moves
/// only those.
#[test]
fn target_below_agrees_with_target_at_every_exact_step() {
    let width = 1u64 << 30;
    let per_slot = width / BIT_SCALE;
    for cum in 1..=BIT_SCALE {
        for value in [cum * per_slot - 1, cum * per_slot] {
            let decoder = state(0, width - 1, value);
            assert_eq!(
                decoder.target_below(cum, BIT_SCALE),
                decoder.target(BIT_SCALE) < cum,
                "cum {cum}, value {value}"
            );
        }
    }
    assert!(state(0, width - 1, per_slot - 1).target_below(1, BIT_SCALE));
    assert!(!state(0, width - 1, per_slot).target_below(1, BIT_SCALE));
}

/// `target` maps `value` in `[low, high]` onto `[0, total)`: `low` is the
/// first slot, `high` the last, for any `total` up to the interval's range
/// (renormalization keeps the range above `QUARTER`). Random streams land on
/// these edges once in `range` draws, so the edges are built directly: an
/// off-by-one in the arithmetic moves only them, and an out-of-range
/// `target` is the value a caller's model lookup would index with.
#[test]
fn target_maps_the_interval_edges_onto_the_first_and_last_slot() {
    for (low, high) in [
        (0, MASK),
        (1_000, 1_000 + 4 * BIT_SCALE),
        (QUARTER, THREE_QUARTERS),
    ] {
        for total in [1, 2, 7, BIT_SCALE] {
            assert_eq!(
                state(low, high, low).target(total),
                0,
                "[{low}, {high}] / {total}"
            );
            assert_eq!(
                state(low, high, high).target(total),
                total - 1,
                "[{low}, {high}] / {total}"
            );
        }
    }
}

/// A `0.0` or `1.0` estimate, clamped from outside `[0, 1]` too, must still
/// leave the unlikely outcome a nonzero slot: `quantize_probability` clamps
/// to `1..=BIT_SCALE - 1`, and a threshold of `BIT_SCALE` (or `0`) gives the
/// other bit a zero-width range the decoder cannot find.
#[test]
fn encode_bit_round_trips_the_unlikely_outcome_at_a_certain_estimate() {
    let plan = [
        (false, 1.0),
        (true, 0.0),
        (false, 2.0),
        (true, -1.0),
        (false, f64::NAN),
        (true, f64::NAN),
    ];
    let mut enc = Encoder::new();
    for &(bit, p) in &plan {
        enc.encode_bit(bit, p);
    }
    let bytes = enc.finish();

    let mut dec = Decoder::new(&bytes);
    for &(bit, p) in &plan {
        assert_eq!(dec.decode_bit(p), bit, "p = {p}");
    }
}
