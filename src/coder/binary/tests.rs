use super::*;
use crate::test_support::Xorshift32;

/// Certainty in [`PROBABILITY_BITS`] fixed point.
const ONE: u32 = 1 << PROBABILITY_BITS;

/// `count` bits, each with the probability it was coded at, the bit drawn
/// at that probability so a coded stream approaches its ideal length.
/// Every eighth probability sits at an edge, `0`, certainty, or
/// `u32::MAX` past it, where [`threshold`]'s clamp leaves the unlikely side
/// one unit wide, and its bit is drawn uniformly so the unlikely side is
/// coded too.
fn bits_at_probabilities(seed: u32, count: usize) -> Vec<(bool, u32)> {
    let mut rng = Xorshift32::new(seed);
    let mut draw = move || rng.next().expect("endless");
    (0..count)
        .map(|i| {
            if i % 8 == 7 {
                let p = [0, ONE, u32::MAX][draw() as usize % 3];
                (draw() % 2 == 1, p)
            } else {
                let p = draw() % ONE;
                (draw() % ONE < p, p)
            }
        })
        .collect()
}

fn encode(bits: &[(bool, u32)]) -> Vec<u8> {
    let mut encoder = BinaryEncoder::new();
    for &(bit, p) in bits {
        encoder.encode(bit, p);
    }
    encoder.finish()
}

fn assert_round_trips(bits: &[(bool, u32)]) {
    let stream = encode(bits);
    let mut decoder = BinaryDecoder::new(&stream);
    for (i, &(bit, p)) in bits.iter().enumerate() {
        assert_eq!(decoder.decode(p), bit, "bit {i} at p {p}");
    }
}

#[test]
fn bits_round_trip_at_every_probability_including_the_clamped_edges() {
    assert_round_trips(&bits_at_probabilities(0x2B1A_7C3D, 200_000));
}

#[test]
fn an_empty_stream_is_empty_and_round_trips() {
    assert_round_trips(&[]);
    assert_eq!(encode(&[]), Vec::<u8>::new());
}

/// The flush `finish` replaced: `low` as it stands through five shifts,
/// the four bytes of its low word and no more.
fn full_flush(bits: &[(bool, u32)]) -> Vec<u8> {
    let mut encoder = BinaryEncoder::new();
    for &(bit, p) in bits {
        encoder.encode(bit, p);
    }
    for _ in 0..5 {
        encoder.shift_low();
    }
    encoder.out
}

/// Short streams hit the flush's cases: a carry out of `low`, a held
/// `0xFF` run behind the cache, a multiple of `2^32` inside the interval,
/// and an interval holding only multiples of `2^24`. Each decodes to its
/// bits, ends in no zero byte (which the decoder supplies), and is no
/// longer than the full four-byte flush, and over 4,000 streams saves
/// more than two bytes of it a stream.
#[test]
fn the_trimmed_flush_decodes_the_same_bits_in_at_most_the_full_flushs_bytes() {
    let mut rng = Xorshift32::new(0x0F1A_5400);
    let mut saved = 0;
    for count in (0..64).cycle().take(4_000) {
        let seed = rng.next().expect("endless");
        let bits = bits_at_probabilities(seed, count);
        let stream = encode(&bits);
        let full = full_flush(&bits);
        assert!(stream.last() != Some(&0), "seed {seed:#x} count {count}");
        assert!(stream.len() <= full.len(), "seed {seed:#x} count {count}");
        saved += full.len() - stream.len();
        let mut decoder = BinaryDecoder::new(&stream);
        for (i, &(bit, p)) in bits.iter().enumerate() {
            assert_eq!(decoder.decode(p), bit, "seed {seed:#x} bit {i}");
        }
    }
    assert!(saved > 4_000 * 2, "saved {saved} bytes over 4000 streams");
}

/// `shift_low`'s three cases from a set state: a carry adds one to the
/// held byte and turns every held `0xFF` to `0x00`; no carry writes them
/// as they are; a top byte of `0xFF` is held, not written.
#[test]
fn shift_low_writes_held_bytes_plus_the_carry_and_holds_an_ff() {
    let shifted = |low: u64| {
        let mut encoder = BinaryEncoder {
            low,
            cache: 0x12,
            pending: 2,
            primed: true,
            ..BinaryEncoder::new()
        };
        encoder.shift_low();
        (encoder.out, encoder.cache, encoder.pending, encoder.low)
    };
    assert_eq!(
        shifted((1 << 32) | 0x3456_789A),
        (vec![0x13, 0x00, 0x00], 0x34, 0, 0x5678_9A00)
    );
    assert_eq!(
        shifted(0x3456_789A),
        (vec![0x12, 0xFF, 0xFF], 0x34, 0, 0x5678_9A00)
    );
    assert_eq!(shifted(0xFF56_789A), (Vec::new(), 0x12, 3, 0x5678_9A00));
}

/// Bits drawn at the probability they are coded at, so the ideal is the
/// stream's entropy and a split that misreads the threshold codes longer.
#[test]
#[allow(
    clippy::disallowed_methods,
    reason = "test oracle: the ideal length, which no stream depends on"
)]
fn the_coded_length_stays_within_a_tenth_of_a_percent_of_the_ideal() {
    let bits: Vec<(bool, u32)> = bits_at_probabilities(0x00DD_BA11, 200_000)
        .into_iter()
        .filter(|&(_, p)| p < ONE && threshold(p) > 1)
        .collect();
    let ideal: f64 = bits
        .iter()
        .map(|&(bit, p)| {
            let one = f64::from(threshold(p)) / 65_536.0;
            -(if bit { one } else { 1.0 - one }).log2()
        })
        .sum();
    #[allow(
        clippy::cast_precision_loss,
        reason = "a test stream's bit count is far under 2^53"
    )]
    let coded = (encode(&bits).len() * 8) as f64;
    assert!(
        coded <= ideal * 1.001 + 32.0,
        "coded {coded} bits against an ideal {ideal}"
    );
}

#[test]
fn a_truncated_stream_decodes_without_panic() {
    let bits = bits_at_probabilities(0x5EED, 4_000);
    let stream = encode(&bits);
    for cut in [0, 1, 3, stream.len() / 2, stream.len() - 1] {
        let mut decoder = BinaryDecoder::new(&stream[..cut]);
        for &(_, p) in &bits {
            let _ = decoder.decode(p);
        }
    }
}

#[test]
fn arbitrary_bytes_decode_without_panic_at_every_probability() {
    let mut rng = Xorshift32::new(0xBAD_F00D);
    let noise: Vec<u8> = (0..4_096)
        .map(|_| rng.next().expect("endless").to_le_bytes()[0])
        .collect();
    for data in [&[0xFF; 64][..], &[0x00; 64][..], &noise[..]] {
        let mut decoder = BinaryDecoder::new(data);
        for (_, p) in bits_at_probabilities(7, 20_000) {
            let _ = decoder.decode(p);
        }
    }
}

#[test]
fn split_leaves_both_sides_nonzero_at_the_extremes() {
    for range in [TOP, TOP + 0xFFFF, u32::MAX] {
        for threshold in [1, 0x8000, 0xFFFF] {
            let bound = split(range, threshold);
            assert!(
                bound >= range >> 16,
                "range {range:#x} threshold {threshold}"
            );
            assert!(
                range - bound >= range >> 16,
                "range {range:#x} threshold {threshold}"
            );
        }
    }
}

#[cfg(not(miri))]
mod proptests;
