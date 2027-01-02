use super::*;
use crate::filters::{base64_unwrap, select};
use crate::test_support::{
    Xorshift32, bcj_call_dense_data, le_rows, nz, record_text, repeated_sentence,
};

pub(super) fn noise(len: usize, seed: u32) -> Vec<u8> {
    Xorshift32::new(seed)
        .take(len)
        .map(|state| state.to_le_bytes()[1])
        .collect()
}

/// `columns` random walks in small steps, a byte of each in turn: a byte is
/// near the one `columns` back and tells nothing of the others.
fn walks(columns: usize, len: usize) -> Vec<u8> {
    let mut data = noise(columns, 0xC01);
    for step in noise(len - columns, 0x57E9) {
        let last = data[data.len() - columns];
        data.push(last.wrapping_add(step % 5).wrapping_sub(2));
    }
    data
}

/// [`super::encode`] on the calling thread alone.
pub(super) fn encode(data: &[u8]) -> Vec<u8> {
    super::encode(data, NonZeroUsize::MIN)
}

fn decode_whole(stream: &[u8], len: usize) -> Result<Vec<u8>, Error> {
    decode(stream, u32::try_from(len).unwrap(), MAX_OUTPUT_LEN)
}

/// Encodes `data`, checks it decodes back, and returns the stream.
fn round_trip(data: &[u8]) -> Vec<u8> {
    let stream = encode(data);
    assert_eq!(decode_whole(&stream, data.len()).as_deref(), Ok(data));
    stream
}

/// Each block's kind byte and the bytes it decodes to.
fn blocks(mut stream: &[u8]) -> Vec<(u8, usize)> {
    let mut blocks = Vec::new();
    while let Some(&kind) = stream.first() {
        let (block, rest) = Block::split(stream).unwrap();
        blocks.push((kind, block.len()));
        stream = rest;
    }
    blocks
}

fn sequence(literals: usize, len: u32, distance: u32) -> Sequence {
    Sequence {
        literals,
        len,
        distance: Distance::new(distance).unwrap(),
    }
}

#[test]
fn every_data_class_round_trips() {
    for data in [
        Vec::new(),
        vec![7],
        b"ab".to_vec(),
        vec![0; 100_000],
        repeated_sentence(),
        record_text(3_000),
        bcj_call_dense_data(),
        le_rows(800),
        noise(5_000, 0xBAD),
    ] {
        round_trip(&data);
    }
}

#[test]
fn compressible_data_shrinks_and_noise_grows_by_one_header() {
    let text = record_text(3_000);
    assert!(round_trip(&text).len() * 4 < text.len());
    assert_eq!(
        round_trip(&noise(5_000, 0xBAD)).len(),
        5_000 + RAW_HEADER_LEN
    );
    assert_eq!(round_trip(&[]), []);
}

/// The encoder measures every lag, so a block's kind is its column count:
/// the class S2-A223 added the lag for is 16-bit audio, two to four bytes a
/// sample frame.
#[test]
fn a_block_picks_the_lag_of_its_columns() {
    for columns in 1..=MAX_LAG {
        let data = walks(columns, 20_000);
        let stream = encode_sequences(&data, []);
        assert_eq!(decode_whole(&stream, data.len()).as_deref(), Ok(&data[..]));
        let kind = u8::try_from(columns).unwrap();
        assert_eq!(blocks(&stream), [(kind, data.len())]);
    }
}

#[test]
fn a_long_run_and_much_work_close_blocks() {
    // Copies enough for one block's work and some, then a run too long for
    // a sequence, then one too long for the tail.
    let mut data = b"abcd".to_vec();
    let mut sequences = Vec::new();
    for byte in noise(BLOCK_WORK / (SEQUENCE_WORK + 1) + 10, 1) {
        data.push(byte % 16);
        data.extend_from_within(data.len() - 4..data.len() - 1);
        sequences.push(sequence(1, 3, 4));
    }
    sequences[0].literals += 4;
    data.extend(noise(MAX_RUN + 1, 2).iter().map(|byte| byte % 16));
    data.extend_from_within(data.len() - 9..);
    sequences.push(sequence(MAX_RUN + 1, 9, 9));
    data.extend(noise(MAX_RUN + 5, 3).iter().map(|byte| byte % 16));

    let stream = encode_sequences(&data, sequences);
    assert_eq!(decode_whole(&stream, data.len()).as_deref(), Ok(&data[..]));
    let lens: Vec<usize> = blocks(&stream).iter().map(|&(_, len)| len).collect();
    let first = (BLOCK_WORK / (SEQUENCE_WORK + 1)) * 4;
    assert_eq!(lens[0], first);
    assert_eq!(lens[1], 4 * 10 + 4 + RUN_CUT);
    assert_eq!(lens[2], MAX_RUN + 1 - RUN_CUT + 9 + MAX_RUN);
    assert_eq!(lens[3..], [5]);
}

#[test]
fn a_block_closes_at_its_length_too() {
    let data = vec![9; BLOCK_LEN + 100_000];
    let stream = round_trip(&data);
    let blocks = blocks(&stream);
    assert_eq!(blocks.len(), 2);
    assert!(blocks[0].1 >= BLOCK_LEN);
}

/// A raw block's sequences never reach the decoder, so the slots they would
/// have left must not reach the encoder's next block.
#[test]
fn a_raw_block_leaves_the_repeat_slots_alone() {
    let mut data = noise(200, 0x51);
    data.extend_from_within(100..104);
    let raw = data.len();
    for _ in 0..3_000 {
        data.push(data[data.len() - 100]);
    }
    let mut stream = StreamEncoder {
        data: &data,
        at: 0,
        reps: RepCache::initial(),
        out: Vec::new(),
    };
    stream.block(&[sequence(200, 4, 100)], 0);
    stream.block(&[sequence(0, 3_000, 100)], 0);
    assert_eq!(blocks(&stream.out), [(KIND_RAW, raw), (1, 3_000)]);
    assert_eq!(
        decode_whole(&stream.out, data.len()).as_deref(),
        Ok(&data[..])
    );
}

/// Both alphabets cover their values without gap or overlap, and a value
/// splits to the symbol that covers it.
#[test]
fn symbols_cover_every_length_and_distance_once() {
    let mut length = 0;
    let mut offset = 0;
    for symbol in 0..=LAST_SYMBOL {
        let (least, extra_bits) = length_values(symbol);
        assert_eq!(least, length);
        length += 1 << extra_bits;
        for (value, extra) in [(least, 0), (length - 1, (1 << extra_bits) - 1)] {
            let bucket = length_bucket(value);
            assert_eq!(u32::from(bucket.symbol), symbol);
            assert_eq!((bucket.extra, bucket.extra_bits), (extra, extra_bits));
        }
        let (least, extra_bits) = offset_values(symbol);
        assert_eq!(least, offset);
        offset += 1 << extra_bits;
        if least <= DISTANCE_BIAS {
            continue;
        }
        for (value, extra) in [(least, 0), (offset - 1, (1 << extra_bits) - 1)] {
            let bucket = offset_bucket(Distance::new(value - DISTANCE_BIAS).unwrap());
            assert_eq!(u32::from(bucket.symbol), symbol);
            assert_eq!((bucket.extra, bucket.extra_bits), (extra, extra_bits));
        }
    }
    assert!(length as usize > MAX_RUN);
    assert_eq!(offset - DISTANCE_BIAS, MAX_OUTPUT_LEN);
}

/// Encoder and decoder share these three, so a round trip cannot see one
/// move, and a stream written before the move would decode to other bytes.
#[test]
fn a_field_picks_its_table_where_the_format_says() {
    assert_eq!(
        [0, 5, 6, 15, 16, 9_999].map(run_context),
        [0, 0, 1, 1, 2, 2]
    );
    assert_eq!(offset_context(1, false), 0);
    assert_eq!(offset_context(0, false), 1);
    assert_eq!(offset_context(1, true), 2);
    assert_eq!(offset_context(0, true), 3);
    assert_eq!(len_context(true, 1 << 20), 0);
    let far = [1, 255, 256, 16_383, 16_384].map(|distance| len_context(false, distance));
    assert_eq!(far, [1, 1, 2, 2, 3]);
}

/// Counts of `contexts` contexts that each hold sixteen bytes evenly, the
/// bytes of `kinds` such sets in turn.
fn banded_counts(contexts: usize, kinds: usize) -> Vec<huffman::Counts> {
    let mut counts = vec![[0; ALPHABET]; ALPHABET];
    for (context, counts) in counts[..contexts].iter_mut().enumerate() {
        let first = 5 * (context % kinds);
        counts[first..first + 16].fill(40);
    }
    counts
}

/// Contexts that code alike share a table, and ones that do not keep their
/// own while the block may hold more.
#[test]
fn contexts_group_by_what_follows_them() {
    let (groups, of_context) = group(&banded_counts(200, 2));
    assert_eq!(groups.len(), 2);
    assert!(
        of_context[..200]
            .iter()
            .enumerate()
            .all(|(context, &group)| group == of_context[context % 2])
    );
    assert_ne!(of_context[0], of_context[1]);

    // Too few bytes a context to pay for a table of its own.
    let mut thin = banded_counts(2, 2);
    thin[..2]
        .iter_mut()
        .flatten()
        .for_each(|count| *count = (*count).min(1));
    assert_eq!(group(&thin).0.len(), 1);

    let many = banded_counts(OPEN_GROUPS + 8, OPEN_GROUPS + 8);
    let (groups, of_context) = group(&many);
    assert_eq!(groups.len(), MAX_LITERAL_TABLES);
    let mut regrouped = vec![[0; ALPHABET]; groups.len()];
    for (counts, group) in many.iter().zip(of_context) {
        for (sum, count) in regrouped[usize::from(group)].iter_mut().zip(counts) {
            *sum += count;
        }
    }
    assert_eq!(regrouped, groups);
}

/// Merge costs are kept from one merge to the next, so one left stale shows
/// only as a saving passed over: where grouping stops, no pair may have one.
#[test]
fn grouping_stops_where_no_merge_saves() {
    let costs = TableCosts::new();
    // Contexts of few bytes from overlapping bands: with few bands merging
    // ends where it stops saving, with many at the most tables a block may
    // write.
    for bands in [3, 5, 8, 12, 20, 40] {
        let mut counts = vec![[0; ALPHABET]; ALPHABET];
        for (at, byte) in noise(6_000, 0x6E0).into_iter().enumerate() {
            let context = at * 7 % 160;
            let first = context % bands * (160 / bands);
            counts[context][first + usize::from(byte) % 60] += 1 + u32::from(byte % 3);
        }
        let groups: Vec<Group> = group(&counts)
            .0
            .into_iter()
            .map(|counts| Group {
                counts,
                total: counts.iter().sum(),
            })
            .collect();
        assert!((1..=MAX_LITERAL_TABLES).contains(&groups.len()));
        for (b, second) in groups.iter().enumerate() {
            for (a, first) in groups[..b].iter().enumerate() {
                let growth = costs.merging(first, second);
                assert!(growth > -1e-6, "{bands} bands: {a} and {b} save {growth}");
            }
        }
    }
}

/// Each path of the copy, the byte loop near the output's end, whole chunks
/// and short periods, writes what a byte at a time would.
#[test]
fn copy_sequence_matches_a_byte_at_a_time_copy() {
    const AT: usize = 40;
    for distance in 1..=AT {
        for len in 0..70 {
            for room in [0, 1, COPY_CHUNK - 1, COPY_CHUNK, 50] {
                let mut output = noise(AT, 0xC0B1);
                output.resize(AT + len + room, 0xEE);
                let mut want = output.clone();
                for at in AT..AT + len {
                    want[at] = want[at - distance];
                }
                let back = Distance::new(u32::try_from(distance).unwrap()).unwrap();
                copy_sequence(&mut output, AT, back, len).unwrap();
                assert_eq!(
                    output[..AT + len],
                    want[..AT + len],
                    "{distance} {len} {room}"
                );
            }
        }
    }
    let past_the_start = Distance::new(41).unwrap();
    assert_eq!(
        copy_sequence(&mut [0; 100], AT, past_the_start, 1),
        Err(Error::Corrupt)
    );
}

/// A coded block from its parts.
fn coded_block(kind: u8, len: u8, sequences: u8, literals: &[u8], bits: &[u8]) -> Vec<u8> {
    let mut block = vec![kind, len, 0, 0, sequences, 0, 0];
    for stream in [literals, bits] {
        block.extend_from_slice(&[u8::try_from(stream.len()).unwrap(), 0, 0]);
    }
    block.extend_from_slice(literals);
    block.extend_from_slice(bits);
    block
}

#[test]
fn a_length_past_either_bound_is_refused_first() {
    let too_large = |len, max| Err(Error::TooLarge { len, max });
    assert_eq!(decode(&[], 11, 10), too_large(11, 10));
    assert_eq!(
        decode(&[], MAX_OUTPUT_LEN + 1, u32::MAX),
        too_large(MAX_OUTPUT_LEN + 1, MAX_OUTPUT_LEN)
    );
}

#[test]
fn a_stream_that_misses_its_length_is_refused() {
    let data = repeated_sentence();
    let stream = encode(&data);
    for cut in 0..stream.len() {
        assert_eq!(
            decode_whole(&stream[..cut], data.len()),
            Err(Error::Truncated),
            "cut at {cut}"
        );
    }
    assert_eq!(decode_whole(&stream, data.len() + 1), Err(Error::Truncated));
    assert_eq!(decode_whole(&stream, data.len() - 1), Err(Error::Corrupt));
    let mut longer = stream;
    longer.push(0);
    assert_eq!(decode_whole(&longer, data.len()), Err(Error::Corrupt));
}

/// The literal stream of one table, which codes 'a' alone in no bits, and
/// whose contexts are `runs`, each a table and a run length.
fn lone_a_literals(runs: impl IntoIterator<Item = (u32, u32)>) -> Vec<u8> {
    let mut literals = BitWriter::new();
    literals.write(0, 4);
    for (table, run) in runs {
        literals.write(table, 4);
        literals.write(run - 1, 4);
    }
    let mut lengths = [0; ALPHABET];
    lengths[usize::from(b'a')] = 1;
    huffman::write_lengths(&mut literals, &lengths);
    literals.finish()
}

#[test]
fn a_contradicting_block_is_corrupt() {
    let corrupt = |stream: &[u8], len| {
        assert_eq!(
            decode_whole(stream, len),
            Err(Error::Corrupt),
            "{stream:x?}"
        );
    };
    // A block of no bytes could repeat for ever.
    corrupt(&[KIND_RAW, 0, 0, 0], 1);
    let literals = lone_a_literals([(0, 16); 16]);
    assert_eq!(
        decode_whole(&coded_block(1, 3, 0, &literals, &[]), 3).as_deref(),
        Ok(&b"aaa"[..])
    );
    // A lag past the last, and bytes left over in either stream.
    corrupt(&coded_block(5, 3, 0, &literals, &[]), 3);
    corrupt(
        &coded_block(1, 3, 0, &[&literals[..], &[0]].concat(), &[]),
        3,
    );
    corrupt(&coded_block(1, 3, 0, &literals, &[0]), 3);
    // Literals with no literal stream, even where the block before left a
    // table that would code them in no bits.
    corrupt(&coded_block(1, 3, 0, &[], &[]), 3);
    let stale = [
        coded_block(1, 3, 0, &literals, &[]),
        coded_block(1, 3, 0, &[], &[]),
    ];
    corrupt(&stale.concat(), 6);
    // Every context on a table past the count, then runs of 265 contexts;
    // both streams are whole otherwise, so no later check refuses them.
    let past_the_count = lone_a_literals([(1, 16); 16]);
    corrupt(&coded_block(1, 3, 0, &past_the_count, &[]), 3);
    let overrun = lone_a_literals([16; 15].into_iter().chain([9, 16]).map(|run| (0, run)));
    corrupt(&coded_block(1, 3, 0, &overrun, &[]), 3);
    // Twelve empty tables and four zero states: a sequence of no symbols.
    corrupt(&coded_block(1, 9, 1, &literals, &[0; 14]), 9);
}

/// The encoder ends every state at zero, so a stream that leaves one
/// elsewhere is not its own. One sequence, run 1, distance 1, length 2, each
/// field's table of one symbol: no state ever moves, so where one starts is
/// where it ends.
#[test]
fn a_state_that_ends_past_zero_is_corrupt() {
    let literals = lone_a_literals([(0, 16); 16]);
    let all_states = u16::try_from(tans::STATES).unwrap();
    let only = |symbol: u8| {
        let mut shares = [0; tans::SYMBOLS];
        shares[usize::from(symbol)] = all_states;
        shares
    };
    let none = [0; tans::SYMBOLS];
    let mut tables = [none; RUN_TABLES + OFFSET_TABLES + LEN_TABLES + 1];
    tables[run_context(0)] = only(1);
    tables[RUN_TABLES + offset_context(1, false)] = only(SYMBOL_DISTANCE_ONE);
    tables[RUN_TABLES + OFFSET_TABLES + len_context(false, 1)] = only(0);

    let decoded = |states: [u32; 4]| {
        let mut bits = BitWriter::new();
        for shares in &tables {
            tans::write_shares(&mut bits, shares);
        }
        for state in states {
            bits.write(state, tans::STATE_BITS);
        }
        decode_whole(&coded_block(1, 3, 1, &literals, &bits.finish()), 3)
    };
    assert_eq!(decoded([0; 4]).as_deref(), Ok(&b"aaa"[..]));
    for field in 0..4 {
        let mut states = [0; 4];
        states[field] = 1;
        assert_eq!(decoded(states), Err(Error::Corrupt), "state {field}");
    }
}

/// The encoder trusts its parse, so a parse that reaches before the start,
/// or writes past the block, makes the streams an adversary would.
#[test]
fn a_copy_outside_the_output_is_corrupt() {
    let data = vec![b'x'; 400];
    let reaching = encode_sequences(&data, [sequence(3, 300, 4)]);
    assert_eq!(blocks(&reaching), [(1, 400)]);
    assert_eq!(decode_whole(&reaching, 400), Err(Error::Corrupt));

    let mut overlong = encode_sequences(&data, [sequence(3, 397, 1)]);
    assert!(decode_whole(&overlong, 400).is_ok());
    overlong[1] -= 1;
    assert_eq!(decode_whole(&overlong, 399), Err(Error::Corrupt));
}

/// Hard rule 2 on a stream that uses every table: whatever one byte holds,
/// the decoder returns, and what it accepts has the declared length.
#[test]
fn a_changed_byte_anywhere_never_panics() {
    let mut data = record_text(60);
    data.extend(walks(2, 1_500));
    data.extend_from_within(200..900);
    let mut stream = encode(&data);
    for at in 0..stream.len() {
        let byte = stream[at];
        for flip in [0x01, 0x10, 0x80, 0xFF] {
            stream[at] = byte ^ flip;
            if let Ok(decoded) = decode_whole(&stream, data.len()) {
                assert_eq!(decoded.len(), data.len());
            }
        }
        stream[at] = byte;
    }
}

// The escalation ladder's second rung: the examples above name the cases,
// these sweep them. Not under Miri, as `lz`'s are not (issue #456).
#[cfg(not(miri))]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    /// Bytes that parse to literals, short copies, runs and repeats.
    fn data() -> impl Strategy<Value = Vec<u8>> {
        prop_oneof![
            proptest::collection::vec(any::<u8>(), 0..300),
            proptest::collection::vec(0u8..4, 0..2_000),
            (proptest::collection::vec(any::<u8>(), 1..40), 1usize..80)
                .prop_map(|(pattern, times)| pattern.repeat(times)),
            (1usize..=8, 8usize..2_000).prop_map(|(columns, len)| walks(columns, len)),
        ]
    }

    proptest! {
        #[test]
        fn any_data_round_trips(data in data()) {
            let stream = encode(&data);
            prop_assert_eq!(decode_whole(&stream, data.len()), Ok(data));
        }

        /// Bodies behind a header that fits them, so the sweep reaches the
        /// tables and the sequence loop where raw bytes stop at a length.
        #[test]
        fn any_block_body_returns(
            kind in 1u8..=4,
            len in 1u8..,
            sequences in 0u8..8,
            literals in proptest::collection::vec(any::<u8>(), 0..120),
            bits in proptest::collection::vec(any::<u8>(), 0..120),
        ) {
            let block = coded_block(kind, len, sequences, &literals, &bits);
            if let Ok(decoded) = decode_whole(&block, usize::from(len)) {
                prop_assert_eq!(decoded.len(), usize::from(len));
            }
        }
    }
}

/// Calls on one target, 20 bytes apart, each after noise: only
/// [`Candidate::Bcj`] makes their operands repeat.
fn calls_in_noise(calls: u32) -> Vec<u8> {
    noise(calls as usize * 15, 0xCA11)
        .chunks(15)
        .zip(1..)
        .flat_map(|(between, call)| {
            // Under the opcodes' values, so the filter meets calls alone.
            let between = between.iter().map(|byte| byte & 0x7F);
            let operand = 0u32.wrapping_sub(call * 20);
            between.chain([0xE8]).chain(operand.to_le_bytes())
        })
        .collect()
}

/// A class each of three filters wins clearly, past the screen's minimum
/// length: the one filter kept codes within a hundredth of the best of them
/// all, and the input comes back through the stream and the filter's undo. A
/// random walk reversed is one too, so either of its deltas may win.
#[test]
fn the_screen_keeps_the_filter_that_wins_clearly() {
    for (data, winners) in [
        (calls_in_noise(5_000), &[Candidate::Bcj][..]),
        (
            walks(4, 100_000),
            &[Candidate::Delta(nz(4)), Candidate::ReverseDelta(nz(4))],
        ),
        (
            base64_unwrap::decode(&record_text(3_000)),
            &[Candidate::Base64],
        ),
    ] {
        assert!(data.len() >= SCREEN_MIN_LEN, "{} bytes", data.len());
        let shortlist = select::pick(&data);
        let winner = screen(&data, &shortlist, nz(1))[0];
        assert!(winners.contains(&winner), "{winner:?}");
        assert_eq!(screen(&data, &shortlist, nz(3)), [winner]);
        let coded = |candidate| encode(&codec::apply_filter(candidate, &data)).len();
        let smallest = shortlist.iter().map(|&candidate| coded(candidate)).min();
        let (kept, smallest) = (coded(winner), smallest.unwrap());
        assert!(kept * 100 <= smallest * 101, "{kept} against {smallest}");

        let filtered = codec::apply_filter(winner, &data);
        let decoded = decode_whole(&round_trip(&filtered), filtered.len()).unwrap();
        assert_eq!(codec::undo_filter(winner, decoded).as_deref(), Ok(&*data));
    }
}

/// Short input is coded under every candidate, and one candidate needs no
/// score; at the minimum length two become one, the first of equals.
#[test]
fn the_screen_keeps_every_candidate_below_its_minimum_length() {
    // S2-A227 reads "nothing is screened" at 50,000 bytes off this length.
    assert_eq!(SCREEN_MIN_LEN, 64 * 1024);
    let both = [Candidate::Identity, Candidate::Reverse];
    let zeros = vec![0; SCREEN_MIN_LEN];
    let one = NonZeroUsize::MIN;
    assert_eq!(screen(&zeros[1..], &both, one), both);
    assert_eq!(screen(&zeros, &both[1..], one), both[1..]);
    assert_eq!(screen(&zeros, &both, one), both[..1]);
}

/// Base64 drops a quarter of the stream and none of the sample, so its
/// sample alone would overstate it.
#[test]
fn a_screen_score_is_scaled_to_the_whole_filtered_stream() {
    let data = base64_unwrap::decode(&record_text(3_000));
    let filtered = codec::apply_filter(Candidate::Base64, &data);
    let sample = codec::screen_sample(&filtered, sampling(data.len()));
    assert_eq!(sample.len(), SCREEN_MIN_LEN / 2);
    let coded = encode_sequences(&sample, parse::parse_once(&sample));
    assert_eq!(decode_whole(&coded, sample.len()).as_deref(), Ok(&*sample));
    assert_eq!(
        screen_score(&data, Candidate::Base64),
        (coded.len() * filtered.len()) as u64
    );
}

/// The payload is the shortest stream among the screened filters behind
/// `stream_payload`'s header, whatever the workers.
#[test]
fn a_payload_keeps_the_shortest_filter_whatever_the_workers() {
    for data in [walks(4, 9000), calls_in_noise(5000), Vec::new()] {
        let payload = encode_payload(&data, NonZeroUsize::MIN);
        let shortest = screen(&data, &select::pick(&data), NonZeroUsize::MIN)
            .into_iter()
            .map(|filter| encode(&codec::apply_filter(filter, &data)).len())
            .min()
            .unwrap();
        assert_eq!(payload.len(), stream_payload::EXTENT_PREFIX_LEN + shortest);
        assert_eq!(encode_payload(&data, nz(3)), payload);
        assert_eq!(decode_payload(&payload, MAX_OUTPUT_LEN), Ok(data));
    }
}

/// The ceiling binds the frame's output from its header, whatever bound the
/// caller passes.
#[test]
fn a_payload_past_the_ceiling_is_refused_from_its_header() {
    let mut payload = Candidate::Identity.to_header_bytes().to_vec();
    payload.extend_from_slice(&(MAX_OUTPUT_LEN + 1).to_le_bytes());
    payload.extend_from_slice(&0u64.to_le_bytes());
    assert_eq!(
        decode_payload(&payload, u32::MAX),
        Err(Error::TooLarge {
            len: MAX_OUTPUT_LEN + 1,
            max: MAX_OUTPUT_LEN
        })
    );
}

/// Two samples fit the shortest screened input even behind
/// `Candidate::Base64`, which leaves three quarters of it, and the sample
/// grows with the input up to its cap.
#[test]
fn the_sample_grows_with_the_input_between_its_bounds() {
    for (len, slices) in [
        (SCREEN_MIN_LEN, 8),
        (576 * 1024 - 1, 8),
        (576 * 1024, 9),
        (4 << 20, 64),
        (16 << 20, 64),
    ] {
        assert_eq!(sampling(len).slices, slices, "{len}");
    }
    let least = sampling(SCREEN_MIN_LEN);
    assert_eq!(2 * least.slices * least.slice_len, SCREEN_MIN_LEN);
}

/// Noise at both ends of records: a transpose by the record length spreads
/// the noise over every column, so a sample of four slices reads noise for
/// half of the plain stream and for little of the transposed one, and keeps
/// the transpose, whose whole stream is a quarter larger (`research/JOURNAL.md` S2-A231).
#[test]
fn the_screen_compares_filters_over_the_same_parts_of_the_input() {
    let block = noise(64 * 1024, 0xB10C);
    let data = [&block[..], &record_text(48_000), &block].concat();
    let candidates = [Candidate::Transpose(nz(96)), Candidate::Identity];
    let four = Sampling {
        slices: 4,
        slice_len: 8 * 1024,
        placement: Placement::Ends,
    };
    let [transposed, plain] =
        candidates.map(|filter| codec::sample_score(&data, filter, four, encode));
    assert!(transposed < plain, "four slices no longer mislead");
    assert_eq!(screen(&data, &candidates, nz(1)), [Candidate::Identity]);
}
