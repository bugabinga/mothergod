use super::*;
use crate::coder::binary::{BinaryDecoder, BinaryEncoder};

/// Literal runs split by copies, the shape a parse hands the literal
/// coder: text, a 16-bit ramp the two-back expert keys on,
/// and every byte value once.
fn runs() -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
    let text = b"the literal coder sees what the parse leaves behind ".repeat(4);
    let ramp: Vec<u8> = (0u16..300).flat_map(|s| (s * 37).to_le_bytes()).collect();
    let every: Vec<u8> = (0..=255).collect();
    let copies = vec![b"the ".to_vec(), vec![0x41], Vec::new()];
    (vec![text, ramp, every], copies)
}

#[test]
fn encode_then_decode_round_trips_literal_runs_between_copies() {
    let (literals, copies) = runs();
    let mut model = BitMix::new();
    let mut context = Context::default();
    let mut encoder = BinaryEncoder::new();
    for (run, copy) in literals.iter().zip(&copies) {
        for &byte in run {
            let symbol = usize::from(byte);
            let landed = model.walk(context, |mid, p| {
                let bit = symbol >= mid;
                encoder.encode(bit, p);
                bit
            });
            assert_eq!(landed, byte, "the walk lands on the byte its bits spell");
            context = context.after_literal(byte);
        }
        context = context.after_copy(copy);
    }
    let stream = encoder.finish();

    let mut model = BitMix::new();
    let mut context = Context::default();
    let mut decoder = BinaryDecoder::new(&stream);
    for (run, copy) in literals.iter().zip(&copies) {
        let landed: Vec<u8> = run
            .iter()
            .map(|_| {
                let byte = model.walk(context, |_mid, p| decoder.decode(p));
                context = context.after_literal(byte);
                byte
            })
            .collect();
        assert_eq!(&landed, run);
        context = context.after_copy(copy);
    }
}

#[test]
fn walk_lands_on_every_byte_value_with_each_probability_inside_the_clamp() {
    let mut model = BitMix::new();
    let mut context = Context::default();
    for byte in 0..=255u8 {
        let symbol = usize::from(byte);
        let landed = model.walk(context, |mid, p| {
            assert!(
                (MIN_UNITS..=MAX_UNITS).contains(&i64::from(p)),
                "coded probability {p} left the clamp"
            );
            symbol >= mid
        });
        assert_eq!(landed, byte);
        context = context.after_literal(byte);
    }
}

#[test]
fn the_walk_hands_its_coder_the_bisection_midpoints_for_every_byte() {
    let mut model = BitMix::new();
    for byte in 0..=255u8 {
        let symbol = usize::from(byte);
        let mut mids = Vec::new();
        model.walk(Context::default(), |mid, _| {
            mids.push(mid);
            symbol >= mid
        });
        // The oracle: halve `[lo, hi)` toward the byte, eight times.
        let (mut lo, mut hi) = (0, bittree::ALPHABET);
        let mut expected = Vec::new();
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            expected.push(mid);
            if symbol >= mid {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        assert_eq!(mids, expected, "byte {byte}");
    }
}

#[allow(
    clippy::disallowed_methods,
    reason = "test oracle: the cost of a decision, which no stream depends on"
)]
fn cost_bits(bit: bool, p: f64) -> f64 {
    -(if bit { p } else { 1.0 - p }).log2()
}

#[test]
fn a_byte_repeated_under_one_context_gets_cheaper() {
    let mut model = BitMix::new();
    let context = Context {
        prev1: b'q',
        prev2: b'e',
        after_copy: false,
    };
    let symbol = usize::from(b'u');
    let mut price = || {
        let mut bits = 0.0;
        model.walk(context, |mid, p| {
            let bit = symbol >= mid;
            bits += cost_bits(bit, real(i64::from(p)));
            bit
        });
        bits
    };
    let first = price();
    let later = (0..40).map(|_| price()).last().expect("forty prices");
    assert!(
        first > 6.0,
        "a fresh model prices a byte near 8 bits: {first}"
    );
    assert!(
        later < 1.0,
        "forty repeats leave the byte under a bit: {later}"
    );
}

/// A fixed-point probability as a real.
#[allow(
    clippy::cast_precision_loss,
    reason = "a probability in units is at most 2^24, exact"
)]
fn real(units: i64) -> f64 {
    units as f64 / f64::from(1u32 << UNIT_BITS)
}

#[test]
fn the_stretch_table_holds_the_clamped_stretch_rounded_to_its_fixed_point() {
    let table = Tables::build().stretch;
    let last = STRETCH_STEPS as usize;
    assert_eq!(table.len(), last + 1);
    assert_eq!(table[last / 2], 0, "stretch of one half is zero");
    assert_eq!(table[0], -table[last], "the clamp is symmetric");
    let half_step = 0.5 / f64::from(1u32 << STRETCH_BITS);
    for (i, &value) in (0u32..).zip(&table) {
        let want = stretch(clamp_probability(f64::from(i) / f64::from(STRETCH_STEPS)));
        let got = from_stretch(i64::from(value));
        assert!(
            (got - want).abs() <= half_step,
            "entry {i}: {got} against {want}"
        );
    }
}

#[test]
fn the_squash_table_follows_squash_within_rounding_and_holds_the_clamp_past_its_span() {
    let table = Tables::build().squash;
    assert_eq!(squash_index(0), table.len() / 2);
    assert_eq!(table[squash_index(0)], to_units(0.5));
    assert_eq!(squash_index(i64::MIN), 0);
    assert_eq!(squash_index(-SQUASH_HALF - 1), 0);
    assert_eq!(squash_index(SQUASH_HALF), table.len() - 1);
    assert_eq!(squash_index(i64::MAX), table.len() - 1);
    assert_eq!(i64::from(table[0]), MIN_UNITS);
    assert_eq!(i64::from(table[table.len() - 1]), MAX_UNITS);
    let half_unit = real(1) / 2.0;
    for x in -SQUASH_HALF..SQUASH_HALF {
        let got = real(i64::from(table[squash_index(x)]));
        let want = clamp_probability(squash(from_stretch(x)));
        assert!(
            (got - want).abs() <= half_unit,
            "x {x}: {got} against {want}"
        );
    }
}

#[test]
fn every_model_reads_the_one_process_wide_table_pair() {
    let (a, b) = (BitMix::new(), BitMix::new());
    assert!(std::ptr::eq(a.tables, b.tables), "built once, shared");
}

#[test]
fn each_reciprocal_is_its_rate_rounded() {
    for (count, &reciprocal) in (0u32..).zip(&RECIPROCALS) {
        let exact = f64::from(1u32 << RECIPROCAL_BITS) / (f64::from(count) + 1.5);
        let got = f64::from(u32::try_from(reciprocal).expect("below 2^24"));
        assert!(
            (got - exact).abs() <= 0.5,
            "count {count}: {got} against {exact}"
        );
    }
}

#[test]
fn a_slot_rounds_its_probability_to_the_nearest_stretch_entry() {
    let at = |p: u32| p << COUNT_BITS;
    let slots = Slots(vec![
        Slots::FRESH,
        at(0),
        at(511),
        at(512),
        at((1 << PROBABILITY_BITS) - 1) | 7,
    ]);
    let steps = STRETCH_STEPS as usize;
    assert_eq!(slots.stretch_index(0), steps / 2, "fresh is one half");
    assert_eq!(slots.stretch_index(1), 0);
    assert_eq!(slots.stretch_index(2), 0, "under half a step rounds down");
    assert_eq!(slots.stretch_index(3), 1, "half a step rounds up");
    assert_eq!(slots.stretch_index(4), steps, "the top, whatever the count");
}

#[test]
fn a_slot_follows_the_float_counter_rule_within_its_resolution() {
    // The reference is `cm_path::Counter`'s rule in f64. Each integer step
    // floors, at most 2^-22 off, and the error decays at the step's own
    // rate, so it stays under about COUNTER_LIMIT * 2^-22.
    let mut slots = Slots::try_new(1).expect("one slot");
    let mut p = 0.5f64;
    let mut count = 0u16;
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    for step in 0..3_000 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let bit = (state >> 33) % 10 < 7;
        slots.update(0, bit);
        p += (f64::from(u8::from(bit)) - p) / (f64::from(count) + 1.5);
        count = (count + 1).min(COUNTER_LIMIT);
        let got = f64::from(slots.0[0] >> COUNT_BITS) / f64::from(1u32 << PROBABILITY_BITS);
        assert!((got - p).abs() < 1e-3, "step {step}: {got} against {p}");
        assert_eq!(
            slots.0[0] % (1 << COUNT_BITS),
            u32::from(count),
            "step {step}"
        );
    }
}

#[test]
fn a_slot_stays_inside_its_field_under_a_run_of_either_bit() {
    // At the count limit a slot moves 1 / 1024.5 of its gap a step, so
    // 30,000 steps close the gap to under 2^-40 of where it started.
    let mut slots = Slots::try_new(1).expect("one slot");
    for _ in 0..30_000 {
        slots.update(0, true);
    }
    let high = slots.0[0] >> COUNT_BITS;
    assert!(high < 1 << PROBABILITY_BITS, "{high}");
    // The step floors, so a run of ones stalls once a step rounds to zero,
    // about 2^10 short of the top: one stretch entry below it.
    assert!(
        slots.stretch_index(0) + 1 >= STRETCH_STEPS as usize,
        "{high}"
    );
    for _ in 0..30_000 {
        slots.update(0, false);
    }
    assert_eq!(
        slots.stretch_index(0),
        0,
        "a run of zeros reaches the bottom"
    );
}

#[test]
fn mix_is_the_fixed_point_dot_and_train_moves_it_toward_the_target() {
    let weights = [INITIAL_WEIGHT; INPUTS];
    let one = 1 << STRETCH_BITS;
    let inputs = [-2 * one, 0, BIAS];
    assert_eq!(
        mix(&weights, &inputs),
        (i64::from(INITIAL_WEIGHT) * i64::from(-2 * one + BIAS)) >> WEIGHT_BITS
    );
    let p = i64::from(to_units(0.3));

    let mut up = weights;
    train(&mut up, &inputs, UNIT, p);
    assert!(
        mix(&up, &inputs) > mix(&weights, &inputs),
        "a one pulls the dot up"
    );
    assert_eq!(up[1], weights[1], "a zero input keeps its weight");
    let step = f64::from(up[0] - weights[0]) / f64::from(1u32 << WEIGHT_BITS);
    assert!((step + 2.0 * MIXER_RATE * 0.7).abs() < 2e-3, "step {step}");

    let mut down = weights;
    train(&mut down, &inputs, 0, p);
    assert!(
        mix(&down, &inputs) < mix(&weights, &inputs),
        "a zero pulls it down"
    );
}
