use super::*;
use crate::codec::{Extent, MAX_DECODED_LEN, SELECTOR_LEN};
use crate::stream_payload::{EXTENT_PREFIX_LEN, declared_extent};
use crate::test_support::Xorshift32;

/// Every probability `model` hands `code_bit` while walking `data`, the
/// driver's order: each byte after its prefix under the literal context.
fn probabilities(model: &mut CmPath, data: &[u8]) -> Vec<f64> {
    let mut seen = Vec::new();
    let mut context = Context::default();
    for (position, &byte) in data.iter().enumerate() {
        let symbol = usize::from(byte);
        model.walk(context, &data[..position], |mid, p| {
            seen.push(p);
            symbol >= mid
        });
        context = context.after_literal(byte);
    }
    seen
}

fn random_bytes(seed: u32, len: usize) -> Vec<u8> {
    Xorshift32::new(seed)
        .take(len)
        .map(|x| x.to_le_bytes()[0])
        .collect()
}

fn round_trips(data: &[u8]) {
    let stream = encode(data);
    let len = u32::try_from(data.len()).expect("a test input is far below 4 GiB");
    assert_eq!(decode(&stream, len, MAX_DECODED_LEN).as_deref(), Ok(data));
}

/// A fresh mixer weighs the literal model 1 and every other input 0, so
/// the first decision codes at the literal model's probability. Only the
/// first: the bias input is never 0, so its weight learns from the first
/// bit on.
///
/// Up to the fresh calibration's error: its bins interpolate `squash`
/// linearly at nodes `h = 2 stretch(1 - MIN_PROBABILITY) / 32`, about 0.52
/// apart in the logit domain, so a fresh table moves `p` by at most
/// `h^2 / 8` times `squash''`'s peak `1 / (6 sqrt 3)`, 3.26e-3. It is
/// exact only at a node, and the literal model's first probability is not
/// one. A mixer weighing the literal model 0 codes 1/2 here, about 0.012
/// away, so the bound still tells the two apart.
#[test]
fn a_fresh_model_codes_the_first_decision_at_the_literal_models_probability() {
    let byte = b'q';
    let mut literal_p = Vec::new();
    BitMix::new().walk(Context::default(), |mid, units| {
        literal_p.push(literal_probability(units));
        usize::from(byte) >= mid
    });

    let p = probabilities(&mut CmPath::new(), &[byte]);

    assert_eq!(p.len(), literal_p.len());
    assert!(
        (p[0] - literal_p[0]).abs() < 3.3e-3,
        "weight 1 on the literal model, 0 elsewhere: {} vs {}",
        p[0],
        literal_p[0]
    );
}

#[test]
fn every_probability_is_inside_the_floor_and_a_rerun_walks_identically() {
    let data: Vec<u8> = (0u32..3000)
        .map(|i| u8::try_from(i * 7 % 251).expect("below 251"))
        .collect();
    let first = probabilities(&mut CmPath::new(), &data);
    let second = probabilities(&mut CmPath::new(), &data);
    assert!(
        first
            .iter()
            .all(|p| (MIN_PROBABILITY..=1.0 - MIN_PROBABILITY).contains(p))
    );
    assert_eq!(first, second, "no state leaks between fresh models");
}

/// The match model is what a whole-stream path has that the literal model
/// alone lacks: on a long verbatim repeat of random bytes, which no short
/// context predicts, the second copy must code far smaller than the
/// first, measured as real coded bytes.
#[test]
fn a_verbatim_repeat_of_random_bytes_codes_a_fraction_of_its_first_copy() {
    let half = random_bytes(0x2545_f491, 4000);
    let once = encode(&half).len();
    let twice = encode(&[half.as_slice(), half.as_slice()].concat()).len();
    assert!(twice - once < once / 8, "first {once}, both {twice}");
}

#[test]
fn round_trips_nothing_one_byte_and_every_byte_value() {
    round_trips(&[]);
    round_trips(&[0]);
    round_trips(&[255]);
    round_trips(&(0..=255).collect::<Vec<u8>>());
}

#[test]
fn round_trips_text_repeats_runs_and_noise() {
    let text = b"the quick brown fox jumps over the lazy dog; pack my box with five \
        dozen liquor jugs. "
        .repeat(60);
    round_trips(&text);
    round_trips(&vec![b'!'; 20_000]);
    round_trips(&random_bytes(7, 20_000));
    let half = random_bytes(11, 3000);
    round_trips(&[half.as_slice(), &text, half.as_slice()].concat());
}

/// Fixed-width records whose fields recur by column, and interleaved
/// 16-bit samples: the data classes the record and sparse contexts read
/// (`research/JOURNAL.md` S2-A151), round tripped, with the record length
/// found on the way.
#[test]
fn round_trips_fixed_width_records_and_interleaved_samples() {
    let mut noise = Xorshift32::new(29);
    let records: Vec<u8> = (0u32..800)
        .flat_map(|row| {
            let id = row.to_le_bytes();
            let flags = u8::try_from(row % 3).expect("below 3");
            let reading = noise.next().expect("an endless stream").to_le_bytes()[0];
            [
                id[0], id[1], 0, 0, b'|', flags, reading, b'\n', 0x7f, 0x01, 0, 0, 0, b'#',
            ]
        })
        .collect();
    round_trips(&records);
    let mut records_seen = Records::new();
    for &b in &records {
        records_seen.push(b);
    }
    assert_eq!(records_seen.length, 14, "every row is 14 bytes");

    let samples: Vec<u8> = (0i32..6000)
        .flat_map(|i| {
            let left = i16::try_from(i * 7 % 2001 - 1000).expect("within i16");
            let right = left.wrapping_neg();
            [left.to_le_bytes(), right.to_le_bytes()].concat()
        })
        .collect();
    round_trips(&samples);
}

/// Matches longer than [`MATCH_VERIFY_LIMIT`] and past the last
/// [`length_bucket`]: the match model grows them a byte at a time on both
/// sides.
#[test]
fn round_trips_a_repeat_longer_than_the_verify_limit() {
    let block = random_bytes(3, 3 * MATCH_VERIFY_LIMIT);
    round_trips(&block.repeat(4));
}

/// Panics unless [`decode`]'s expansion floor refuses one byte from an
/// empty stream. A test whose next call leans on the floor to refuse a
/// multi-MiB length calls this first: with the floor disarmed that call
/// walks the whole length, minutes at the test profile's opt-level, and
/// the mutation run records a timeout where a failure is meant (#1621).
fn assert_the_floor_is_armed() {
    assert_eq!(
        decode(&[], 1, MAX_DECODED_LEN),
        Err(Error::Truncated),
        "the expansion floor is disarmed"
    );
}

#[test]
fn decode_rejects_a_length_over_its_bound_before_any_work() {
    assert_eq!(
        decode(&[], 1001, 1000),
        Err(Error::TooLarge {
            len: 1001,
            max: 1000
        })
    );
    assert_eq!(
        decode(&[], u32::MAX, MAX_OUTPUT_LEN),
        Err(Error::TooLarge {
            len: u32::MAX,
            max: MAX_OUTPUT_LEN
        })
    );
}

/// A caller's bound past [`MAX_OUTPUT_LEN`] buys it nothing: issue
/// #1808's `u32::MAX` would otherwise reach 4 GiB of output and work, and
/// [`MAX_DECODED_LEN`] 16 times the ceiling's measured worst case. The
/// ceiling itself is admitted, so the empty stream falls to the floor
/// instead.
#[test]
fn decode_caps_a_callers_bound_at_the_output_ceiling() {
    for bound in [MAX_DECODED_LEN, u32::MAX] {
        assert_eq!(
            decode(&[], MAX_OUTPUT_LEN + 1, bound),
            Err(Error::TooLarge {
                len: MAX_OUTPUT_LEN + 1,
                max: MAX_OUTPUT_LEN
            }),
            "bound {bound}"
        );
        assert_the_floor_is_armed();
        assert_eq!(
            decode(&[], MAX_OUTPUT_LEN, bound),
            Err(Error::Truncated),
            "bound {bound}"
        );
    }
}

/// Issue #1808's repro, an empty stream declaring 4 MiB, cost 17.5 s of
/// walks; the floor refuses it, and every stream short of one byte per
/// [`MAX_EXPANSION`] output bytes, before any work.
#[test]
fn decode_refuses_a_stream_too_short_for_its_length() {
    assert_the_floor_is_armed();
    assert_eq!(decode(&[], 4 << 20, MAX_DECODED_LEN), Err(Error::Truncated));
    assert_eq!(
        decode(&[0], MAX_EXPANSION + 1, MAX_DECODED_LEN),
        Err(Error::Truncated)
    );
    let at_the_floor = decode(&[0], MAX_EXPANSION, MAX_DECODED_LEN).expect("one byte holds it");
    assert_eq!(u32::try_from(at_the_floor.len()), Ok(MAX_EXPANSION));
    assert_eq!(decode(&[], 0, MAX_DECODED_LEN), Ok(Vec::new()));
}

/// The floor's worst case, independent of how well the model learns:
/// every node of every byte coded at the clamp's certainty, the cheapest
/// [`encode`] can ever code one. The stream still holds more than one
/// byte per [`MAX_EXPANSION`] output bytes, at the 1157-byte crossover
/// [`MAX_EXPANSION`]'s doc derives and far past it.
#[test]
fn the_cheapest_possible_stream_stays_above_the_floor() {
    for len in [0u32, 1, 1156, 1157, 1158, 4097, 1 << 20] {
        let mut encoder = Encoder::new();
        for node in 0..8 * len {
            let bit = node % 3 == 0;
            encoder.encode_bit(bit, clamp_probability(f64::from(u8::from(bit))));
        }
        let stream = encoder.finish();
        assert!(
            u64::from(len) <= u64::from(MAX_EXPANSION) * stream.len() as u64,
            "{len} bytes in a {}-byte stream",
            stream.len()
        );
    }
}

/// Hard rule 2: any stream decodes to exactly the length asked for, a
/// truncated or flipped one to wrong bytes, never a panic.
#[test]
fn damaged_streams_decode_to_the_asked_length_without_panicking() {
    let data = b"abcabcabd".repeat(200);
    let stream = encode(&data);
    let len = u32::try_from(data.len()).expect("a test input is far below 4 GiB");

    for cut in [1, stream.len() / 2, stream.len() - 1] {
        let decoded = decode(&stream[..cut], len, MAX_DECODED_LEN).expect("only the bound fails");
        assert_eq!(decoded.len(), data.len());
    }
    let mut flipped = stream.clone();
    flipped[stream.len() / 3] ^= 0x10;
    let decoded = decode(&flipped, len, MAX_DECODED_LEN).expect("only the bound fails");
    assert_eq!(decoded.len(), data.len());
    assert_ne!(decoded, data, "a flipped bit changes what decodes");

    let noise = random_bytes(5, 512);
    let decoded = decode(&noise, 4096, MAX_DECODED_LEN).expect("only the bound fails");
    assert_eq!(decoded.len(), 4096);
}

#[test]
fn the_match_model_predicts_only_from_a_verified_earlier_context() {
    let mut model = MatchModel::try_new().unwrap();
    let data = b"abcdefgh--abcdefgX";
    let predictions: Vec<_> = (0..data.len()).map(|i| model.predict(&data[..i])).collect();

    assert!(
        predictions[..16].iter().all(Option::is_none),
        "{predictions:?}"
    );
    assert_eq!(
        predictions[16],
        Some((b'g', 6)),
        "abcdef recurs, g follows it"
    );
    assert_eq!(
        predictions[17],
        Some((b'h', 7)),
        "the hit extends the match"
    );
    assert_eq!(
        model.predict(data),
        None,
        "X broke the match, nothing recurs"
    );
}

#[test]
fn length_buckets_are_monotone_and_in_range() {
    let buckets: Vec<usize> = (0..1000).map(length_bucket).collect();
    assert!(buckets.windows(2).all(|w| w[0] <= w[1]));
    assert_eq!(buckets[0], 0);
    assert_eq!(*buckets.last().unwrap(), LENGTH_BUCKETS - 1);
    for (length, bucket) in [
        (15, 15),
        (16, 16),
        (31, 16),
        (32, 17),
        (64, 18),
        (127, 18),
        (128, 19),
        (255, 19),
        (256, 20),
    ] {
        assert_eq!(length_bucket(length), bucket, "length {length}");
    }
}

/// Every length bucket maps into the mixer's [`MATCH_CLASSES`], none,
/// short or long, at the boundary the doc names.
#[test]
fn match_classes_split_none_short_and_long() {
    let classes: Vec<usize> = (0..LENGTH_BUCKETS).map(match_class).collect();
    assert!(classes.windows(2).all(|w| w[0] <= w[1]));
    assert!(classes.iter().all(|&c| c < MATCH_CLASSES));
    assert_eq!(
        [0, 1, 15, 16, LENGTH_BUCKETS - 1].map(match_class),
        [0, 1, 1, 2, 2]
    );
}

#[test]
fn a_check_is_the_hashs_top_sixteen_bits() {
    assert_eq!(check_of(0xabcd_0000_0000_1234), 0xabcd);
    assert_eq!(check_of(0x0000_ffff_ffff_ffff), 0);
}

/// [`Slot::update`] as it read before [`nearest`] replaced `f64::round`:
/// the oracle the update must equal bit for bit, because every slot feeds
/// the coded stream.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the oracle's own cast, kept verbatim"
)]
fn slot_updated_by_round(slot: Slot, bit: bool) -> Slot {
    let (p, count) = adapt(slot.p(), slot.count(), bit);
    let max = (1u32 << PROBABILITY_BITS) - 1;
    let units = (p * f64::from(1u32 << PROBABILITY_BITS))
        .round()
        .min(f64::from(max)) as u32;
    Slot((units << COUNT_BITS) | u32::from(count))
}

/// Every unit at the counts where `adapt`'s step is largest and at its
/// limit, then random states: the edges of the probability field (zero,
/// one unit, the top unit) and every residue a stride reaches.
#[test]
fn a_slot_updates_as_round_did_bit_for_bit() {
    let units_max = (1u32 << PROBABILITY_BITS) - 1;
    let counts = [0, 1, 2, COUNTER_LIMIT - 1, COUNTER_LIMIT];
    let units = (0..=units_max)
        .step_by(if cfg!(miri) { 65_521 } else { 127 })
        .chain([1, 2, units_max - 1, units_max]);
    for unit in units {
        for count in counts {
            for bit in [false, true] {
                let slot = Slot((unit << COUNT_BITS) | u32::from(count));
                let mut updated = slot;
                updated.update(bit);
                assert_eq!(updated, slot_updated_by_round(slot, bit), "{slot:?} {bit}");
            }
        }
    }
    let mut rng = Xorshift32::new(0x5107);
    for _ in 0..if cfg!(miri) { 1_000 } else { 200_000 } {
        let word = rng.next().unwrap();
        let count = u16::try_from(word % (u32::from(COUNTER_LIMIT) + 1)).unwrap();
        let slot = Slot((word & !((1 << COUNT_BITS) - 1)) | u32::from(count));
        let bit = word & (1 << COUNT_BITS) != 0;
        let mut updated = slot;
        updated.update(bit);
        assert_eq!(updated, slot_updated_by_round(slot, bit), "{slot:?} {bit}");
    }
}

/// A followed match grows a byte per hit, past the verify limit that caps
/// the lookup that found it: the model follows its match, it does not
/// re-find it.
#[test]
fn a_followed_match_grows_past_the_verify_limit() {
    let block = random_bytes(13, 2 * MATCH_VERIFY_LIMIT);
    let data = block.repeat(2);
    let mut model = MatchModel::try_new().unwrap();
    let mut longest = 0;
    for i in 0..data.len() {
        if let Some((byte, length)) = model.predict(&data[..i]) {
            assert_eq!(byte, data[i], "a verbatim repeat predicts every byte");
            longest = longest.max(length);
        }
    }
    assert_eq!(longest, data.len() - 1 - block.len());
}

/// The coded stream of one mixed input, pinned: text, noise, a run and a
/// repeat longer than the verify limit, so every input of the mixer
/// speaks, then more noise than the order tables hold, so contexts collide
/// and evict and the hash decides which. The journal's numbers for this path (S2-A133 to S2-A138,
/// S2-A150 to S2-A152) were
/// read through this model, and the wiring slice ships the model that
/// produced them; a change here is a new candidate, re-read on train and
/// sealed, and this pin moves with its journal entry. Also a determinism
/// check: every lane that runs the suite codes the same bytes.
#[test]
fn the_coded_stream_of_a_mixed_input_is_pinned() {
    let text = b"the quick brown fox jumps over the lazy dog; pack my box with five \
        dozen liquor jugs. "
        .repeat(40);
    let noise = random_bytes(17, 2 * MATCH_VERIFY_LIMIT);
    let data = [
        text.as_slice(),
        &noise,
        &[b'='; 300],
        &noise,
        &text[..1000],
        &random_bytes(19, 1 << 16),
    ]
    .concat();

    let stream = encode(&data);

    assert_eq!(
        (stream.len(), crate::crc32::crc32(&stream)),
        (66_674, 4_167_910_815),
        "the model changed: re-read it as a candidate"
    );
}

/// [`Words::word`] by its definition, scanning `prefix` back: the letters
/// since the last non-letter, after that non-letter when one exists.
fn word_by_scan(prefix: &[u8]) -> u64 {
    let start = prefix
        .iter()
        .rposition(|b| !b.is_ascii_alphabetic())
        .unwrap_or(0);
    prefix[start..].iter().fold(mix64(WORD_SEED), |h, b| {
        mix64(h ^ u64::from(b.to_ascii_lowercase()))
    })
}

/// [`Words::bigram`] by its definition: the last letter run before the
/// current one, a space, then the current run.
fn bigram_by_scan(prefix: &[u8]) -> u64 {
    let letters_end = |end: usize| {
        prefix[..end]
            .iter()
            .rposition(|b| !b.is_ascii_alphabetic())
            .map_or(0, |i| i + 1)
    };
    let current = letters_end(prefix.len());
    let gap = prefix[..current]
        .iter()
        .rposition(u8::is_ascii_alphabetic)
        .map_or(0, |i| i + 1);
    let previous = letters_end(gap);
    prefix[previous..gap]
        .iter()
        .chain(b" ")
        .chain(&prefix[current..])
        .fold(mix64(BIGRAM_SEED), |h, b| {
            mix64(h ^ u64::from(b.to_ascii_lowercase()))
        })
}

/// [`Words`] after pushing every byte of `prefix`.
fn words_after(prefix: &[u8]) -> Words {
    let mut words = Words::new();
    for &b in prefix {
        words.push(b);
    }
    words
}

/// The one-byte-at-a-time state is its definition at every prefix, so a
/// walk's cost does not grow with a word's length (hard rule 2: a run of
/// letters the length of a frame must not make decode quadratic).
#[test]
fn words_pushed_a_byte_at_a_time_equal_their_definition_at_every_prefix() {
    let text = b"Ab cd,  EF.gh\n12ij kl--MN op qrstuvwxyz \x00\xffzz"
        .iter()
        .copied()
        .chain(
            random_bytes(23, 400)
                .iter()
                .map(|b| b"aZ .9"[usize::from(*b) % 5]),
        )
        .collect::<Vec<u8>>();
    let mut words = Words::new();
    for end in 0..=text.len() {
        let prefix = &text[..end];
        assert_eq!(words.word, word_by_scan(prefix), "word after {end} bytes");
        assert_eq!(
            words.bigram,
            bigram_by_scan(prefix),
            "bigram after {end} bytes"
        );
        if let Some(&b) = text.get(end) {
            words.push(b);
        }
    }
}

#[test]
fn the_word_context_folds_case_and_keys_on_the_byte_before() {
    assert_eq!(words_after(b"x Cat").word, words_after(b"x cAT").word);
    assert_ne!(words_after(b"x cat").word, words_after(b"-cat").word);
    assert_eq!(
        words_after(b"one.").word,
        words_after(b"two.").word,
        "a non-letter starts a fresh word"
    );
}

#[test]
fn the_word_pair_skips_the_gap_and_forgets_the_word_before_the_pair() {
    assert_eq!(
        words_after(b"the, cat").bigram,
        words_after(b"THE cat").bigram
    );
    assert_eq!(
        words_after(b"a the cat").bigram,
        words_after(b"b the cat").bigram
    );
    assert_ne!(
        words_after(b"the cat").bigram,
        words_after(b"dog cat").bigram
    );
    assert_eq!(
        words_after(b"the cat ").bigram,
        words_after(b"cat:").bigram,
        "once a word ends it is the previous one, the current empty"
    );
}

/// [`Records`] after pushing every byte of `prefix`.
fn records_after(prefix: &[u8]) -> Records {
    let mut records = Records::new();
    for &b in prefix {
        records.push(b);
    }
    records
}

/// A length needs four evenly spaced occurrences of one value, three equal
/// gaps; three occurrences, unequal gaps or a run (gap one) set none.
#[test]
fn a_record_length_is_three_equal_gaps_above_one() {
    assert_eq!(records_after(b"x..x..x..").length, 0, "two gaps");
    assert_eq!(records_after(b"x..x..x..x").length, 3);
    assert_eq!(records_after(b"x..x...x..x").length, 0, "unequal gaps");
    assert_eq!(records_after(b"aaaaaaaa").length, 0, "a run is no record");
    assert_eq!(
        records_after(b"x..x..x..x.y.y.y.y").length,
        2,
        "the latest detection wins"
    );
}

/// A length is a gap between two pushed bytes, so it never reaches past
/// the prefix, and [`Records::above`] reads the byte one or two lengths
/// back or `0` where the prefix is too short.
#[test]
fn above_reads_whole_records_back_or_nothing() {
    let prefix = b"ab-ab-ab-ab-";
    let records = records_after(prefix);
    assert_eq!(records.length, 3);
    assert!(records.length <= records.seen);
    assert_eq!(records.above(prefix, 1), u64::from(b'a') + 1);
    assert_eq!(records.above(prefix, 2), u64::from(b'a') + 1);
    assert_eq!(
        records.above(&prefix[..4], 2),
        0,
        "two records reach before the start"
    );
    assert_eq!(Records::new().above(prefix, 1), 0, "no length, no column");
}

/// The column is the predicted byte's position modulo the record length,
/// counted from the stream's start, and `0` before any length is known.
#[test]
fn a_column_counts_positions_modulo_the_record_length() {
    assert_eq!(Records::new().column(), 0);
    assert_eq!(records_after(b"x..x..x..").column(), 0, "no length yet");
    let prefix = b"ab-ab-ab-ab-";
    for extra in 0..6 {
        let records = records_after(&[prefix.as_slice(), &b"ab-ab-"[..extra]].concat());
        assert_eq!(records.length, 3);
        assert_eq!(records.column(), (extra % 3) as u64, "after {extra} more");
    }
}

/// [`Indirect`] after pushing every byte of `prefix`.
fn indirect_after(prefix: &[u8]) -> Indirect {
    let mut indirect = Indirect::try_new().expect("constant sizes");
    for &b in prefix {
        indirect.push(b);
    }
    indirect
}

/// Each table holds the two bytes that followed its key's last two
/// occurrences, the latest lowest, by its definition: a scan of the prefix.
#[test]
fn indirect_tables_hold_what_followed_each_key_by_their_definition() {
    // No zero byte, which the state's start reads as preceding the stream.
    let noise: Vec<u8> = random_bytes(29, 600)
        .into_iter()
        .map(|b| b.max(1))
        .collect();
    let text = [b"abcabdabcxab".as_slice(), &noise].concat();
    let followers = |prefix: &[u8], key: &[u8]| -> u16 {
        let n = key.len();
        let mut after = 0u16;
        for i in n..prefix.len() {
            if prefix[i - n..i] == *key {
                after = (after << 8) | u16::from(prefix[i]);
            }
        }
        after
    };
    for end in 0..=text.len() {
        let prefix = &text[..end];
        let indirect = indirect_after(prefix);
        let (one, two, three) = indirect.keys();
        if end >= 1 {
            assert_eq!(usize::from(prefix[end - 1]), one);
            assert_eq!(
                indirect.after_byte[one],
                followers(prefix, &prefix[end - 1..])
            );
        }
        if end >= 2 {
            assert_eq!(
                usize::from(u16::from_le_bytes([prefix[end - 1], prefix[end - 2]])),
                two
            );
            assert_eq!(
                indirect.after_pair[two],
                followers(prefix, &prefix[end - 2..])
            );
        }
        assert!(three < 1 << INDIRECT_TRIPLE_BITS);
    }
    let indirect = indirect_after(b"abcabdabcxab");
    assert_eq!(
        indirect.after_byte[usize::from(b'b')],
        u16::from_le_bytes(*b"cd"),
        "after b: d, then c most recently"
    );
}

/// The triple table keys on the last three bytes alone, so two prefixes
/// ending alike, whatever came before, read one entry.
#[test]
fn the_indirect_contexts_key_on_their_last_bytes_alone() {
    let a = indirect_after(b"qqqq-xyz");
    let b = indirect_after(b"rr-xyz");
    assert_eq!(a.keys(), b.keys());
    assert_ne!(a.hashes(), indirect_after(b"rr-xyw").hashes());
    assert_eq!(
        indirect_after(b"\xa1\xb2\xc3\xd4").high_nibbles(),
        indirect_after(b"\x77\xaf\xbe\xcd\xdc").high_nibbles(),
        "only the last four bytes' high nibbles count"
    );
}

#[test]
fn byte_back_tells_a_zero_byte_from_absence() {
    assert_eq!(byte_back(&[0], 1), 1);
    assert_eq!(byte_back(&[7, 0], 2), 8);
    assert_eq!(byte_back(&[0], 2), 0);
    assert_eq!(byte_back(&[], 1), 0);
}

/// The last row [`CmPath::walk`] can address in each [`Calibration`]
/// table exists: node 255 under the longest match bucket predicting a one,
/// the last byte 255, the order-2 hash's top row, and the longest order.
#[test]
fn every_calibration_row_a_walk_can_name_is_in_its_table() {
    let mut calibration = Calibration::try_new().expect("constant sizes");
    let last_node = BYTE_NODES - 1;
    let last_match_state = (LENGTH_BUCKETS - 1) * 2 + 1 + 1;
    let rows = [
        last_node,
        255 * BYTE_NODES + last_node,
        ((1 << APM_ORDER2_BITS) - 1) * BYTE_NODES + last_node,
        last_match_state * BYTE_NODES + last_node,
        (ORDER_CLASSES - 1) * BYTE_NODES + last_node,
    ];
    let at = Calibration::position(0.3);
    let p = calibration.refine(rows, at, 0.3);
    assert!((MIN_PROBABILITY..=1.0 - MIN_PROBABILITY).contains(&p));
    calibration.update(rows, at, true);
    assert!(
        calibration.refine(rows, at, 0.3) > p,
        "a one moves every row up"
    );
}

/// The seen order is the longest of the [`ORDERS`] whose slot at the node
/// has learned, read from the buckets the nibble claimed: none on fresh
/// tables, every order once each has learned, and only the orders whose
/// context recurs when a new nibble keeps the short ones and changes the
/// rest.
#[test]
fn the_seen_order_is_the_longest_order_that_has_learned_here() {
    let mut contexts = Contexts::try_new().expect("constant sizes");
    let hashes: [u64; CONTEXTS] = std::array::from_fn(|i| mix64(i as u64));
    contexts.claim_nibble(&hashes, 1);
    assert_eq!(seen_order(&contexts.slots(1)), 0);
    contexts.update(1, true);
    assert_eq!(seen_order(&contexts.slots(1)), ORDERS.len());
    assert_eq!(seen_order(&contexts.slots(2)), 0, "node 2 has not learned");

    let mut changed = hashes;
    for h in &mut changed[2..] {
        *h = mix64(!*h);
    }
    contexts.claim_nibble(&changed, 1);
    assert_eq!(
        seen_order(&contexts.slots(1)),
        2,
        "orders 2 and 3 recur, the rest are fresh"
    );
}

/// 64 bytes at a 64-byte alignment are exactly one line, the layout
/// [`Bucket`]'s doc promises.
#[test]
fn a_bucket_fills_exactly_one_cache_line() {
    assert_eq!(std::mem::size_of::<Bucket>(), 64);
    assert_eq!(std::mem::align_of::<Bucket>(), 64);
}

/// A table of two sets whose buckets hold checks 1 to 4 in the second
/// set, each root seen `visits[way]` times.
fn second_set_owned(visits: [u16; ORDER_WAYS]) -> Vec<Bucket> {
    let mut table = vec![Bucket::FRESH; 2 * ORDER_WAYS];
    for (way, &n) in visits.iter().enumerate() {
        let bucket = &mut table[ORDER_WAYS + way];
        bucket.check = u16::try_from(way + 1).expect("a way fits u16");
        for _ in 0..n {
            bucket.slots[0].update(true);
        }
    }
    table
}

#[test]
fn an_owner_finds_its_bucket_from_any_index_in_its_set() {
    let mut table = second_set_owned([1, 1, 1, 1]);
    let before = table.clone();
    for index in ORDER_WAYS..2 * ORDER_WAYS {
        assert_eq!(claim(&mut table, index, 3), ORDER_WAYS + 2);
    }
    assert_eq!(table[ORDER_WAYS + 2].slots, before[ORDER_WAYS + 2].slots);
}

/// Claimed from the set's last index, so a set that started anywhere but
/// its aligned first bucket would hold a different least-seen root.
#[test]
fn a_newcomer_evicts_the_least_seen_root_and_the_first_on_a_tie() {
    let mut table = second_set_owned([3, 1, 2, 1]);
    let before = table.clone();

    let taken = claim(&mut table, ORDER_WAYS + ORDER_WAYS - 1, 9);

    assert_eq!(taken, ORDER_WAYS + 1, "count 1 twice, the first wins");
    assert_eq!(table[taken].check, 9);
    assert_eq!(table[taken].slots, Bucket::FRESH.slots, "evicted whole");
    for kept in [ORDER_WAYS, ORDER_WAYS + 2, ORDER_WAYS + 3] {
        assert_eq!(table[kept].check, before[kept].check);
        assert_eq!(table[kept].slots, before[kept].slots);
    }
    assert!(
        table[..ORDER_WAYS].iter().all(|b| b.check == 0),
        "the first set is untouched"
    );
}

#[test]
fn a_slot_adapts_as_adapt_does_within_one_unit() {
    let unit = 1.0 / f64::from(1u32 << PROBABILITY_BITS);
    let mut slot = Slot::FRESH;
    let (mut p, mut count) = (0.5, 0);
    assert_eq!((slot.p(), slot.count()), (p, count));
    for bit in [true, true, false, true, false, false, true] {
        slot.update(bit);
        (p, count) = adapt(p, count, bit);
        assert!((slot.p() - p).abs() <= unit, "{} vs {p}", slot.p());
        assert_eq!(slot.count(), count);
    }
}

/// A probability driven to certainty would round to one, which the field
/// cannot hold: it would carry into nothing and wrap. It holds one unit
/// below, and the count beside it is intact at the limit.
#[test]
fn a_slot_driven_to_certainty_stays_in_its_field() {
    for bit in [true, false] {
        let mut slot = Slot::FRESH;
        for _ in 0..4 * usize::from(COUNTER_LIMIT) {
            slot.update(bit);
        }
        assert_eq!(slot.count(), COUNTER_LIMIT);
        let p = slot.p();
        assert!((0.0..1.0).contains(&p), "{p}");
        assert!(if bit { p > 0.999 } else { p < 0.001 }, "{p}");
    }
}

/// Adaptation alone stalls short of the guard, the rounded step vanishing
/// first, so the guard is reached from a slot built one unit below one at
/// count zero, whose step toward one is a third of a unit and rounds up.
#[test]
fn a_step_that_rounds_to_one_holds_one_unit_below() {
    let unit = 1.0 / f64::from(1u32 << PROBABILITY_BITS);
    let mut slot = Slot(((1 << PROBABILITY_BITS) - 1) << COUNT_BITS);
    assert_eq!((slot.p(), slot.count()), (1.0 - unit, 0));

    slot.update(true);

    assert_eq!((slot.p(), slot.count()), (1.0 - unit, 1));
}

#[test]
fn a_counter_learns_fast_when_fresh_and_its_count_stops_at_the_limit() {
    let mut counter = Counter::try_new(1).unwrap();
    counter.update(0, true);
    let after_one = counter.p(0);
    assert!((after_one - (0.5 + 0.5 / 1.5)).abs() < 1e-6, "{after_one}");
    for _ in 0..2 * usize::from(COUNTER_LIMIT) {
        counter.update(0, true);
    }
    assert_eq!(counter.count[0], COUNTER_LIMIT);
    assert!(counter.p(0) > 0.99);
}

/// `rows` of a little-endian `u32` counter stepping by a constant: `pick`
/// shortlists `Delta(4)`, which turns it into one repeated row, so a filter's
/// trial is the shortest and [`encode_payload`] must find it among the others.
fn counter_rows(rows: u32) -> Vec<u8> {
    (0..rows)
        .flat_map(|i| i.wrapping_mul(40_503).to_le_bytes())
        .collect()
}

fn payload_text() -> Vec<u8> {
    b"a frame declares its extent; a model learns its context. ".repeat(30)
}

#[test]
fn a_payload_round_trips_and_declares_its_extent() {
    let base64 = filters::base64_unwrap::try_decode(&random_bytes(29, 900))
        .expect("a small buffer allocates");
    for data in [
        Vec::new(),
        b"x".to_vec(),
        payload_text(),
        counter_rows(1500),
        random_bytes(23, 3000),
        base64,
    ] {
        let payload = encode_payload(&data, NonZeroUsize::MIN);
        assert_eq!(
            decode_payload(&payload, MAX_DECODED_LEN).as_deref(),
            Ok(data.as_slice())
        );
        assert_eq!(
            declared_extent(&payload[..EXTENT_PREFIX_LEN]),
            Ok(Extent {
                payload_len: payload.len(),
                output_len: data.len() as u64,
            }),
            "the prefix alone names the payload's span and its output"
        );
    }
}

#[test]
fn the_payload_keeps_the_shortest_trial_whatever_the_workers() {
    let data = counter_rows(1500);
    let payload = encode_payload(&data, NonZeroUsize::MIN);
    let shortest = filters::select::pick(&data)
        .into_iter()
        .map(|candidate| encode(&codec::apply_filter(candidate, &data)).len())
        .min()
        .expect("pick shortlists the identity");
    assert_eq!(payload.len(), EXTENT_PREFIX_LEN + shortest);
    assert_ne!(
        payload[..SELECTOR_LEN],
        Candidate::Identity.to_header_bytes(),
        "a filter wins on counter rows"
    );
    for workers in [2, 3, 8] {
        let workers = NonZeroUsize::new(workers).expect("nonzero");
        assert_eq!(encode_payload(&data, workers), payload, "{workers} workers");
    }
}

/// Every cut is short of the header or of the stream it declares; the
/// prefix's own fields come first, so no cut reaches the model.
#[test]
fn a_cut_payload_is_truncated() {
    let payload = encode_payload(&payload_text(), NonZeroUsize::MIN);
    for cut in [
        0,
        1,
        SELECTOR_LEN,
        EXTENT_PREFIX_LEN - 1,
        EXTENT_PREFIX_LEN,
        payload.len() - 1,
    ] {
        assert_eq!(
            decode_payload(&payload[..cut], MAX_DECODED_LEN),
            Err(Error::Truncated),
            "cut at {cut}"
        );
    }
}

#[test]
fn a_byte_after_the_stream_is_corrupt() {
    let mut payload = encode_payload(&payload_text(), NonZeroUsize::MIN);
    payload.push(0);
    assert_eq!(
        decode_payload(&payload, MAX_DECODED_LEN),
        Err(Error::Corrupt)
    );
}

/// The path declares no reach, so a reach code in the kind byte's top bits
/// names no filter, as an unknown kind does: refused from the prefix alone,
/// even one cut short of its lengths.
#[test]
fn a_selector_naming_no_filter_is_corrupt() {
    let payload = encode_payload(&payload_text(), NonZeroUsize::MIN);
    for kind in [0x40, 0x80, 0xc0, 7] {
        let mut bad = payload.clone();
        bad[0] = kind;
        bad[1] = 0;
        assert_eq!(
            decode_payload(&bad, MAX_DECODED_LEN),
            Err(Error::Corrupt),
            "{kind:#x}"
        );
        assert_eq!(
            declared_extent(&bad[..SELECTOR_LEN]),
            Err(Error::Corrupt),
            "{kind:#x}"
        );
    }
}

#[test]
fn an_output_past_the_bound_is_too_large_before_any_work() {
    let data = payload_text();
    let payload = encode_payload(&data, NonZeroUsize::MIN);
    let len = u32::try_from(data.len()).expect("a test input is far below 4 GiB");
    assert_eq!(
        decode_payload(&payload, len - 1),
        Err(Error::TooLarge { len, max: len - 1 })
    );
    let mut bomb = payload[..EXTENT_PREFIX_LEN].to_vec();
    bomb[SELECTOR_LEN..SELECTOR_LEN + 4].copy_from_slice(&u32::MAX.to_le_bytes());
    bomb[SELECTOR_LEN + 4..].copy_from_slice(&0u64.to_le_bytes());
    assert_eq!(
        decode_payload(&bomb, u32::MAX),
        Err(Error::TooLarge {
            len: u32::MAX,
            max: MAX_OUTPUT_LEN
        }),
        "a caller's bound past the ceiling buys nothing"
    );
}

/// The frame's output, not only the filtered bytes [`decode`] sees, meets
/// [`MAX_OUTPUT_LEN`]: one byte past it is refused from the header, and the
/// ceiling itself passes to the stream's floor.
#[test]
fn a_frame_output_past_the_ceiling_is_too_large() {
    let header = |declared_len: u32| {
        let mut payload = Candidate::Identity.to_header_bytes().to_vec();
        payload.extend_from_slice(&declared_len.to_le_bytes());
        payload.extend_from_slice(&0u64.to_le_bytes());
        payload
    };
    assert_eq!(
        decode_payload(&header(MAX_OUTPUT_LEN + 1), MAX_DECODED_LEN),
        Err(Error::TooLarge {
            len: MAX_OUTPUT_LEN + 1,
            max: MAX_OUTPUT_LEN
        })
    );
    assert_the_floor_is_armed();
    assert_eq!(
        decode_payload(&header(MAX_OUTPUT_LEN), MAX_DECODED_LEN),
        Err(Error::Truncated)
    );
}

#[test]
fn within_margin_keeps_every_score_up_to_a_thousandth_over_the_smallest_in_order() {
    // 1,001,000 is exactly one thousandth over 1,000,000; one more is past it.
    let scores = [
        (1_001_001, 0),
        (1_000_000, 1),
        (1_001_000, 2),
        (1_000_000, 3),
    ];
    assert_eq!(SCREEN_MARGIN_PER_MILLE, 1, "the bounds below assume one");
    assert_eq!(within_margin(&scores), [1, 2, 3]);
    assert_eq!(within_margin(&[]), Vec::<usize>::new());
}

#[test]
fn within_margin_does_not_overflow_on_the_largest_scores() {
    assert_eq!(within_margin(&[(u64::MAX, 0), (u64::MAX - 1, 1)]), [0, 1]);
}

/// `SCREEN_MARGIN_PER_MILLE` was set on samples of this shape, from blocks of
/// this length on (S2-A216): a change to either needs the margin read again.
#[test]
fn the_screen_samples_the_shape_its_margin_was_set_on() {
    assert_eq!(codec::SCREEN_MIN_LEN, 4 << 20);
    assert_eq!((SAMPLING.slices, SAMPLING.slice_len), (4, 256 << 10));
}

#[test]
fn the_screen_keeps_every_candidate_below_its_minimum_length_and_below_two_candidates() {
    let all = [Candidate::Identity, Candidate::Reverse, Candidate::Bcj];
    let short = vec![0u8; codec::SCREEN_MIN_LEN - 1];
    assert_eq!(screen(&short, &all, NonZeroUsize::MIN), all);
    let long = vec![0u8; codec::SCREEN_MIN_LEN];
    assert_eq!(
        screen(&long, &all[..1], NonZeroUsize::MIN),
        [Candidate::Identity]
    );
}

#[test]
fn the_screen_keeps_both_of_candidates_that_sample_equal_in_list_order() {
    // Zeros reversed are zeros, so both samples code alike: a near-tie, which
    // `static_tables`' screen would cut to one and this one codes whole.
    let data = vec![0u8; codec::SCREEN_MIN_LEN];
    let workers = crate::test_support::nz(2);
    assert_eq!(
        screen(&data, &[Candidate::Reverse, Candidate::Identity], workers),
        [Candidate::Reverse, Candidate::Identity]
    );
}

/// The class the screen acts on, a block of [`codec::SCREEN_MIN_LEN`] bytes
/// with a shortlist to cut: the payload of the survivors round-trips and does
/// not depend on the workers.
///
/// Two screens of six candidates, three whole codings and a decode: 127 s at
/// the test profile, almost three times the rest of this suite, and 85 s
/// under `--release`, where the `package` job runs it on every pull request
/// that touches the crate.
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "minutes at the test profile; the package job runs it under --release"
)]
fn a_screened_payload_round_trips_whatever_the_workers() {
    let rows = u32::try_from(codec::SCREEN_MIN_LEN / 4).expect("4 MiB of rows fits u32");
    let data = counter_rows(rows);
    assert!(
        filters::select::pick(&data).len() >= 2,
        "a shortlist to cut"
    );
    let payload = encode_payload(&data, NonZeroUsize::MIN);
    assert_ne!(
        payload[..SELECTOR_LEN],
        Candidate::Identity.to_header_bytes(),
        "a filter wins on counter rows"
    );
    assert_eq!(
        decode_payload(&payload, MAX_DECODED_LEN).as_deref(),
        Ok(data.as_slice())
    );
    assert_eq!(
        encode_payload(&data, crate::test_support::nz(2)),
        payload,
        "2 workers"
    );
}
