use std::sync::LazyLock;

use super::*;
use crate::test_support::{
    as_codec_error, bcj_call_dense_data, columnar_drift_data, lz_payload, lz_payload_with_streams,
    tabular_columns_data,
};

/// [`super::encode`] with its trials in sequence: the search the payload is
/// defined by, and the oracle for any number of trial threads.
fn encode(data: &[u8]) -> Vec<u8> {
    super::encode(data, NonZeroUsize::MIN)
}

/// The bucket symbol's modeled `-log2(p)` cost down the tree at `base`
/// plus the residual low bits' cost, which is their count:
/// [`BitWriter::write`] emits them raw and unmodeled, so there is no slot
/// to price. The probe for what [`EncodeSink::offset`] codes.
fn ideal_cost_bucketed(table: &mut Decisions, base: usize, value: u32) -> f64 {
    let b = lz::bucket(value);
    table.ideal_cost_tree(base, b) + f64::from(bucket_bits(b))
}

impl ResidualTree {
    /// Ideal cost of `value`'s residual bits below its bucket, priced
    /// exactly as [`Self::encode`] codes them.
    fn ideal_cost_bits(&mut self, value: u32) -> f64 {
        let mut cost = f64::from(Self::raw_bits(value));
        let nodes = &mut self.nodes;
        Self::walk(value, |slot, bit| cost += nodes.ideal_cost_bit(slot, bit));
        cost
    }
}

/// [`decode_to_writer`], collected into a `Vec<u8>` (which implements
/// [`std::io::Write`]) instead of streamed to a real sink, so tests can
/// compare its output byte for byte against [`decode`]'s.
fn decode_streaming(payload: &[u8], max_len: u32) -> Result<Vec<u8>, crate::WriteError> {
    let mut out = Vec::new();
    decode_to_writer(payload, max_len, &mut out)?;
    Ok(out)
}

/// Asserts both [`decode`] and [`decode_streaming`] reproduce `expected`
/// from `encoded`, the pairing every roundtrip fixture in this module
/// needs since the two share no code path (`decode_to_writer` is a
/// separate loop, tested here rather than trusted to inherit `decode`'s
/// coverage). `context` names the fixture in the failure message.
fn assert_decode_matches(encoded: &[u8], expected: &[u8], context: &str) {
    assert_eq!(
        decode(encoded, MAX_DECODED_LEN).as_deref(),
        Ok(expected),
        "decode mismatch: {context}"
    );
    assert_eq!(
        decode_streaming(encoded, MAX_DECODED_LEN)
            .expect("decode_to_writer must succeed whenever decode does, same payload"),
        expected,
        "streaming roundtrip mismatch: {context}"
    );
}

fn roundtrip(data: &[u8]) {
    let encoded = encode(data);
    assert_decode_matches(&encoded, data, "roundtrip");
}

#[test]
fn roundtrip_empty() {
    roundtrip(b"");
}

#[test]
fn roundtrip_single_byte() {
    roundtrip(b"x");
}

#[test]
fn roundtrip_all_literals_no_repeats() {
    roundtrip(b"the quick brown fox jumps over a lazy dog");
}

#[test]
fn roundtrip_simple_repeat_shrinks() {
    let data = b"abcdefgh".repeat(50);
    let encoded = encode(&data);
    assert!(
        encoded.len() < data.len(),
        "a 50x repeat of an 8-byte pattern should compress: {} -> {}",
        data.len(),
        encoded.len()
    );
    assert_decode_matches(&encoded, &data, "roundtrip");
}

#[test]
fn roundtrip_long_run_of_one_repeated_byte() {
    // Deliberately not lz.rs's 200_000-byte equivalent: encode here
    // always goes through lz::parse_optimal (never parse_greedy), and
    // parse_optimal's rep-candidate pricing is a linear match_len scan
    // at every position (see lz.rs's dp_round docs) — cost grows with
    // the square of a same-byte run once it passes MAX_MATCH_LEN
    // (65535). This project's own encoder hung for minutes at 200_000
    // bytes during this PR's development (`research/JOURNAL.md`
    // S2-A17), which is exactly why the test stays well under that
    // threshold rather than proving the hang here too.
    roundtrip(&vec![b'z'; 4000]);
}

#[test]
fn roundtrip_cyclic_data() {
    let data: Vec<u8> = (0..=255u8).cycle().take(5000).collect();
    roundtrip(&data);
}

#[test]
fn roundtrip_pseudo_random_bytes() {
    let data: Vec<u8> = crate::test_support::Xorshift32::new(0x1234_5678)
        .take(5000)
        .map(|state| u8::try_from(state % 256).unwrap())
        .collect();
    roundtrip(&data);
}

#[test]
fn roundtrip_binary_data_with_zero_bytes() {
    let data: Vec<u8> = (0..1000u32)
        .map(|i| u8::try_from(i % 251).unwrap())
        .collect();
    roundtrip(&data);
}

#[test]
fn roundtrip_founding_archive_source() {
    // Named corpus (CLAUDE.md hard rule 4): the founding session's
    // archived codec, real structured Rust source, 25,524 bytes — the
    // same file `literal.rs`'s ADR-0024 accuracy test measures
    // against.
    let data: &[u8] = include_bytes!("../../research/imports/session-1/mothergod.rs");
    roundtrip(data);
}

#[test]
fn roundtrip_repeated_sentence_selects_delta_and_streams_it() {
    // Proves encode() actually wires a trial-selected filter into the
    // frame, not just plumbs pick() through unused; pins the kind byte
    // to 1 (Delta) rather than just non-identity, since this fixture is
    // also decode_to_writer's regression coverage for the
    // trial-selected Candidate::Delta (`research/JOURNAL.md` S1-P7) — a
    // future trial-cost change that made encode() prefer a different
    // candidate here would silently drop that coverage without this pin.
    let data = crate::test_support::repeated_sentence();
    let encoded = encode(&data);
    assert_eq!(
        encoded[0], 1,
        "repeated sentence should select Delta, got kind byte {}",
        encoded[0]
    );
    assert_decode_matches(&encoded, &data, "decode_to_writer's Delta path");
}

#[test]
fn columnar_drift_data_streams_through_a_forced_delta() {
    // encode() no longer picks Delta for this random walk: ReverseDelta(4)
    // codes it a few bytes smaller (`JOURNAL` S2-A120). Forced, it stays the
    // literal-only coverage of decode_to_writer's Delta path.
    let data = columnar_drift_data();
    let forced = forced_payload(Candidate::Delta(crate::test_support::nz(4)), &data);
    assert_decode_matches(&forced, &data, "decode_to_writer's Delta path");
}

#[test]
fn decode_to_writer_delta_path_covers_match_copies_too() {
    // columnar_drift_data's random walk gives decode_to_writer's
    // Delta path literal-only coverage: no fixed-distance repeat in that
    // fixture is long enough for lz::parse_optimal to price a match over
    // literals. Crafted directly against Candidate::Delta (bypassing
    // encode()'s trial selection) so StreamingSink::copy's own undo call gets
    // exercised: a filtered stream built from a short repeating pattern
    // guarantees parse_optimal finds match/rep tokens for the repeats.
    let stride = crate::test_support::nz(4);
    let filtered: Vec<u8> = [1u8, 2, 3, 4].iter().copied().cycle().take(200).collect();
    let raw = filters::delta::decode(&filtered, stride);
    let mut frame = Candidate::Delta(stride).to_header_bytes().to_vec();
    frame.extend(encode_tokens(&filtered, Reach::Standard));

    assert_decode_matches(&frame, &raw, "Delta path with match/rep copies");
}

#[test]
fn roundtrip_bcj_call_dense_data_selects_bcj_and_streams_it() {
    // Same shape as roundtrip_repeated_sentence_selects_delta_and_
    // streams_it: proves encode() actually selects Candidate::Bcj for a
    // real fixture (kind byte 2), not just that filters::bcj round-trips
    // in isolation, and that decode_to_writer's Bcj path
    // (research/JOURNAL.md S1-P7) reproduces decode()'s output exactly.
    let data = bcj_call_dense_data();
    let encoded = encode(&data);
    assert_eq!(
        encoded[0], 2,
        "call-dense data should select Bcj, got kind byte {}",
        encoded[0]
    );
    assert_decode_matches(&encoded, &data, "decode_to_writer's Bcj path");
}

#[test]
fn roundtrip_tabular_columns_data_selects_transpose_and_streams_it() {
    // Same shape as roundtrip_repeated_sentence_selects_delta_and_
    // streams_it and roundtrip_bcj_call_dense_data_selects_bcj_and_
    // streams_it: proves encode() actually selects Candidate::Transpose
    // for real data (kind byte 3), and that both decode() and
    // decode_streaming (which falls back to decode()'s whole-buffer
    // path for Transpose, JOURNAL S2-D4) reproduce the original bytes —
    // this is the real-wiring column-expert path (ADR-0046), not just
    // filters::transpose round-tripping in isolation.
    let data = tabular_columns_data(8, 2000, 1);
    let encoded = encode(&data);
    assert_eq!(
        encoded[0], 3,
        "tabular column data should select Transpose, got kind byte {}",
        encoded[0]
    );
    assert_decode_matches(&encoded, &data, "Transpose's whole-buffer fallback path");
}

#[test]
fn length_streams_through_both_split_models_roundtrip() {
    // A hand-built token stream over all-zero data (so any distance validly
    // replays, no real repeat structure needed): 4 literals, then 30
    // Token::Match tokens of length 50 at distance 1 (training length_match
    // on 50 alone), then 30 Token::Rep tokens of length 5 reusing the cached
    // distance (training length_rep on 5 alone). Pins that decode selects
    // the same model per kind as the encoder: a decode that read a Rep's
    // length through length_match would meet 30 observations of 50 and
    // desync the rest of the stream.
    let distance = NonZeroU32::new(1).expect("1 is not zero");
    let mut tokens = vec![
        Token::Literal(0),
        Token::Literal(0),
        Token::Literal(0),
        Token::Literal(0),
    ];
    tokens.extend(std::iter::repeat_n(Token::Match { len: 50, distance }, 30));
    tokens.extend(std::iter::repeat_n(
        Token::Rep {
            len: 5,
            slot: RepSlot::First,
        },
        30,
    ));
    let data = vec![0u8; 4 + 30 * 50 + 30 * 5];

    let mut frame = Candidate::Identity.to_header_bytes().to_vec();
    frame.extend(encode_tokens_with(&data, &tokens));

    assert_decode_matches(&frame, &data, "match and rep lengths, split models");
}

#[test]
fn a_one_byte_copy_shifts_one_byte_into_the_literal_context() {
    // The format codes a copy of length 1 and the encoder never emits one
    // (lz::MIN_REP_LEN is 2), so only a hand-built stream reaches it. Each
    // round is a, b, a copy of a from distance 2, then a literal coded in
    // the context that copy leaves, prev1 = a and prev2 = b. A decoder that
    // leaves the copied byte out of the context reads that literal through
    // other counters and desyncs. The first copy is a match, which caches
    // the distance the reps after it name.
    let distance = NonZeroU32::new(2).expect("2 is not zero");
    let mut tokens = Vec::new();
    let mut data = Vec::new();
    for round in 0..64u8 {
        let (a, b) = (b'a' + round % 4, b'p' + round % 3);
        let after = a.to_ascii_uppercase();
        tokens.extend([
            Token::Literal(a),
            Token::Literal(b),
            if round == 0 {
                Token::Match { len: 1, distance }
            } else {
                Token::Rep {
                    len: 1,
                    slot: RepSlot::First,
                }
            },
            Token::Literal(after),
        ]);
        data.extend([a, b, a, after]);
    }

    let mut frame = Candidate::Identity.to_header_bytes().to_vec();
    frame.extend(encode_tokens_with(&data, &tokens));

    assert_decode_matches(&frame, &data, "one-byte match and reps");
}

#[test]
fn length_match_and_rep_models_adapt_independently() {
    // Guards against a future refactor collapsing Models::length_match/
    // length_rep back onto one shared Model (which would still round-trip
    // correctly, since encode and decode would agree either way, so
    // length_streams_through_both_split_models_roundtrip can't catch it):
    // trains length_match on value 10 many times through
    // the real EncodeSink path, then checks that a fresh models.length_rep
    // (never trained) still prices 10 at its untrained, higher cost —
    // proving the two fields are genuinely independent state, not aliases.
    let mut models = Models::new();
    let mut ac = BinaryEncoder::new();
    for _ in 0..50 {
        EncodeSink {
            tokens: &mut ac,
            raw: &mut BitWriter::new(),
            literals: &mut BinaryEncoder::new(),
        }
        .length(&mut models, CopyKind::Match, 10);
    }
    let trained_match_cost = ideal_cost_bucketed(&mut models.length_match, 0, 10);
    let untrained_rep_cost = ideal_cost_bucketed(&mut models.length_rep, 0, 10);
    assert!(
        trained_match_cost < untrained_rep_cost,
        "trained length_match cost ({trained_match_cost}) should be cheaper than \
         untrained length_rep cost ({untrained_rep_cost}) for the same value"
    );
}

#[test]
fn offsets_through_length_keyed_models_roundtrip() {
    // A hand-built token stream over all-zero data (so any distance validly
    // replays, no real repeat structure needed): 4 literals, then 30
    // Token::Match tokens of length MIN_MATCH_LEN (offset_len_state 0) at
    // distance 1 (training offset_len[0] on distance 1 alone), then 30
    // Token::Match tokens of a far longer length (offset_len_state
    // OFFSET_LEN_STATES - 1, saturated) at distance 2 (training
    // offset_len[3] on distance 2 alone, starting fresh). Pins that decode
    // keys the offset model on the already-decoded length exactly as the
    // encoder does: a decode that shared one model across lengths would
    // meet 30 observations of distance 1 at the first long match and
    // desync the rest of the stream.
    let short_len = u32::try_from(lz::MIN_MATCH_LEN).expect("MIN_MATCH_LEN fits u32");
    let long_len = short_len + u32::try_from(OFFSET_LEN_STATES).expect("tiny constant fits u32");
    let distance1 = NonZeroU32::new(1).expect("1 is not zero");
    let distance2 = NonZeroU32::new(2).expect("2 is not zero");
    let mut tokens = vec![
        Token::Literal(0),
        Token::Literal(0),
        Token::Literal(0),
        Token::Literal(0),
    ];
    tokens.extend(std::iter::repeat_n(
        Token::Match {
            len: short_len,
            distance: distance1,
        },
        30,
    ));
    tokens.extend(std::iter::repeat_n(
        Token::Match {
            len: long_len,
            distance: distance2,
        },
        30,
    ));
    let data = vec![0u8; 4 + 30 * short_len as usize + 30 * long_len as usize];

    let mut frame = Candidate::Identity.to_header_bytes().to_vec();
    frame.extend(encode_tokens_with(&data, &tokens));

    assert_decode_matches(&frame, &data, "offsets keyed on match length");
}

#[test]
fn offset_models_adapt_independently_by_length_state() {
    // Guards against a future refactor collapsing Models::offset_len's
    // four entries back onto fewer states (which would still round-trip
    // correctly, since encode and decode would agree either way, so
    // offsets_through_length_keyed_models_roundtrip can't catch it): trains
    // offset_len[0] (a length-MIN_MATCH_LEN match) on distance 10 many times
    // through the real EncodeSink path, then
    // checks that a fresh offset_len[OFFSET_LEN_STATES - 1] (never
    // trained, a far longer match's own state) still prices 10 at its
    // untrained, higher cost — proving the four entries are genuinely
    // independent state, not aliases.
    let mut models = Models::new();
    let mut ac = BinaryEncoder::new();
    let short_len = u32::try_from(lz::MIN_MATCH_LEN).expect("MIN_MATCH_LEN fits u32");
    for _ in 0..50 {
        EncodeSink {
            tokens: &mut ac,
            raw: &mut BitWriter::new(),
            literals: &mut BinaryEncoder::new(),
        }
        .offset(&mut models, short_len, 10);
    }
    let trained_cost = ideal_cost_bucketed(&mut models.offset_len, 0, 10);
    let untrained_cost = ideal_cost_bucketed(
        &mut models.offset_len,
        (OFFSET_LEN_STATES - 1) * TREE_NODES,
        10,
    );
    assert!(
        trained_cost < untrained_cost,
        "trained offset_len[0] cost ({trained_cost}) should be cheaper than untrained \
         offset_len[OFFSET_LEN_STATES - 1] cost ({untrained_cost}) for the same value"
    );
}

#[test]
fn offset_len_state_saturates_on_a_long_match() {
    // Real callers only ever pass a Token::Match length, which can run
    // into the thousands on highly repetitive input: offset_len_state must
    // saturate into the last state instead of panicking or indexing past
    // Models::offset_len's bounds.
    assert_eq!(
        offset_len_state(u32::try_from(lz::MIN_MATCH_LEN).unwrap() + 1_000),
        OFFSET_LEN_STATES - 1
    );
}

#[test]
fn decode_to_writer_bcj_path_covers_match_copies_too() {
    // A run of identical 5-byte instructions in the *filtered* stream
    // gives lz::parse_optimal real match/rep tokens to find, exercising
    // StreamingSink::copy's own undo call — the raw (pre-filter) bytes this
    // decodes to are not themselves repetitive, since each instance's
    // absolute-to-relative rewrite depends on its own position, proving
    // filters::bcj::Undo recomputes that per position rather than
    // replaying whatever the first instance resolved to.
    let unit = [0xE8u8, 0x00, 0x00, 0x00, 0x00];
    let filtered: Vec<u8> = unit.iter().copied().cycle().take(200).collect();
    let raw = filters::bcj::decode(&filtered);
    let mut frame = Candidate::Bcj.to_header_bytes().to_vec();
    frame.extend(encode_tokens(&filtered, Reach::Standard));

    assert_decode_matches(&frame, &raw, "Bcj path with match/rep copies");
}

#[test]
fn decode_to_writer_bcj_path_flushes_a_trailing_opcode_on_finish() {
    // The filtered stream ends on an 0xE8 opcode byte followed by only
    // 3 more bytes: one short of INSTRUCTION_LEN (5), so
    // filters::bcj::Undo::apply never resolves it and StreamUndo::Bcj's
    // `pending` is still non-empty when the token loop ends. Those 4
    // bytes only reach `writer` through StreamUndo::finish's flush
    // (codec.rs's own call, not filters::bcj::Undo::finish, which
    // undo_tests::matches_decode_too_short_for_any_instruction already
    // covers one layer below this one): turning that call into a no-op
    // silently drops them, a losslessness violation invisible to every
    // other Bcj fixture here because they all end on an instruction
    // boundary.
    let unit = [0xE8u8, 0x00, 0x00, 0x00, 0x00];
    let mut filtered: Vec<u8> = unit.iter().copied().cycle().take(200).collect();
    filtered.extend_from_slice(&[0xE8, 0x01, 0x02, 0x03]);
    let raw = filters::bcj::decode(&filtered);
    let mut frame = Candidate::Bcj.to_header_bytes().to_vec();
    frame.extend(encode_tokens(&filtered, Reach::Standard));

    assert_decode_matches(
        &frame,
        &raw,
        "StreamUndo::finish must flush a trailing buffered Bcj opcode",
    );
}

#[test]
fn truncated_header_is_rejected() {
    assert_eq!(decode(&[0u8; 4], MAX_DECODED_LEN), Err(Error::Truncated));
    assert_eq!(decode(&[], MAX_DECODED_LEN), Err(Error::Truncated));
}

#[test]
fn unknown_filter_selector_is_rejected_not_panicking() {
    // Kind byte 6 names no Candidate::from_header_bytes ever produces
    // (0=Identity, 1=Delta, 2=Bcj, 3=Transpose, 4=Base64, 5=Reverse): an
    // adversarial or future-format payload, never a bug in this decoder.
    let mut payload = vec![6u8, 0u8];
    payload.extend_from_slice(&1u32.to_le_bytes());
    payload.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(decode(&payload, MAX_DECODED_LEN), Err(Error::Corrupt));
}

#[test]
fn declared_length_lie_is_rejected_not_overallocated() {
    // A payload claiming a huge (u32::MAX) declared output length but
    // a token count of 0: decode must reject the mismatch, and must
    // do so in zero loop iterations rather than trying to honor the
    // claim by preallocating or looping toward it (rust-craft skill,
    // allocation-discipline). u32::MAX exceeds MAX_DECODED_LEN, so
    // this actually now hits the TooLarge fast-reject path below
    // before token_count is even consulted; kept as Corrupt's own
    // regression case too since it predates that check.
    let payload = lz_payload(Candidate::Identity.to_header_bytes(), u32::MAX, 0, &[]);
    assert_eq!(
        decode(&payload, MAX_DECODED_LEN),
        Err(Error::TooLarge {
            len: u32::MAX,
            max: MAX_DECODED_LEN
        })
    );
}

#[test]
fn declared_length_over_the_max_is_rejected_before_any_work() {
    // The declared length alone decides the rejection, so the token count
    // is zero: a mutated guard (#1124) then falls through to a fast
    // `Corrupt` instead of decoding `over` tokens for minutes, which
    // cargo-mutants reports as an undecided timeout. The amplification
    // shape, declared_len and token_count both past the max (see
    // MAX_DECODED_LEN's docs), stays pinned by the adversarial seed
    // `lz-declared-size-amplification-bomb`.
    let over = MAX_DECODED_LEN + 1;
    let payload = lz_payload(Candidate::Identity.to_header_bytes(), over, 0, &[]);
    assert_eq!(
        decode(&payload, MAX_DECODED_LEN),
        Err(Error::TooLarge {
            len: over,
            max: MAX_DECODED_LEN
        })
    );
}

#[test]
fn decode_clamps_a_max_len_above_max_decoded_len() {
    // decode is `#[doc(hidden)]` but still `pub`, reachable directly by
    // anything depending on this crate, not just decompress_bounded
    // (which always pre-clamps before calling in). Without decode's own
    // clamp, a caller passing u32::MAX here would relax the ceiling
    // past MAX_DECODED_LEN, the only value this decoder's worst-case
    // decode time has been measured against (S2-A27).
    let over = MAX_DECODED_LEN + 1;
    let payload = lz_payload(Candidate::Identity.to_header_bytes(), over, 0, &[]);
    assert_eq!(
        decode(&payload, u32::MAX),
        Err(Error::TooLarge {
            len: over,
            max: MAX_DECODED_LEN
        })
    );
}

/// A `Method::Lz` payload (filter selector, header, range-coded stream) of
/// one [`Token::Match`] of length 4 at `distance` and nothing before it,
/// coded through the real [`EncodeSink`] so the bit-level framing is what
/// [`decode`] reads: the decoder meets exactly the distance named, never
/// garbage from a mismatched model. `declared_len` is 4, one match's worth.
fn single_match_payload(distance: u32) -> Vec<u8> {
    let mut models = Models::new();
    let mut ac = BinaryEncoder::new();
    let mut raw = BitWriter::new();
    models
        .flag
        .encode_unary(&mut ac, flag_base(0), FlagKind::Match.index(), FLAG_MAX);
    let mut sink = EncodeSink {
        tokens: &mut ac,
        raw: &mut raw,
        literals: &mut BinaryEncoder::new(),
    };
    sink.length(&mut models, CopyKind::Match, 4);
    sink.offset(&mut models, 4, distance);

    // declared_len 4, token_count 1
    lz_payload_with_streams(
        Candidate::Identity.to_header_bytes(),
        4,
        1,
        [&ac.finish(), &raw.finish(), &[]],
    )
}

#[test]
fn bad_match_distance_is_rejected_not_panicking() {
    // Hand-crafted: one token (flag=Match), coded through a fresh
    // Encoder so the bit-level framing is real, at a position where no
    // output exists yet — the distance necessarily reaches before the
    // start of decoded output.
    let payload = single_match_payload(1);

    assert_eq!(decode(&payload, MAX_DECODED_LEN), Err(Error::Corrupt));
}

#[test]
fn ensure_room_rejects_growth_past_declared_len() {
    // Direct, not routed through decode(): output only ever grows, so
    // by the time a full decode loop finishes, the final `output.len()
    // != declared_len` check alone would already reject any payload
    // whose mid-stream growth ensure_room should have caught earlier,
    // with the exact same Err(Corrupt) — a decode()-level test can
    // never tell the two checks apart. This is the only place that
    // pins ensure_room itself is the one doing the rejecting (hard
    // rule 2, its own doc comment: "checked before every write rather
    // than trusted from the header").
    assert_eq!(ensure_room(6, 5, 10), Err(Error::Corrupt));
    assert_eq!(ensure_room(0, 1, 0), Err(Error::Corrupt));
    assert_eq!(ensure_room(5, 5, 10), Ok(()));
    assert_eq!(ensure_room(0, 0, 0), Ok(()));
}

/// Literals the overrun frames carry past their [`OVERRUN_DECLARED_LEN`].
const OVERRUN_TOKENS: u8 = 32;

/// What the overrun frames declare: a quarter of what their tokens produce.
const OVERRUN_DECLARED_LEN: u32 = 8;

/// A `Method::Lz` payload of [`OVERRUN_TOKENS`] literal tokens whose header
/// declares only [`OVERRUN_DECLARED_LEN`] bytes: every token is well formed
/// and the stream is the right length, so only the declared bound rejects it.
fn overrun_payload() -> Vec<u8> {
    let data: Vec<u8> = (0..OVERRUN_TOKENS).collect();
    let tokens: Vec<Token> = data.iter().map(|&byte| Token::Literal(byte)).collect();
    let coded = encode_tokens_with(&data, &tokens);
    let (header, streams) = split_token_header(&coded).expect("the encoder wrote a header");
    assert_eq!(header.raw_len, 0, "literals carry no raw bit");
    let literal_len = usize::try_from(header.literal_len).expect("a few bytes");
    let (tokens, literals) = streams.split_at(streams.len() - literal_len);
    lz_payload_with_streams(
        Candidate::Identity.to_header_bytes(),
        OVERRUN_DECLARED_LEN,
        header.token_count,
        [tokens, &[], literals],
    )
}

/// [`decode_tokens`] over [`overrun_payload`] into `sink`. Through
/// `decode_tokens`, not [`decode`] or [`count_tokens`]: their final length
/// check rejects the same frame with the same `Corrupt` after every token was
/// pushed, so only the sink's own length shows `ensure_room` ran first
/// (`output` was reserved to the declared length, and a push past it
/// reallocates through the infallible path, hard rule 2).
fn decode_overrun<S: DecodeSink<Err = Error>>(sink: &mut S) -> Result<(), Error> {
    let payload = overrun_payload();
    let (_, _, filtered) = split_selector(&payload).expect("the selector is valid");
    let coded =
        read_header(filtered, MAX_DECODED_LEN, Candidate::Identity).expect("the header is valid");
    decode_tokens(&coded, Reach::Standard, sink)
}

#[test]
fn a_whole_buffer_decode_stops_producing_at_the_declared_len() {
    let mut output = Vec::new();
    let mut sink = VecSink {
        output: &mut output,
    };

    assert_eq!(decode_overrun(&mut sink), Err(Error::Corrupt));
    assert_eq!(output.len(), OVERRUN_DECLARED_LEN as usize);
}

#[test]
fn a_counted_decode_stops_producing_and_counting_at_the_declared_len() {
    // `ensure_room` reads the bound off `Counted::len`, so a wrapper that
    // reported anything but its inner sink's length would let the overrun
    // through, into both the output and the counts (#1983).
    let mut output = Vec::new();
    let mut classes = ByteClasses::default();
    let mut sink = Counted {
        inner: VecSink {
            output: &mut output,
        },
        classes: &mut classes,
    };

    assert_eq!(decode_overrun(&mut sink), Err(Error::Corrupt));
    assert_eq!(output.len(), OVERRUN_DECLARED_LEN as usize);
    assert_eq!(
        classes,
        ByteClasses {
            literals: u64::from(OVERRUN_DECLARED_LEN),
            ..ByteClasses::default()
        }
    );
}

#[test]
fn a_streaming_decode_writes_no_byte_past_the_declared_len() {
    // The streamed bytes are already out when the final length check runs,
    // so the writer sees the overrun unless `ensure_room` stops it first.
    let mut written = Vec::new();

    let result = decode_to_writer(&overrun_payload(), MAX_DECODED_LEN, &mut written);

    assert_eq!(
        result.as_ref().map_err(as_codec_error),
        Err(Some(&Error::Corrupt))
    );
    assert_eq!(written.len(), OVERRUN_DECLARED_LEN as usize);
}

#[test]
fn match_distance_beyond_window_is_rejected() {
    // A standard frame's 21-bucket offset alphabet lets decode_offset
    // represent distances up to 2 * lz::WINDOW - 1, wider than any real
    // standard encoder ever emits
    // (its match finder never searches past lz::WINDOW): a distance
    // one past the window must be rejected on its own, before
    // ensure_room or copy_checked's own bounds checks even run.
    let over_window = u32::try_from(lz::WINDOW).expect("WINDOW fits u32") + 1;
    let payload = single_match_payload(over_window);

    assert_eq!(decode(&payload, MAX_DECODED_LEN), Err(Error::Corrupt));
}

#[test]
fn ensure_within_window_accepts_the_boundary_and_rejects_one_past() {
    // The decode-level test above only ever exercises a distance one
    // past the window against an empty output, where copy_checked's own
    // bounds check (distance > output.len()) independently produces the
    // identical Err(Corrupt): #390's mutation sweep found `>` -> `==`
    // and `>` -> `>=` both survive the full suite because of it. Unit
    // testing the extracted comparison directly, at exactly the
    // boundary in both directions, is the only way to tell `>` apart
    // from its neighbors without driving a window-sized decode.
    for reach in [Reach::Standard, Reach::Wide, Reach::Far] {
        let window = u32::try_from(reach.window()).expect("the window fits u32");
        assert_eq!(
            ensure_within_window(
                NonZeroU32::new(window).expect("a window is not zero"),
                reach
            ),
            Ok(()),
            "a distance exactly at the window edge is legal at {reach:?}"
        );
        assert_eq!(
            ensure_within_window(
                NonZeroU32::new(window + 1).expect("a window plus one is not zero"),
                reach
            ),
            Err(Error::Corrupt),
            "one past the window edge must be rejected at {reach:?}"
        );
    }
}

/// A `Method::Lz` frame whose last token is a match at `distance`, behind
/// a 256-byte ramp repeated out to `distance + 100` bytes, its selector
/// declaring `reach`; with the bytes it decodes to when `reach` allows
/// `distance`. The ramp's period makes a ring slot off by one read a
/// different byte, and the filler is a handful of long matches, so the
/// frame is cheap to code and to decode at any distance.
fn far_match_frame(distance: usize, reach: Reach) -> (Vec<u8>, Vec<u8>) {
    let mut tokens: Vec<Token> = (0..=255u8).map(Token::Literal).collect();
    let mut filled = 256usize;
    while filled < distance + 100 {
        let len = (distance + 100 - filled).min(65535);
        tokens.push(Token::Match {
            len: u32::try_from(len).expect("a match length fits u32"),
            distance: NonZeroU32::new(256).expect("256 is not zero"),
        });
        filled += len;
    }
    tokens.push(Token::Match {
        len: 4,
        distance: NonZeroU32::new(u32::try_from(distance).expect("fits u32"))
            .expect("a distance is not zero"),
    });
    let data = lz::replay(&tokens);
    let mut frame = selector(Candidate::Identity, reach).to_vec();
    frame.extend(encode_tokens_with(&data, &tokens));
    (frame, data)
}

#[test]
fn a_wide_frame_decodes_a_match_at_the_widest_distance_both_ways() {
    // Pins that the streaming ring's capacity is exactly the reach: a
    // ring one slot short overwrites the byte this match reads.
    let (frame, data) = far_match_frame(lz::WIDE_WINDOW, Reach::Wide);

    assert_decode_matches(&frame, &data, "a wide frame at WIDE_WINDOW");
}

#[test]
fn a_far_frame_decodes_a_match_at_the_farthest_distance_both_ways() {
    // The far reach's 24-bucket offset alphabet names 2^24 - 1, and the
    // streaming ring, sized by the declared length here, still holds the
    // byte this match reads.
    let (frame, data) = far_match_frame(lz::FAR_WINDOW, Reach::Far);

    assert_decode_matches(&frame, &data, "a far frame at FAR_WINDOW");
}

#[test]
fn reach_offset_alphabets_name_exactly_their_window() {
    // Standard and wide share the 21 buckets every frame before the far
    // reach used, so their bodies are byte-identical to the old encoder's.
    for (reach, buckets) in [(Reach::Standard, 21), (Reach::Wide, 21), (Reach::Far, 24)] {
        assert_eq!(reach.offset_buckets(), buckets, "{reach:?}");
        let window = u32::try_from(reach.window()).expect("the window fits u32");
        assert_eq!(lz::bucket(window), buckets - 1, "{reach:?}");
    }
}

#[test]
fn a_standard_frame_rejects_a_match_past_the_standard_window_both_ways() {
    let (wide, _) = far_match_frame(lz::WINDOW + 1, Reach::Wide);
    let (standard, _) = far_match_frame(lz::WINDOW + 1, Reach::Standard);

    assert!(
        decode(&wide, MAX_DECODED_LEN).is_ok(),
        "the wide twin decodes"
    );
    assert_eq!(decode(&standard, MAX_DECODED_LEN), Err(Error::Corrupt));
    assert!(matches!(
        decode_streaming(&standard, MAX_DECODED_LEN),
        Err(crate::WriteError::Decode(Error::Corrupt))
    ));
}

#[test]
fn selector_carries_reach_in_the_top_two_bits_and_splits_back() {
    for candidate in [
        Candidate::Identity,
        Candidate::Delta(crate::test_support::nz(4)),
        Candidate::ReverseDelta(crate::test_support::nz(20)),
    ] {
        let narrow = candidate.to_header_bytes();
        for (code, reach) in [(0u8, Reach::Standard), (1, Reach::Wide), (2, Reach::Far)] {
            let bytes = selector(candidate, reach);
            assert_eq!(bytes, [narrow[0] | code << REACH_SHIFT, narrow[1]]);
            let payload = [bytes[0], bytes[1], 9];
            let (split_candidate, split_reach, rest) =
                split_selector(&payload).expect("a selector");
            assert_eq!(
                (split_candidate, split_reach, rest),
                (candidate, reach, &[9u8][..])
            );
        }
        // Reach code 3 names no reach, whatever the filter.
        assert_eq!(
            split_selector(&[narrow[0] | 3 << REACH_SHIFT, narrow[1], 0]),
            Err(Error::Corrupt)
        );
    }
    // A reach on a kind no candidate has is still no candidate.
    assert_eq!(
        split_selector(&[1 << REACH_SHIFT | 7, 0, 0]),
        Err(Error::Corrupt)
    );
}

/// The [`Reach`] an encoded payload's selector declares.
fn declared_reach(encoded: &[u8]) -> Reach {
    let (_, reach, _) = split_selector(encoded).expect("an encoded payload opens with a selector");
    reach
}

#[test]
fn encode_declares_the_wide_reach_when_a_repeat_sits_past_the_standard_window() {
    // A record, a run of zeros past the standard window, the record
    // again: only a wide match reaches the first copy.
    let ReachWinningSearch { data, encoded, .. } = reach_winning_search(Reach::Wide);

    assert_eq!(declared_reach(encoded), Reach::Wide);
    assert_decode_matches(encoded, data, "a repeat past the standard window");
}

#[test]
fn encode_keeps_the_standard_reach_when_the_wide_parse_buys_nothing() {
    // Longer than the window and with nothing to reach: both parses give
    // the same body, a tie, which goes to the standard reach.
    let data = vec![0u8; lz::WINDOW + 4096];

    let encoded = encode(&data);

    assert_eq!(declared_reach(&encoded), Reach::Standard);
    assert_decode_matches(&encoded, &data, "a run longer than the window");
}

#[test]
fn encode_declares_the_far_reach_when_a_repeat_sits_past_the_wide_window() {
    // A record, a run of zeros past the wide window, the record again:
    // only a far match reaches the first copy.
    let ReachWinningSearch { data, encoded, .. } = reach_winning_search(Reach::Far);

    assert_eq!(declared_reach(encoded), Reach::Far);
    assert_decode_matches(encoded, data, "a repeat past the wide window");
}

#[test]
fn encode_reaches_a_wide_repeat_through_the_far_trial_on_far_sized_input() {
    // Longer than the wide window, with its one long repeat inside it:
    // input past the wide window runs no wide trial, so the far trial is
    // the one that reaches the repeat.
    let record = crate::test_support::record_text(2);
    let mut data = record.clone();
    data.resize(lz::WINDOW + record.len() + 4096, 0);
    data.extend_from_slice(&record);
    data.resize(lz::WIDE_WINDOW + 4096, 0);

    let encoded = encode(&data);

    assert_eq!(declared_reach(&encoded), Reach::Far);
    assert_decode_matches(&encoded, &data, "a wide repeat in a far-sized input");
}

#[test]
fn reach_trial_names_the_one_reach_each_input_length_tries() {
    for (len, reach) in [
        (lz::WINDOW, None),
        (lz::WINDOW + 1, Some(Reach::Wide)),
        (lz::WIDE_WINDOW, Some(Reach::Wide)),
        (lz::WIDE_WINDOW + 1, Some(Reach::Far)),
    ] {
        assert_eq!(reach_trial(len), reach, "{len} bytes");
    }
}

#[test]
fn an_idle_thread_starting_the_wide_trial_early_never_changes_the_payload() {
    // Two candidates that both run at once, so the first to finish finds
    // the other still running and starts the wide trial of its own body,
    // a guess the payload must not show. Only a wide match reaches the
    // first record, so the wide frame wins.
    let record = crate::test_support::record_text(2);
    let mut data = record.clone();
    data.resize(lz::WINDOW + record.len() + 4096, 0);
    data.extend_from_slice(&record);
    let candidates = [Candidate::Identity, Candidate::Reverse];

    let serial = search(&data, &candidates, NonZeroUsize::MIN);

    // Two workers is every thread the two candidates can use.
    assert_eq!(
        search(&data, &candidates, crate::test_support::nz(2)),
        serial
    );
    let (_, reach, _) = serial.expect("two candidates");
    assert_eq!(reach, Reach::Wide);
}

/// An input where the trial at `reach` wins, and what the serial [`encode`]
/// makes of it: an early guess either way, and the reach trial on whichever
/// thread, must reproduce that result.
struct ReachWinningSearch {
    /// [`Reach::Wide`] or [`Reach::Far`], the reach whose trial wins.
    reach: Reach,
    /// A record repeated just past the window of the reach below `reach`.
    data: Vec<u8>,
    /// The serial [`encode`] of `data`.
    encoded: Vec<u8>,
    /// The narrow winner among [`filters::select::pick`]'s candidates for
    /// `data`, as [`widen`] takes it.
    winner: Winner,
    /// `encoded` split at its selector: the result a serial [`search`]
    /// writes.
    serial: Trial,
}

/// The [`ReachWinningSearch`] for `reach`, [`Reach::Wide`] or [`Reach::Far`].
fn build_reach_winning_search(reach: Reach) -> ReachWinningSearch {
    let past = match reach {
        Reach::Wide => lz::WINDOW,
        Reach::Far => lz::WIDE_WINDOW,
        Reach::Standard => unreachable!("no reach sits below the standard one"),
    };
    let record = crate::test_support::record_text(2);
    let mut data = record.clone();
    data.resize(past + record.len() + 4096, 0);
    data.extend_from_slice(&record);
    let encoded = encode(&data);
    let (candidate, declared, body) = split_selector(&encoded).expect("a selector");
    let serial = (candidate, declared, body.to_vec());
    // The oracle is pinned apart from `widen`, which `encode` itself calls.
    assert_eq!(
        serial,
        (candidate, reach, trial_body(&data, candidate, reach)),
        "the {reach:?} trial wins on this input"
    );
    // The shortlist `encode` searched, which the winner's index refers to.
    let index = filters::select::pick(&data)
        .iter()
        .position(|&shortlisted| shortlisted == candidate)
        .expect("the winner is a candidate");
    let narrow = trial_body(&data, candidate, Reach::Standard);
    ReachWinningSearch {
        reach,
        data,
        encoded,
        winner: (index, candidate, narrow),
        serial,
    }
}

/// A [`ReachWinningSearch`] at each reach whose trial can win, built once
/// per test process and read by the `widen_*` tests and the `encode` tests
/// on the same inputs: the wide entry, whose [`reach_trial`] is wide, and
/// the far one, whose is far. Each entry costs a serial encode of its
/// input; built per test, the five tests paid them five times (#1841).
static REACH_WINNING_SEARCHES: LazyLock<[ReachWinningSearch; 2]> =
    LazyLock::new(|| [Reach::Wide, Reach::Far].map(build_reach_winning_search));

/// The [`REACH_WINNING_SEARCHES`] entry for `reach`.
fn reach_winning_search(reach: Reach) -> &'static ReachWinningSearch {
    REACH_WINNING_SEARCHES
        .iter()
        .find(|search| search.reach == reach)
        .expect("a winning reach")
}

#[test]
fn widen_joins_a_right_guess_and_matches_the_serial_search() {
    for ReachWinningSearch {
        reach,
        data,
        winner,
        serial,
        ..
    } in &*REACH_WINNING_SEARCHES
    {
        let (index, candidate, _) = *winner;
        let widened = thread::scope(|scope| {
            let handle = scope.spawn(|| trial_body(data, candidate, *reach));
            widen(data, winner.clone(), Some((index, handle)), *reach)
        });
        assert_eq!(&widened, serial, "{reach:?}");
    }
}

#[test]
fn widen_ignores_a_wrong_guess_and_matches_the_serial_search() {
    for ReachWinningSearch {
        reach,
        data,
        winner,
        serial,
        ..
    } in &*REACH_WINNING_SEARCHES
    {
        // Any shortlist position but the winner's is a wrong guess.
        let wrong = usize::from(winner.0 == 0);
        let widened = thread::scope(|scope| {
            // An empty body would win were it consumed.
            let handle = scope.spawn(Vec::new);
            widen(data, winner.clone(), Some((wrong, handle)), *reach)
        });
        assert_eq!(&widened, serial, "{reach:?}");
    }
}

#[test]
fn widen_without_a_guess_matches_the_serial_search() {
    for ReachWinningSearch {
        reach,
        data,
        winner,
        serial,
        ..
    } in &*REACH_WINNING_SEARCHES
    {
        let widened = widen(data, winner.clone(), None, *reach);
        assert_eq!(&widened, serial, "{reach:?}");
    }
}

#[test]
fn a_shortlist_of_one_matches_the_serial_search_at_any_workers() {
    // One worker runs the narrow trial then the reach trial; two run the
    // reach trial beside the narrow one.
    for ReachWinningSearch {
        reach,
        data,
        winner,
        serial,
        ..
    } in &*REACH_WINNING_SEARCHES
    {
        let (_, candidate, _) = *winner;
        for workers in [1, 2] {
            let found = search(data, &[candidate], crate::test_support::nz(workers));
            assert_eq!(found.as_ref(), Some(serial), "{reach:?}, {workers} workers");
        }
    }
}

#[test]
fn a_shortlist_of_one_keeps_the_narrow_reach_when_no_reach_trial_is_smaller() {
    // A far-sized run with nothing to reach: the narrow and far parses give
    // the same body, and the tie keeps the narrow reach whichever thread
    // ran it.
    let data = vec![0u8; lz::WIDE_WINDOW + 4096];
    let narrow = trial_body(&data, Candidate::Identity, Reach::Standard);

    for workers in [1, 2] {
        let found = search(
            &data,
            &[Candidate::Identity],
            crate::test_support::nz(workers),
        );
        assert_eq!(
            found,
            Some((Candidate::Identity, Reach::Standard, narrow.clone())),
            "{workers} workers"
        );
    }
}

#[test]
fn caller_supplied_max_len_below_max_decoded_len_is_honored() {
    // A frame legal under MAX_DECODED_LEN can still be rejected by a
    // caller's tighter max_len, proving the parameter is a real
    // additional bound, not a synonym for the constant.
    let data = b"the quick brown fox jumps over a lazy dog";
    let encoded = encode(data);
    let declared_len = u32::try_from(data.len()).unwrap();
    assert_eq!(
        decode(&encoded, declared_len - 1),
        Err(Error::TooLarge {
            len: declared_len,
            max: declared_len - 1
        })
    );
    assert_eq!(
        decode(&encoded, declared_len).as_deref(),
        Ok(data.as_slice())
    );
}

#[test]
fn fresh_residual_tree_costs_exactly_the_raw_residual_bits() {
    // A fresh binary Model prices either bit at exactly 1.0, so before any
    // update a tree costs what raw residual bits cost: the whole S2-A114
    // gain comes from adaptation, none from accounting.
    for value in [1u32, 2, 3, 7, 16, 31, 1_000, 65_535, (1 << 16) + 12_345] {
        let mut tree = ResidualTree::try_new(lz::LENGTH_BUCKETS).expect("small allocation");
        let raw = f64::from(bucket_bits(lz::bucket(value)));
        let cost = tree.ideal_cost_bits(value);
        assert!((cost - raw).abs() < 1e-12, "value {value}: {cost} vs {raw}");
    }
}

#[test]
fn residual_tree_learns_only_its_modeled_bits() {
    // 1_000 sits in bucket 9: four modeled residual bits, five raw. A
    // repeated value drives the modeled four toward free, never the raw
    // five, so the cost converges to just above 5 and never below it.
    let mut tree = ResidualTree::try_new(lz::LENGTH_BUCKETS).expect("small allocation");
    let mut last = f64::INFINITY;
    for _ in 0..50 {
        last = tree.ideal_cost_bits(1_000);
    }
    assert!(last > 5.0 && last < 5.5, "converged cost {last}");
}

#[test]
fn residual_tree_buckets_do_not_share_nodes() {
    // Training bucket 9 must leave bucket 10's walk at its fresh price.
    let mut tree = ResidualTree::try_new(lz::LENGTH_BUCKETS).expect("small allocation");
    for _ in 0..50 {
        let _ = tree.ideal_cost_bits(1_000);
    }
    let cost = tree.ideal_cost_bits(2_000);
    assert!((cost - 10.0).abs() < 1e-12, "bucket 10 cost {cost}");
}

/// Values spanning every length bucket: each bucket's smallest and largest
/// value and two between, repeated so the trees adapt mid-stream.
fn residual_tree_values() -> Vec<u32> {
    let mut values = Vec::new();
    for _ in 0..4 {
        for b in 0..lz::LENGTH_BUCKETS {
            let low = 1u32 << b;
            let high = (low << 1) - 1;
            values.extend([low, low + (high - low) / 3, high - (high - low) / 5, high]);
        }
    }
    values
}

#[test]
fn residual_tree_decode_inverts_encode_in_every_bucket() {
    let values = residual_tree_values();
    let mut tree = ResidualTree::try_new(lz::LENGTH_BUCKETS).expect("small allocation");
    let (bytes, raw_bytes) = encode_residuals(&mut tree, &values);

    let mut tree = ResidualTree::try_new(lz::LENGTH_BUCKETS).expect("small allocation");
    let mut ac = BinaryDecoder::new(&bytes);
    let mut raw = BitReader::new(&raw_bytes);
    for &value in &values {
        // The caller decodes the bucket symbol first; here it is known.
        assert_eq!(tree.decode(&mut ac, &mut raw, lz::bucket(value)), value);
    }
}

/// `values` through `tree`, returning the token stream and the raw bit
/// stream.
fn encode_residuals(tree: &mut ResidualTree, values: &[u32]) -> (Vec<u8>, Vec<u8>) {
    let mut ac = BinaryEncoder::new();
    let mut raw = BitWriter::new();
    for &value in values {
        tree.encode(&mut ac, &mut raw, value);
    }
    (ac.finish(), raw.finish())
}

#[test]
fn residual_tree_decode_leaves_the_encoders_node_state() {
    // Decoding any injective relabeling of the nodes (`base - node` for
    // `base + node`) still reproduces the values, because both trees start
    // fresh. Only the layout invariant tells them apart: after the same
    // stream, the decoder's nodes must sit where the encoder's did, so a
    // walk priced through either tree costs the same.
    let values = residual_tree_values();
    let mut encoder_tree = ResidualTree::try_new(lz::LENGTH_BUCKETS).expect("small allocation");
    let (bytes, raw_bytes) = encode_residuals(&mut encoder_tree, &values);

    let mut decoder_tree = ResidualTree::try_new(lz::LENGTH_BUCKETS).expect("small allocation");
    let mut ac = BinaryDecoder::new(&bytes);
    let mut raw = BitReader::new(&raw_bytes);
    for &value in &values {
        assert_eq!(
            decoder_tree.decode(&mut ac, &mut raw, lz::bucket(value)),
            value
        );
    }
    for &value in &values {
        let encoded = encoder_tree.ideal_cost_bits(value);
        let decoded = decoder_tree.ideal_cost_bits(value);
        assert!(
            (encoded - decoded).abs() < 1e-12,
            "value {value}: encoder tree prices {encoded}, decoder tree {decoded}"
        );
    }
}

#[test]
fn residual_tree_price_matches_what_it_codes() {
    // The probe the tests above price with must price what `encode` codes:
    // the ideal cost of a stream and its real coded size agree to the
    // coder's few bytes of flush and quantization slack.
    let values = residual_tree_values();
    let mut priced = ResidualTree::try_new(lz::LENGTH_BUCKETS).expect("small allocation");
    let ideal: f64 = values.iter().map(|&v| priced.ideal_cost_bits(v)).sum();
    let mut coded = ResidualTree::try_new(lz::LENGTH_BUCKETS).expect("small allocation");
    let (bytes, raw_bytes) = encode_residuals(&mut coded, &values);
    #[allow(
        clippy::cast_precision_loss,
        reason = "a few hundred bytes of test output, far below f64's 2^53"
    )]
    let real = ((bytes.len() + raw_bytes.len()) * 8) as f64;
    assert!(
        (real - ideal).abs() < 64.0,
        "coded {real} bits vs priced {ideal} bits"
    );
}

#[test]
fn length_residual_trees_roundtrip_through_a_frame() {
    // 30 matches of length 50 (bucket 5, five residual bits, the top four
    // modeled) over all-zero data: pins that decode reads the residual bits
    // through the same trees the encoder wrote them with, where a decoder
    // reading them raw would desync.
    let distance = NonZeroU32::new(1).expect("1 is not zero");
    let mut tokens = vec![Token::Literal(0); 4];
    tokens.extend(std::iter::repeat_n(Token::Match { len: 50, distance }, 30));
    let data = vec![0u8; 4 + 30 * 50];

    let mut frame = Candidate::Identity.to_header_bytes().to_vec();
    frame.extend(encode_tokens_with(&data, &tokens));

    assert_decode_matches(&frame, &data, "residual bits through trees");
}

#[test]
fn length_residual_trees_adapt_independently_by_kind() {
    // Trains the match tree through the real EncodeSink path, then checks
    // the rep tree still prices the same value at its fresh, higher cost:
    // two genuinely separate trees, not aliases a round-trip cannot tell.
    let mut models = Models::new();
    let mut ac = BinaryEncoder::new();
    for _ in 0..50 {
        EncodeSink {
            tokens: &mut ac,
            raw: &mut BitWriter::new(),
            literals: &mut BinaryEncoder::new(),
        }
        .length(&mut models, CopyKind::Match, 50);
    }
    let trained = models.length_match_residual.ideal_cost_bits(50);
    let untrained = models.length_rep_residual.ideal_cost_bits(50);
    assert!(
        trained < untrained,
        "trained match tree ({trained}) should undercut the untrained rep tree ({untrained})"
    );
}

#[test]
fn streaming_rejects_bad_match_distance_not_panicking() {
    // Same hand-crafted single-Match-token payload as
    // bad_match_distance_is_rejected_not_panicking, driven through
    // decode_to_writer's own loop instead of decode's: the two loops
    // are separate code, so this checks the new one's wiring directly
    // rather than trusting decode's coverage to also prove it.
    let payload = single_match_payload(1);

    let err = decode_streaming(&payload, MAX_DECODED_LEN)
        .expect_err("distance reaching before the start of output must be rejected");
    assert_eq!(as_codec_error(&err), Some(&Error::Corrupt));
}

#[test]
fn streaming_rejects_match_distance_beyond_window() {
    let over_window = u32::try_from(lz::WINDOW).expect("WINDOW fits u32") + 1;
    let payload = single_match_payload(over_window);

    let err = decode_streaming(&payload, MAX_DECODED_LEN)
        .expect_err("a distance past lz::WINDOW must be rejected");
    assert_eq!(as_codec_error(&err), Some(&Error::Corrupt));
}

#[test]
fn streaming_rejects_declared_length_over_the_max_before_any_work() {
    let over = MAX_DECODED_LEN + 1;
    let payload = lz_payload(Candidate::Identity.to_header_bytes(), over, 0, &[]);
    let err = decode_streaming(&payload, MAX_DECODED_LEN)
        .expect_err("declared length past MAX_DECODED_LEN must be rejected");
    assert_eq!(
        as_codec_error(&err),
        Some(&Error::TooLarge {
            len: over,
            max: MAX_DECODED_LEN
        })
    );
}

#[test]
fn streaming_falls_back_to_decode_for_transpose_declared_length_over_the_max() {
    // Same declared-length rejection as the Identity case above, but
    // routed through decode_to_writer's fallback branch (the
    // candidates, Transpose and Base64, that still need decode's own
    // whole-buffer path), which must reject before calling it, not after.
    // Identity, Delta, and Bcj all stream instead (research/JOURNAL.md
    // S1-P7).
    let over = MAX_DECODED_LEN + 1;
    let payload = lz_payload(
        Candidate::Transpose(crate::test_support::nz(2)).to_header_bytes(),
        over,
        0,
        &[],
    );
    let err = decode_streaming(&payload, MAX_DECODED_LEN)
        .expect_err("declared length past MAX_DECODED_LEN must be rejected");
    assert_eq!(
        as_codec_error(&err),
        Some(&Error::TooLarge {
            len: over,
            max: MAX_DECODED_LEN
        })
    );
}

#[test]
fn streaming_propagates_the_writer_error_unwrapped() {
    // Distinguishes the two error origins decode_to_writer's docs
    // promise: a decode error comes back as WriteError::Decode
    // (as_codec_error unwraps it above), but a failure from the writer
    // itself must come back as WriteError::Io, carrying exactly what
    // the writer produced, not re-wrapped.
    struct FailingWriter;
    impl std::io::Write for FailingWriter {
        fn write(&mut self, _buf: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    let data = b"abcdefg ".repeat(50);
    let encoded = encode(&data);
    assert_eq!(
        encoded[0], 0,
        "expected Candidate::Identity for this fixture"
    );
    let mut writer = FailingWriter;
    let err = decode_to_writer(&encoded, MAX_DECODED_LEN, &mut writer)
        .expect_err("a writer that always fails must surface its error");
    assert!(
        as_codec_error(&err).is_none(),
        "a writer failure is not a decode Error and must not downcast to one"
    );
    match err {
        crate::WriteError::Io(err) => assert_eq!(err.kind(), std::io::ErrorKind::BrokenPipe),
        crate::WriteError::Decode(err) => {
            panic!("expected WriteError::Io, got Decode({err:?})")
        }
    }
}

#[test]
fn the_coded_length_names_the_streams_extent() {
    // ADR-0067: a payload spans its selector, header and exactly the stream
    // its header declares, so a frame's end is known without decoding it.
    let payload = encode(
        b"the quick brown fox jumps over the lazy dog. "
            .repeat(40)
            .as_slice(),
    );
    let Extent {
        payload_len,
        output_len,
    } = declared_extent(&payload).expect("a real payload has an extent");
    assert_eq!(payload_len, payload.len());
    assert_eq!(output_len, 45 * 40);

    // The next frame's bytes past it are not the stream's.
    let mut run_on = payload.clone();
    run_on.extend_from_slice(b"next frame");
    assert_eq!(
        declared_extent(&run_on).map(|e| e.payload_len),
        Ok(payload.len())
    );
    assert_eq!(decode(&run_on, MAX_DECODED_LEN), Err(Error::Corrupt));

    // A stream cut short of its declared length is truncated, never read
    // as the zero bits the range decoder pads a short stream with. The
    // extent needs the selector and header alone.
    for cut in 0..EXTENT_PREFIX_LEN {
        assert_eq!(
            declared_extent(&payload[..cut]).map(|e| e.payload_len),
            Err(Error::Truncated),
            "cut at {cut}"
        );
    }
    for cut in 0..payload.len() {
        assert_eq!(
            decode(&payload[..cut], MAX_DECODED_LEN),
            Err(Error::Truncated)
        );
    }
}

#[test]
fn a_hostile_coded_length_is_truncated_not_allocated() {
    // The field is compared with the bytes present and sizes nothing.
    let mut payload = lz_payload(Candidate::Identity.to_header_bytes(), 4, 1, &[0; 3]);
    let field = SELECTOR_LEN + TOKEN_HEADER_LEN - size_of::<u64>();
    payload[field..field + size_of::<u64>()].copy_from_slice(&u64::MAX.to_le_bytes());
    assert_eq!(
        declared_extent(&payload).map(|e| e.payload_len),
        Err(Error::Truncated)
    );
    assert_eq!(decode(&payload, MAX_DECODED_LEN), Err(Error::Truncated));
}

#[test]
fn a_literal_length_past_the_coded_bytes_is_corrupt_not_a_size() {
    // The literal stream is the tail of the coded bytes, so a length past
    // them names bytes no frame holds: compared with the bytes present,
    // never allocated or sliced from (hard rule 2).
    let payload = encode(
        b"the quick brown fox jumps over the lazy dog. "
            .repeat(40)
            .as_slice(),
    );
    let field = SELECTOR_LEN + TOKEN_HEADER_LEN - 2 * size_of::<u64>();
    let coded_len = payload.len() - EXTENT_PREFIX_LEN;
    for literal_len in [coded_len as u64 + 1, u64::MAX] {
        let mut forged = payload.clone();
        forged[field..field + size_of::<u64>()].copy_from_slice(&literal_len.to_le_bytes());
        assert_eq!(decode(&forged, MAX_DECODED_LEN), Err(Error::Corrupt));
    }
}

#[test]
fn a_raw_length_past_the_bytes_before_the_literal_stream_is_corrupt() {
    // The raw bit stream is the tail of what the literal stream leaves, so
    // a length past that names bytes no frame holds, however large, and
    // is compared, never allocated or sliced from (hard rule 2).
    let payload = encode(
        b"the quick brown fox jumps over the lazy dog. "
            .repeat(40)
            .as_slice(),
    );
    let (header, _) = split_token_header(&payload[SELECTOR_LEN..]).expect("a header");
    let field = SELECTOR_LEN + TOKEN_HEADER_LEN - 3 * size_of::<u64>();
    let room = header.coded_len - header.literal_len;
    let forge = |raw_len: u64| {
        let mut forged = payload.clone();
        forged[field..field + size_of::<u64>()].copy_from_slice(&raw_len.to_le_bytes());
        forged
    };
    for raw_len in [room + 1, u64::MAX] {
        assert_eq!(
            decode(&forge(raw_len), MAX_DECODED_LEN),
            Err(Error::Corrupt),
            "raw_len {raw_len}"
        );
    }
    // At the boundary every byte before the literals is raw: a split, not
    // a rejection, leaving the token stream empty.
    let forged = forge(room);
    let coded = read_header(
        &forged[SELECTOR_LEN..],
        MAX_DECODED_LEN,
        Candidate::Identity,
    )
    .expect("room is a raw length the bytes hold");
    assert_eq!(coded.tokens, []);
    assert_eq!(coded.raw.len() as u64, room);
}

#[test]
fn every_raw_bit_and_no_other_is_in_the_raw_stream() {
    // Matches at distances whose residual bits are known, and lengths
    // past the tree's four modeled bits: the raw stream holds exactly the
    // distances' residual bits and the lengths' unmodeled ones, packed,
    // between the token stream and the literal stream.
    let lengths = [4u32, 50, 300, 4];
    let distances = [1u32, 3, 1000, 70_000];
    let mut tokens = vec![Token::Literal(0)];
    let mut data_len = 1;
    let mut raw_bits = 0;
    for (len, distance) in lengths.into_iter().zip(distances) {
        let distance = NonZeroU32::new(distance.min(data_len)).expect("at least 1");
        tokens.push(Token::Match { len, distance });
        data_len += len;
        raw_bits += bucket_bits(lz::bucket(distance.get())) + ResidualTree::raw_bits(len);
    }
    let data = vec![0u8; data_len as usize];
    let coded = encode_tokens_with(&data, &tokens);
    let (header, _) = split_token_header(&coded).expect("the encoder wrote a header");
    assert!(raw_bits > 8, "{raw_bits}: the case spans bytes");
    assert_eq!(header.raw_len, u64::from(raw_bits.div_ceil(8)));

    let mut frame = Candidate::Identity.to_header_bytes().to_vec();
    frame.extend_from_slice(&coded);
    assert_decode_matches(&frame, &data, "raw bits in their own stream");
}

#[test]
fn the_literal_stream_is_the_tail_of_the_coded_bytes() {
    // 32 literals and no copy: every byte codes through the literal walk,
    // so the literal stream is most of the frame, and the token stream
    // (32 flags) is the rest.
    let data: Vec<u8> = (0..OVERRUN_TOKENS).collect();
    let tokens: Vec<Token> = data.iter().map(|&byte| Token::Literal(byte)).collect();
    let coded = encode_tokens_with(&data, &tokens);
    let (header, streams) = split_token_header(&coded).expect("the encoder wrote a header");
    assert_eq!(header.coded_len, streams.len() as u64);
    let literal_len = usize::try_from(header.literal_len).expect("a few bytes");
    assert!(
        0 < literal_len && literal_len < streams.len(),
        "{literal_len}"
    );
    let (token_stream, literal_stream) = streams.split_at(streams.len() - literal_len);

    // Both streams are read: cut from the token stream's end the frame
    // still names the same lengths, so it is Truncated, not a shorter decode.
    assert!(!token_stream.is_empty() && !literal_stream.is_empty());
    let mut frame = Candidate::Identity.to_header_bytes().to_vec();
    frame.extend_from_slice(&coded);
    assert_decode_matches(&frame, &data, "literals through the tail stream");
    frame.pop();
    assert_eq!(decode(&frame, MAX_DECODED_LEN), Err(Error::Truncated));
}

#[test]
fn a_frame_that_codes_no_literal_writes_no_literal_stream() {
    // The binary coder's flush is four bytes: a frame with nothing to
    // put in it leaves it out.
    let coded = encode_tokens_with(&[], &[]);
    let (header, streams) = split_token_header(&coded).expect("the encoder wrote a header");
    assert_eq!(header.literal_len, 0);
    assert_eq!(header.coded_len, streams.len() as u64);
}

#[test]
fn literal_rich_data_round_trips_under_every_filter() {
    // Hard rule 1's target class for the literal walk: bytes the parse
    // codes as literals, through each filter a selector can name, so the
    // walk meets the context every filter's output gives it.
    let mut state = 0x2545_F491u32;
    let noise: Vec<u8> = (0..3000)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            (state >> 24) as u8
        })
        .collect();
    let text = crate::test_support::record_text(60);
    let wrapped = filters::base64_unwrap::decode(&text);
    let stride = crate::test_support::nz(4);
    let cases = [
        (Candidate::Identity, noise.clone()),
        (Candidate::Delta(stride), noise.clone()),
        (Candidate::Bcj, noise.clone()),
        (
            Candidate::Transpose(crate::test_support::nz(8)),
            noise.clone(),
        ),
        (Candidate::Base64, wrapped),
        (Candidate::Reverse, noise.clone()),
        (Candidate::ReverseDelta(stride), noise),
    ];
    for (candidate, data) in cases {
        let forced = forced_payload(candidate, &data);
        assert_decode_matches(&forced, &data, &format!("{candidate:?}"));
    }
}

/// The `Method::Lz` payload of `data` filtered through `candidate`
/// whatever [`filters::select::pick`] would choose, so a decode path is
/// reached by a data class the picker might decline.
fn forced_payload(candidate: Candidate, data: &[u8]) -> Vec<u8> {
    let mut payload = candidate.to_header_bytes().to_vec();
    payload.extend(encode_tokens(
        &apply_filter(candidate, data),
        Reach::Standard,
    ));
    payload
}

#[test]
fn base64_text_picks_the_base64_filter_and_beats_identity() {
    let wrapped = filters::base64_unwrap::decode(&crate::test_support::record_text(60));
    let encoded = encode(&wrapped);
    assert_eq!(
        Candidate::from_header_bytes([encoded[0], encoded[1]]),
        Some(Candidate::Base64)
    );
    assert!(
        encoded.len() < SELECTOR_LEN + encode_tokens(&wrapped, Reach::Standard).len(),
        "unwrapping must beat coding the base64 text as it stands"
    );
    assert_decode_matches(&encoded, &wrapped, "picked Base64");
}

#[test]
fn base64_roundtrips_at_every_padding_length() {
    // 0, 1 and 2 padding characters, whichever filter the picker chose,
    // and the Base64 path itself forced for each.
    for len in 1..=14 {
        let wrapped = filters::base64_unwrap::decode(&crate::test_support::record_text(3)[..len]);
        roundtrip(&wrapped);
        let forced = forced_payload(Candidate::Base64, &wrapped);
        assert_decode_matches(&forced, &wrapped, &format!("forced Base64, {len} bytes"));
        let Extent { output_len, .. } = declared_extent(&forced).expect("a real payload");
        assert_eq!(output_len, wrapped.len() as u64, "{len} bytes");
    }
}

#[test]
fn base64_extent_is_the_unwrapped_length_re_wrapped() {
    // The header declares the filtered length; the frame's extent is what
    // it decodes to, which framing budgets against (ADR-0071).
    let wrapped = filters::base64_unwrap::decode(&crate::test_support::record_text(60));
    let forced = forced_payload(Candidate::Base64, &wrapped);
    let (_, _, rest) = split_selector(&forced).expect("selector");
    let (header, _) = split_token_header(rest).expect("header");
    assert_eq!(header.declared_len as usize, wrapped.len() / 4 * 3);
    let extent = declared_extent(&forced).expect("extent");
    assert_eq!(extent.output_len, wrapped.len() as u64);
}

#[test]
fn base64_output_past_max_len_is_rejected_though_the_filtered_length_fits() {
    // The filtered bytes are three quarters of the output: a cap on them
    // alone would let `max_len - 1` through, then allocate past it.
    let wrapped = filters::base64_unwrap::decode(&crate::test_support::record_text(60));
    let forced = forced_payload(Candidate::Base64, &wrapped);
    let len = u32::try_from(wrapped.len()).expect("small");
    assert_eq!(decode(&forced, len).as_deref(), Ok(wrapped.as_slice()));
    let expected = Error::TooLarge { len, max: len - 1 };
    assert_eq!(decode(&forced, len - 1), Err(expected.clone()));
    let err = decode_streaming(&forced, len - 1).expect_err("output past max_len");
    assert_eq!(as_codec_error(&err), Some(&expected));
}

#[test]
fn base64_declared_length_whose_output_passes_the_ceiling_is_rejected_before_any_work() {
    // The largest filtered length whose output fits is `MAX / 4 * 3`; one
    // more re-wraps to a padded group past `MAX_DECODED_LEN`. No token
    // follows, so a mutated guard falls through to `Corrupt` instead of
    // allocating 192 MiB.
    let filtered = MAX_DECODED_LEN / 4 * 3 + 1;
    let payload = lz_payload(Candidate::Base64.to_header_bytes(), filtered, 0, &[]);
    assert_eq!(
        decode(&payload, MAX_DECODED_LEN),
        Err(Error::TooLarge {
            len: MAX_DECODED_LEN + 4,
            max: MAX_DECODED_LEN
        })
    );
    // Past `u32::MAX` the length saturates rather than wrapping.
    let payload = lz_payload(Candidate::Base64.to_header_bytes(), u32::MAX, 0, &[]);
    assert_eq!(
        decode(&payload, MAX_DECODED_LEN),
        Err(Error::TooLarge {
            len: u32::MAX,
            max: MAX_DECODED_LEN
        })
    );
}

#[test]
fn a_base64_frame_declaring_one_length_and_coding_another_is_corrupt() {
    // Any filtered length is a valid frame, so the check that guards
    // this path is the one every candidate shares: the tokens must fill
    // the declared length exactly.
    let wrapped = filters::base64_unwrap::decode(&crate::test_support::record_text(60));
    let mut forced = forced_payload(Candidate::Base64, &wrapped);
    let field = SELECTOR_LEN;
    let declared = u32::from_le_bytes(forced[field..field + 4].try_into().unwrap());
    forced[field..field + 4].copy_from_slice(&(declared + 1).to_le_bytes());
    assert_eq!(decode(&forced, MAX_DECODED_LEN), Err(Error::Corrupt));
}

#[test]
fn le_rows_pick_the_reverse_filter_and_beat_identity() {
    let rows = crate::test_support::le_rows(2500);
    let encoded = encode(&rows);
    assert_eq!(
        Candidate::from_header_bytes([encoded[0], encoded[1]]),
        Some(Candidate::Reverse)
    );
    assert!(
        encoded.len() < SELECTOR_LEN + encode_tokens(&rows, Reach::Standard).len(),
        "reversing must beat coding the rows as they stand"
    );
    assert_decode_matches(&encoded, &rows, "picked Reverse");
}

#[test]
fn reverse_roundtrips_at_every_short_length_when_forced() {
    let rows = crate::test_support::le_rows(2);
    for len in 0..=rows.len() {
        let forced = forced_payload(Candidate::Reverse, &rows[..len]);
        assert_decode_matches(
            &forced,
            &rows[..len],
            &format!("forced Reverse, {len} bytes"),
        );
        let Extent { output_len, .. } = declared_extent(&forced).expect("a real payload");
        assert_eq!(output_len, len as u64, "{len} bytes");
    }
}

#[test]
fn reverse_output_past_max_len_is_rejected() {
    let rows = crate::test_support::le_rows(100);
    let forced = forced_payload(Candidate::Reverse, &rows);
    let len = u32::try_from(rows.len()).expect("small");
    assert_eq!(decode(&forced, len).as_deref(), Ok(rows.as_slice()));
    let expected = Error::TooLarge { len, max: len - 1 };
    assert_eq!(decode(&forced, len - 1), Err(expected.clone()));
    let err = decode_streaming(&forced, len - 1).expect_err("output past max_len");
    assert_eq!(as_codec_error(&err), Some(&expected));
}

#[test]
fn le_rows_pick_reverse_delta_and_beat_every_single_filter() {
    let rows = crate::test_support::le_rows(100);
    let encoded = encode(&rows);
    let picked = Candidate::from_header_bytes([encoded[0], encoded[1]]);
    assert!(
        matches!(picked, Some(Candidate::ReverseDelta(_))),
        "picked {picked:?}"
    );
    assert!(
        encoded.len() < SELECTOR_LEN + encode_tokens(&rows, Reach::Standard).len(),
        "reversing then differencing must beat coding the rows as they stand"
    );
    assert_decode_matches(&encoded, &rows, "picked ReverseDelta");
}

#[test]
fn reverse_delta_roundtrips_at_every_short_length_when_forced() {
    let rows = crate::test_support::le_rows(2);
    let stride = crate::test_support::nz(20);
    for len in 0..=rows.len() {
        let forced = forced_payload(Candidate::ReverseDelta(stride), &rows[..len]);
        assert_decode_matches(
            &forced,
            &rows[..len],
            &format!("forced ReverseDelta, {len} bytes"),
        );
        let Extent { output_len, .. } = declared_extent(&forced).expect("a real payload");
        assert_eq!(output_len, len as u64, "{len} bytes");
    }
}

#[test]
fn reverse_delta_is_the_delta_of_the_reversed_bytes() {
    // Pins the composition order: reverse first, then delta over the
    // reversed bytes. The other order is a different filter with the same
    // selector bytes, and a decoder that undid in the wrong order would
    // still round-trip its own output.
    let data: Vec<u8> = (0..=40u8).map(|i| i.wrapping_mul(7)).collect();
    let stride = crate::test_support::nz(3);
    let mut reversed = data.clone();
    reversed.reverse();
    assert_eq!(
        apply_filter(Candidate::ReverseDelta(stride), &data),
        filters::delta::encode(&reversed, stride)
    );
}

#[test]
fn reverse_delta_output_past_max_len_is_rejected() {
    let rows = crate::test_support::le_rows(100);
    let forced = forced_payload(Candidate::ReverseDelta(crate::test_support::nz(20)), &rows);
    let len = u32::try_from(rows.len()).expect("small");
    assert_eq!(decode(&forced, len).as_deref(), Ok(rows.as_slice()));
    let expected = Error::TooLarge { len, max: len - 1 };
    assert_eq!(decode(&forced, len - 1), Err(expected.clone()));
    let err = decode_streaming(&forced, len - 1).expect_err("output past max_len");
    assert_eq!(as_codec_error(&err), Some(&expected));
}

#[test]
fn trial_workers_never_change_the_payload() {
    // Inputs whose winner is each side of the shortlist, and short ones whose
    // trials tie in size, where the earlier candidate must win whichever
    // thread finished first. More workers than candidates is allowed.
    let inputs = [
        Vec::new(),
        b"a".to_vec(),
        b"ab".to_vec(),
        crate::test_support::repeated_sentence(),
        bcj_call_dense_data(),
        columnar_drift_data(),
        tabular_columns_data(8, 200, 3),
    ];
    for input in inputs {
        let serial = encode(&input);
        for workers in 2..=9 {
            assert_eq!(
                super::encode(&input, crate::test_support::nz(workers)),
                serial,
                "{} bytes, {workers} workers",
                input.len()
            );
        }
        assert_decode_matches(&serial, &input, "serial trials");
    }
}

/// Wrapped base64 of record text long enough that [`screen`] reads it: the
/// shortlist offers `Candidate::Base64`, which shortens the stream by a
/// quarter.
fn screened_base64_data() -> Vec<u8> {
    let wrapped = filters::base64_unwrap::decode(&crate::test_support::record_text(130_000));
    assert!(wrapped.len() >= SCREEN_MIN_LEN, "{} bytes", wrapped.len());
    wrapped
}

#[test]
fn a_screen_sample_joins_evenly_spaced_slices_from_the_first_byte_to_the_last() {
    let stream: Vec<u8> = (0..SCREEN_MIN_LEN + 12_345)
        .map(|i| u8::try_from((i ^ (i >> 8) ^ (i >> 17)) % 256).expect("below 256"))
        .collect();
    let span = stream.len() - SCREEN_SLICE_LEN;
    let starts = [0, span / 3, span / 3 * 2, span];
    assert_eq!(starts.len(), SCREEN_SLICES);
    let expected: Vec<u8> = starts
        .iter()
        .flat_map(|&start| stream[start..start + SCREEN_SLICE_LEN].iter().copied())
        .collect();
    assert_eq!(screen_sample(&stream, SCREEN_SLICE_LEN), expected);
}

#[test]
fn the_screen_samples_a_base64_stream_shorter_than_its_minimum_length() {
    // The shortest input the screen reads, a quarter of it gone to the
    // unwrap: the stream is below `SCREEN_MIN_LEN` and the sample's
    // subtraction still has its `SCREEN_SLICE_LEN`.
    let mut data = screened_base64_data();
    data.truncate(SCREEN_MIN_LEN);
    let stream = apply_filter(Candidate::Base64, &data);
    assert!(stream.len() < SCREEN_MIN_LEN, "{} bytes", stream.len());
    assert!(stream.len() >= SCREEN_SLICE_LEN, "{} bytes", stream.len());
    assert_eq!(
        screen_sample(&stream, SCREEN_SLICE_LEN).len(),
        SCREEN_SLICES * SCREEN_SLICE_LEN
    );
    let kept = screen(
        &data,
        &[Candidate::Identity, Candidate::Base64],
        NonZeroUsize::MIN,
    );
    assert_eq!(kept.len(), 1);
}

#[test]
fn the_screen_keeps_every_candidate_below_its_minimum_length_and_below_two_candidates() {
    let all = [Candidate::Identity, Candidate::Reverse, Candidate::Bcj];
    let short = vec![0u8; SCREEN_MIN_LEN - 1];
    assert_eq!(screen(&short, &all, NonZeroUsize::MIN), all);
    let long = vec![0u8; SCREEN_MIN_LEN];
    assert_eq!(
        screen(&long, &all[..1], NonZeroUsize::MIN),
        [Candidate::Identity]
    );
}

#[test]
fn screen_scores_pairs_each_candidate_with_its_score_in_list_order_at_any_workers() {
    let candidates = [
        Candidate::Bcj,
        Candidate::Identity,
        Candidate::Reverse,
        Candidate::Base64,
        Candidate::Delta(crate::test_support::nz(2)),
    ];
    let score = |candidate: Candidate| match candidate {
        Candidate::Bcj => 7,
        Candidate::Identity | Candidate::Reverse => 3,
        Candidate::Base64 => 1,
        _ => 9,
    };
    for workers in 1..=6 {
        assert_eq!(
            screen_scores(&candidates, crate::test_support::nz(workers), score),
            [(7, 0), (3, 1), (3, 2), (1, 3), (9, 4)],
            "{workers} workers"
        );
    }
}

#[test]
fn the_screen_keeps_the_first_of_candidates_that_sample_equal_at_any_workers() {
    // Zeros reversed are zeros, so both candidates sample the same body and
    // the earlier one in the list is the serial rule's winner.
    let data = vec![0u8; SCREEN_MIN_LEN];
    for workers in 1..=3 {
        let workers = crate::test_support::nz(workers);
        assert_eq!(
            screen(&data, &[Candidate::Identity, Candidate::Reverse], workers),
            [Candidate::Identity]
        );
        assert_eq!(
            screen(&data, &[Candidate::Reverse, Candidate::Identity], workers),
            [Candidate::Reverse]
        );
    }
}

#[test]
fn a_screen_score_is_the_sample_body_scaled_to_the_whole_filtered_stream() {
    // `Candidate::Base64` leaves three quarters of the bytes, so its sample
    // covers a third more of the input than the text's: the unscaled body
    // would charge it for bytes the text candidate never has to code.
    let data = screened_base64_data();
    for candidate in [Candidate::Identity, Candidate::Base64] {
        let filtered = apply_filter(candidate, &data);
        let body = encode_tokens(&screen_sample(&filtered, SCREEN_SLICE_LEN), Reach::Standard);
        let score = u64::try_from(body.len() * filtered.len()).expect("below 2^64");
        assert_eq!(screen_score(&data, candidate), score, "{candidate:?}");
    }
    let unwrapped = apply_filter(Candidate::Base64, &data).len();
    assert!(
        unwrapped < data.len() * 4 / 5,
        "{unwrapped} of {}",
        data.len()
    );
}

#[test]
fn the_screen_keeps_the_candidate_with_the_smallest_score() {
    let data = screened_base64_data();
    let candidates = [Candidate::Identity, Candidate::Base64];
    let smaller = if screen_score(&data, candidates[0]) <= screen_score(&data, candidates[1]) {
        candidates[0]
    } else {
        candidates[1]
    };
    assert_eq!(screen(&data, &candidates, NonZeroUsize::MIN), [smaller]);
}

#[test]
fn a_screened_encode_decodes_to_its_input() {
    let data = screened_base64_data();
    let encoded = encode(&data);
    let (candidate, _, _) = split_selector(&encoded).expect("a selector");
    assert_eq!(candidate, Candidate::Base64);
    assert_decode_matches(&encoded, &data, "a screened Base64 winner");
}

#[test]
fn leader_is_the_first_smallest_finished_trial() {
    let sizes = |slots: &[usize]| -> Vec<AtomicUsize> {
        slots.iter().map(|&size| AtomicUsize::new(size)).collect()
    };
    assert_eq!(leader(&sizes(&[])), None);
    assert_eq!(leader(&sizes(&[usize::MAX, usize::MAX])), None);
    assert_eq!(
        leader(&sizes(&[usize::MAX, 9, usize::MAX, 4, 4, 7])),
        Some(3)
    );
    assert_eq!(leader(&sizes(&[5, 5])), Some(0));
}

#[test]
fn every_level_writes_a_payload_decode_reads_and_declares_the_reach_it_parsed_at() {
    // A record repeated one window plus its own length back: only a wide
    // match reaches the first copy.
    let record = crate::test_support::record_text(2);
    let mut far = record.clone();
    far.resize(lz::WINDOW + record.len() + 4096, 0);
    far.extend_from_slice(&record);
    let near = crate::test_support::record_text(300);
    for (level, far_reach) in [
        (Level::Fastest, Reach::Standard),
        (Level::Fast, Reach::Wide),
        (Level::Best, Reach::Wide),
    ] {
        for (data, reach) in [(&near, Reach::Standard), (&far, far_reach)] {
            let payload = encode_level(data, NonZeroUsize::MIN, level);
            let (_, declared, _) = split_selector(&payload).expect("a selector");
            assert_eq!(declared, reach, "{level:?} on {} bytes", data.len());
            assert_decode_matches(
                &payload,
                data,
                &format!("{level:?} on {} bytes", data.len()),
            );
        }
    }
}

#[test]
fn each_level_runs_its_own_search_and_writes_its_own_payload() {
    // Not an ordering: a greedy parse can beat the priced one on input as
    // regular as this, so only that the three differ says each level
    // reached its own parse.
    let data = crate::test_support::record_text(2000);
    let sizes = [Level::Fastest, Level::Fast, Level::Best]
        .map(|level| encode_level(&data, NonZeroUsize::MIN, level).len());
    assert!(
        sizes[0] != sizes[1] && sizes[1] != sizes[2] && sizes[0] != sizes[2],
        "{sizes:?}"
    );
}

#[test]
fn fast_reaches_wide_on_input_longer_than_the_window_and_not_on_input_as_long() {
    // The boundary `search` shares: a window's worth has nothing past it to
    // reach. `Fast` pays no trial to learn whether wide wins, so past the
    // boundary its selector says wide even where the bodies tie.
    for (len, reach) in [(lz::WINDOW, Reach::Standard), (lz::WINDOW + 1, Reach::Wide)] {
        let data = vec![0u8; len];
        let payload = encode_level(&data, NonZeroUsize::MIN, Level::Fast);
        let (_, declared, _) = split_selector(&payload).expect("a selector");
        assert_eq!(declared, reach, "{len} bytes");
        assert_decode_matches(&payload, &data, "a run at the window");
    }
}

#[test]
fn byte_classes_count_every_token_the_header_declares() {
    let data = crate::test_support::record_text(200);
    let frame = crate::compress(&data);
    assert_eq!(frame[crate::METHOD_OFFSET], crate::Method::Lz as u8);
    let classes = byte_classes(&frame).expect("a valid stream");
    // The header's token count is the encoder's, so it checks the count
    // independently of the decode that produced it.
    let payload = &frame[crate::HEADER_LEN..frame.len() - crate::CHECK_LEN];
    let (candidate, _, rest) = split_selector(payload).expect("a selector");
    let coded = read_header(rest, MAX_DECODED_LEN, candidate).expect("a header");
    assert_eq!(
        classes.literals + classes.copies,
        u64::from(coded.token_count)
    );
    assert_eq!(classes.literals + classes.copied, coded.declared_len as u64);
    assert_eq!(coded.declared_len, data.len());
    assert!(classes.literals > 0 && classes.copies > 0, "{classes:?}");
    assert_eq!(classes.untokened, 0);
}

#[test]
fn byte_classes_count_a_stored_frame_whole_and_sum_a_stream() {
    let noise: Vec<u8> = crate::test_support::Xorshift32::new(7)
        .take(1024)
        .flat_map(u32::to_le_bytes)
        .collect();
    let stored = crate::compress(&noise);
    assert_eq!(stored[crate::METHOD_OFFSET], crate::Method::Stored as u8);
    let text = crate::test_support::record_text(200);
    let lz = crate::compress(&text);
    let lz_classes = byte_classes(&lz).expect("a valid stream");
    assert_eq!(
        byte_classes(&stored),
        Ok(ByteClasses {
            untokened: noise.len() as u64,
            ..ByteClasses::default()
        })
    );
    let stream = [lz.as_slice(), &stored].concat();
    assert_eq!(
        byte_classes(&stream),
        Ok(ByteClasses {
            untokened: noise.len() as u64,
            ..lz_classes
        })
    );
}

#[test]
fn count_tokens_rejects_exactly_what_decode_rejects() {
    // An Identity payload: `decode`'s filter undo cannot fail, so the two
    // differ only if `count_tokens` skipped one of `decode`'s checks. The
    // payload is mutated below the frame's check value, which would
    // otherwise reject every flip before the token loop ran.
    let payload = encode(&crate::test_support::record_text(20));
    assert_eq!(payload[0], 0, "Identity's kind byte");
    let agrees = |mutated: &[u8]| {
        let counted = count_tokens(mutated, &mut ByteClasses::default());
        assert_eq!(
            counted.err(),
            decode(mutated, MAX_DECODED_LEN).err(),
            "{mutated:?}"
        );
    };
    for len in 0..payload.len() {
        agrees(&payload[..len]);
    }
    let mut mutated = payload.clone();
    for bit in 0..payload.len() * 8 {
        mutated[bit / 8] ^= 1 << (bit % 8);
        agrees(&mutated);
        mutated[bit / 8] ^= 1 << (bit % 8);
    }
}

/// One bucket symbol through the tree at `base` of `table`, as a token
/// stream a decoder reads back: what a hostile frame names when it codes a
/// bucket the encoder never writes.
fn bucket_stream(table: &mut Decisions, base: usize, bucket: usize) -> Vec<u8> {
    let mut coder = BinaryEncoder::new();
    table.encode_tree(&mut coder, base, bucket);
    coder.finish()
}

#[test]
fn a_length_bucket_past_its_alphabet_is_corrupt_before_any_residual_read() {
    // The tree has 32 leaves and the length alphabet 17: decoding bucket 17
    // must fail at the bucket check, not later at the declared length,
    // which a frame that declares more would pass.
    for kind in [CopyKind::Match, CopyKind::Rep] {
        let mut writer = Models::new();
        let bytes = bucket_stream(length_models(&mut writer, kind).0, 0, lz::LENGTH_BUCKETS);
        let mut reader = Models::new();
        let mut tokens = BinaryDecoder::new(&bytes);
        let mut raw = BitReader::new(&[]);
        assert_eq!(
            decode_length(&mut reader, &mut tokens, &mut raw, kind),
            Err(Error::Corrupt)
        );
    }
}

#[test]
fn the_widest_length_bucket_decodes() {
    // The last bucket of the alphabet is legal: the check is `<`, not `<=`.
    let last = lz::LENGTH_BUCKETS - 1;
    let mut writer = Models::new();
    let bytes = bucket_stream(&mut writer.length_match, 0, last);
    let mut reader = Models::new();
    let mut tokens = BinaryDecoder::new(&bytes);
    let mut raw = BitReader::new(&[]);
    let length = decode_length(&mut reader, &mut tokens, &mut raw, CopyKind::Match)
        .expect("the last bucket is inside the alphabet");
    assert_eq!(lz::bucket(length), last);
}

#[test]
fn an_offset_bucket_past_the_reachs_alphabet_is_corrupt() {
    // Each reach's alphabet is its own bucket count: the first symbol past
    // it is rejected at the bucket, and the last inside it is not.
    let len = u32::try_from(lz::MIN_MATCH_LEN).expect("MIN_MATCH_LEN fits u32");
    for reach in [Reach::Standard, Reach::Wide, Reach::Far] {
        let buckets = reach.offset_buckets();
        for (bucket, legal) in [(buckets, false), (buckets - 1, true)] {
            let mut writer = Models::new();
            let bytes = bucket_stream(&mut writer.offset_len, offset_base(len), bucket);
            let mut reader = Models::new();
            let mut tokens = BinaryDecoder::new(&bytes);
            let mut raw = BitReader::new(&[]);
            let got = decode_offset(&mut reader, &mut tokens, &mut raw, len, reach);
            if legal {
                assert_eq!(got.map(lz::bucket), Ok(bucket), "{reach:?} bucket {bucket}");
            } else {
                assert_eq!(got, Err(Error::Corrupt), "{reach:?} bucket {bucket}");
            }
        }
    }
}

#[test]
fn every_rep_slot_roundtrips_through_the_unary_run() {
    // The slot is a unary run of at most two decisions: slot 0 is one, 1 and
    // 2 are two. Three matches fill the rep cache, then each slot is
    // named in turn, repeatedly, so the run's two slots adapt mid-stream.
    // All-zero data replays any distance, so only the symbol path is under
    // test.
    let distance = |d: u32| NonZeroU32::new(d).expect("test distances are nonzero");
    let mut tokens = vec![Token::Literal(0); 4];
    for d in 1..=3 {
        tokens.push(Token::Match {
            len: 4,
            distance: distance(d),
        });
    }
    let slots = [RepSlot::Third, RepSlot::Second, RepSlot::First];
    for round in 0..40 {
        tokens.push(Token::Rep {
            len: 5,
            slot: slots[round % slots.len()],
        });
    }
    let data = vec![0u8; 4 + 3 * 4 + 40 * 5];

    let mut frame = Candidate::Identity.to_header_bytes().to_vec();
    frame.extend(encode_tokens_with(&data, &tokens));

    assert_decode_matches(&frame, &data, "every rep slot, unary run");
}
