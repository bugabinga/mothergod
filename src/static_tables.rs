//! LZ under static entropy tables: the default level's back end, built for
//! ROADMAP M9 after the prototype `research/JOURNAL.md` S2-A223 measured.
//!
//! Every adaptive coder in this crate learns while it decodes, which ties
//! each decision to the one before it. Here the encoder counts a block
//! first and writes the tables down, so a literal or a sequence field
//! decodes by one lookup.
//!
//! A [`crate::Method::StaticTables`] frame carries it, written at
//! [`crate::Level::Best`] and [`crate::Level::Extreme`] (ADR-0095).
//! [`encode_payload`] and [`decode_payload`] are that frame's payload, in
//! `stream_payload`'s layout; [`encode`] and [`decode`] its coded stream
//! alone.
//!
//! # Stream layout
//!
//! A stream is a run of blocks, back to back, until the declared length is
//! reached. Integers are little-endian, `u24` in three bytes.
//!
//! ```text
//! offset  size  field
//! 0       1     kind: 0 raw, 1 to 4 coded, the value its literal lag
//! 1       3     bytes the block decodes to, u24, at least one
//! raw:
//! 4       ...   those bytes
//! coded:
//! 4       3     sequence count, u24
//! 7       3     literal stream length in bytes, u24
//! 10      3     sequence stream length in bytes, u24
//! 13      ...   literal stream, then sequence stream
//! ```
//!
//! A **sequence** is a run of literals, then a copy: a length of at least
//! `MIN_COPY_LEN` and a distance or one of the repeat slots of
//! `RepCache`, which carries across coded blocks and which a raw block
//! leaves alone. Literals after the last sequence fill the block.
//!
//! Both streams are bit fields as [`crate::coder::raw`] packs them, padded
//! to a byte.
//!
//! **Literal stream**, empty in a block with no literal: the table count
//! minus one in 4 bits; a table number for each context 0 to 255, as runs of
//! a 4-bit number and a 4-bit run length minus one; each table's code
//! lengths (`huffman`); then every literal of the block under the table
//! its context picks. A literal's context is the byte `lag` before it in
//! the stream's output, zero before the output starts.
//!
//! **Sequence stream**, empty in a block with no sequence: the shares
//! (`tans`) of the three run tables, the four offset tables, the four
//! length tables and the table of low distance bits; the four starting
//! states, `tans::STATE_BITS` bits each, in the same order; then each
//! sequence, all its raw bits first, in the order
//! run, offset, length, then the bits that move each state on, in the order
//! run, offset, length, low. A field's table is picked by what was decoded
//! just before it (`run_context`, `offset_context`, `len_context`),
//! and its state carries from one table to the next.
//!
//! A run, and a length minus `MIN_COPY_LEN`, code as `length_bucket`;
//! an offset as a slot number or a distance's `offset_bucket`, whose
//! low `LOW_BITS` bits, where it has `LOW_FROM` or more, code through
//! their own table and not raw.

mod huffman;
mod parse;
mod tans;

use crate::bittree::ALPHABET;
use crate::codec::{self, Placement, Sampling};
use crate::coder::raw::{BitWriter, BufferedReader, REFILL_BITS};
use crate::filters::select::{self, Candidate};
use crate::lz::{Distance, RepCache, RepSlot};
use crate::{Error, stream_payload, try_filled_vec};
use std::num::NonZeroUsize;

/// The most bytes one stream decodes to: the length [`crate::compress`]
/// cuts its blocks at. It bounds the decoder's memory, which holds the whole
/// output, and every distance reaches inside it.
pub const MAX_OUTPUT_LEN: u32 = stream_payload::MAX_OUTPUT_LEN;

/// The shortest copy a sequence holds.
const MIN_COPY_LEN: u32 = 2;

/// Work units after which a block closes: one a literal, [`SEQUENCE_WORK`]
/// a sequence. Enough symbols to pay for the tables, few enough that the
/// tables follow the data (`research/JOURNAL.md` S2-A223).
const BLOCK_WORK: usize = 128 * 1024;
const SEQUENCE_WORK: usize = 3;

/// Output bytes after which a block closes whatever its work.
const BLOCK_LEN: usize = 4 * 1024 * 1024;

/// The longest literal run one sequence holds; a longer one gives
/// [`RUN_CUT`] bytes at a time to blocks of their own.
const MAX_RUN: usize = 128 * 1024;
const RUN_CUT: usize = 64 * 1024;

/// The most literal tables a block writes, a 4-bit number.
const MAX_LITERAL_TABLES: usize = 16;

/// The farthest back a literal's context is read.
const MAX_LAG: usize = 4;

/// A block's kind byte when its bytes follow as they are.
const KIND_RAW: u8 = 0;

/// Bytes of a raw block before its data, and of a coded one before its
/// streams.
const RAW_HEADER_LEN: usize = 4;
const CODED_HEADER_LEN: usize = 13;

/// How many tables each field of a sequence picks from.
const RUN_TABLES: usize = 3;
const OFFSET_TABLES: usize = 4;
const LEN_TABLES: usize = 4;

/// Bits of a distance that code through a table of their own, and the
/// fewest raw bits a distance has for that.
const LOW_BITS: u32 = 4;
const LOW_FROM: u32 = 6;

/// A value split for coding: a symbol, and the raw bits that tell the values
/// sharing it apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Bucket {
    symbol: u8,
    extra: u32,
    extra_bits: u32,
}

/// Lengths under this are their own symbol.
const DIRECT_LENGTHS: u32 = 16;

/// What an offset decodes to is a slot's index up to this, the last one,
/// and a distance plus this past it.
const DISTANCE_BIAS: u32 = RepSlot::Third as u32;

/// The symbol of distance 1, the first after the slots.
const SYMBOL_DISTANCE_ONE: u8 = RepSlot::Third as u8 + 1;

/// What added to a half octave's number gives its symbol: a length's first
/// is 16's, number 8, after the [`DIRECT_LENGTHS`]; an offset's first is
/// distance 2's, number 2, after distance 1.
const LENGTH_HALF_OCTAVES: u32 = DIRECT_LENGTHS - 8;
const OFFSET_HALF_OCTAVES: u32 = SYMBOL_DISTANCE_ONE as u32 + 1 - 2;

/// `value`, at least 2, by half octaves: number `2 * floor(log2(value))`,
/// plus one in the octave's upper half, `first_symbol` added.
fn half_octave(value: u32, first_symbol: u32) -> Bucket {
    let octave = value.ilog2();
    let extra_bits = octave - 1;
    let symbol = first_symbol + 2 * octave + ((value >> extra_bits) & 1);
    Bucket {
        symbol: u8::try_from(symbol).expect("at most 2 * 31 + 1, and the first symbol"),
        extra: value & ((1 << extra_bits) - 1),
        extra_bits,
    }
}

/// The least value of half octave `number`, at least 2, and its raw bits:
/// [`half_octave`]'s inverse.
const fn half_octave_values(number: u32) -> (u32, u32) {
    let extra_bits = number / 2 - 1;
    ((2 + number % 2) << extra_bits, extra_bits)
}

/// A run, or a copy length less [`MIN_COPY_LEN`].
fn length_bucket(value: u32) -> Bucket {
    if value < DIRECT_LENGTHS {
        return Bucket {
            symbol: u8::try_from(value).expect("under 16"),
            extra: 0,
            extra_bits: 0,
        };
    }
    half_octave(value, LENGTH_HALF_OCTAVES)
}

/// [`length_bucket`]'s inverse: a symbol's least value and its raw bits.
const fn length_values(symbol: u32) -> (u32, u32) {
    if symbol < DIRECT_LENGTHS {
        (symbol, 0)
    } else {
        half_octave_values(symbol - LENGTH_HALF_OCTAVES)
    }
}

/// A distance no slot holds.
fn offset_bucket(distance: Distance) -> Bucket {
    if distance == Distance::MIN {
        return Bucket {
            symbol: SYMBOL_DISTANCE_ONE,
            extra: 0,
            extra_bits: 0,
        };
    }
    half_octave(distance.get(), OFFSET_HALF_OCTAVES)
}

/// The least number an offset symbol decodes to, and its raw bits: a slot
/// as itself, a distance plus [`DISTANCE_BIAS`].
const fn offset_values(symbol: u32) -> (u32, u32) {
    if symbol <= SYMBOL_DISTANCE_ONE as u32 {
        (symbol, 0)
    } else {
        let (distance, extra_bits) = half_octave_values(symbol - OFFSET_HALF_OCTAVES);
        (distance + DISTANCE_BIAS, extra_bits)
    }
}

/// The last symbol of either alphabet, the widest in raw bits.
const LAST_SYMBOL: u32 = 49;

const _: () = assert!(
    LAST_SYMBOL as usize + 1 == tans::SYMBOLS,
    "the tables hold exactly the two alphabets"
);
const _: () = assert!(
    2 * length_values(LAST_SYMBOL).1 + offset_values(LAST_SYMBOL).1 - LOW_BITS <= REFILL_BITS,
    "one refill covers a sequence's raw bits"
);
const _: () = assert!(
    4 * tans::STATE_BITS <= REFILL_BITS,
    "one refill covers the bits that move the four states"
);
const _: () = assert!(
    LITERALS_PER_REFILL * huffman::MAX_CODE_BITS as usize <= REFILL_BITS as usize,
    "one refill covers a chunk of literals"
);

const _: () = assert!(
    tans::Entry::ABSENT.base > MAX_OUTPUT_LEN + DISTANCE_BIAS,
    "a value from a table no symbol uses is past every length and distance"
);

/// The run table: by the copy length before it, zero at a block's start.
#[inline]
fn run_context(previous_len: u32) -> usize {
    match previous_len {
        0..6 => 0,
        6..16 => 1,
        _ => 2,
    }
}

/// The offset table: by whether the run before it is empty, and whether the
/// offset before that was a slot.
#[inline]
fn offset_context(run: u32, previous_was_slot: bool) -> usize {
    usize::from(run == 0) + 2 * usize::from(previous_was_slot)
}

/// The length table: by whether the offset before it was a slot, and how
/// far it reaches if not.
#[inline]
fn len_context(was_slot: bool, distance: u32) -> usize {
    if was_slot {
        0
    } else if distance < 1 << 8 {
        1
    } else if distance < 1 << 14 {
        2
    } else {
        3
    }
}

/// A run of literals, then a copy of `len` bytes from `distance` back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Sequence {
    literals: usize,
    len: u32,
    distance: Distance,
}

/// The [`crate::Method::StaticTables`] payload for `data`: every filter
/// `screen` keeps of those [`select::pick`] shortlists, applied and coded
/// by [`encode`], the shortest stream kept and a tie to the earlier
/// candidate. Up to `workers` threads run at once, over the filters where
/// several are kept and inside the one parse where one is; the payload is
/// the same for any `workers`.
///
/// # Panics
///
/// As [`encode`].
#[must_use]
pub fn encode_payload(data: &[u8], workers: NonZeroUsize) -> Vec<u8> {
    let candidates = screen(data, &select::pick(data), workers);
    stream_payload::encode(data, &candidates, workers, encode)
}

/// The bytes a [`crate::Method::StaticTables`] `payload` decodes to: its
/// stream through [`decode`], in the layout and under the checks of
/// `stream_payload`.
///
/// # Errors
///
/// - [`Error::Truncated`] if `payload` is shorter than its header or than
///   the stream it declares.
/// - [`Error::TooLarge`] if the output exceeds `max_len` capped at
///   [`MAX_OUTPUT_LEN`], checked before any allocation.
/// - [`Error::Corrupt`] if the selector names no [`Candidate`] or bytes
///   follow the stream.
/// - Whatever [`decode`] returns, [`Error::OutOfMemory`] for the undo buffer
///   too.
///
/// # Panics
///
/// Never, on any `payload`.
pub fn decode_payload(payload: &[u8], max_len: u32) -> Result<Vec<u8>, Error> {
    stream_payload::decode(payload, max_len, decode)
}

/// Encodes `data` to the stream [`decode`] reads, under a parse priced by
/// this format's own tables (`parse`). An empty `data` is an empty stream.
/// Up to `workers` threads parse at once, which moves no byte.
///
/// # Panics
///
/// Panics if `data` is longer than [`MAX_OUTPUT_LEN`], a caller's bug.
#[must_use]
pub fn encode(data: &[u8], workers: NonZeroUsize) -> Vec<u8> {
    assert!(
        data.len() <= MAX_OUTPUT_LEN as usize,
        "a stream holds at most MAX_OUTPUT_LEN bytes"
    );
    encode_sequences(data, parse::parse(data, workers))
}

/// Input shorter than this skips [`screen`]: two samples, under which
/// scoring every candidate costs a good part of coding it.
const SCREEN_MIN_LEN: usize = 64 * 1024;

/// What [`screen`] samples of each filtered stream of `len` bytes of input:
/// the middle 4 KiB of every 64, from 32 KiB to 256 in all.
///
/// A filter that moves bytes (`Candidate::Transpose`) moves the input's parts
/// to other slices, so a sample that reads too few parts, or its two ends
/// always, scores two filters on different parts of the input and can keep
/// the far worse one (`research/JOURNAL.md` S2-A231).
fn sampling(len: usize) -> Sampling {
    Sampling {
        slices: (len / (64 * 1024)).clamp(8, 64),
        slice_len: 4 * 1024,
        placement: Placement::Middles,
    }
}

/// The filters of `candidates` worth a whole [`encode`]: all of them on input
/// shorter than `SCREEN_MIN_LEN`, else the one whose sample codes smallest,
/// scaled to its whole stream, the first of equals. Up to `workers` candidates are scored at
/// once, which moves no choice.
///
/// One is kept and no near-tie, unlike `cm_path`'s screen: the filters a
/// sample cannot tell apart are mostly [`Candidate::Identity`] and
/// [`Candidate::Reverse`], and whole codings of both buy little
/// (`research/JOURNAL.md` S2-A227).
fn screen(data: &[u8], candidates: &[Candidate], workers: NonZeroUsize) -> Vec<Candidate> {
    if data.len() < SCREEN_MIN_LEN || candidates.len() < 2 {
        return candidates.to_vec();
    }
    vec![codec::smallest_score(candidates, workers, |candidate| {
        screen_score(data, candidate)
    })]
}

/// `candidate`'s [`screen`] score on `data`: its sample's stream under a
/// parse of one pass.
fn screen_score(data: &[u8], candidate: Candidate) -> u64 {
    codec::sample_score(data, candidate, sampling(data.len()), |sample| {
        encode_sequences(sample, parse::parse_once(sample))
    })
}

/// Cuts `sequences`, and the literals of `data` past them, into blocks.
fn encode_sequences(data: &[u8], sequences: impl IntoIterator<Item = Sequence>) -> Vec<u8> {
    let mut stream = StreamEncoder {
        data,
        at: 0,
        reps: RepCache::initial(),
        out: Vec::new(),
    };
    let mut block = Vec::new();
    let (mut work, mut len) = (0, 0);
    for mut sequence in sequences {
        while sequence.literals > MAX_RUN {
            stream.block(&block, RUN_CUT);
            block.clear();
            (work, len) = (0, 0);
            sequence.literals -= RUN_CUT;
        }
        block.push(sequence);
        work += sequence.literals + SEQUENCE_WORK;
        len += sequence.literals + sequence.len as usize;
        if work >= BLOCK_WORK || len >= BLOCK_LEN {
            stream.block(&block, 0);
            block.clear();
            (work, len) = (0, 0);
        }
    }
    while stream.at < data.len() {
        let trailing = data.len() - stream.at - len;
        stream.block(&block, trailing.min(MAX_RUN));
        block.clear();
        len = 0;
    }
    stream.out
}

/// The symbols, raw bits and tables of one sequence.
struct CodedSequence {
    run: Bucket,
    run_table: usize,
    offset: Bucket,
    offset_table: usize,
    len: Bucket,
    len_table: usize,
    /// The low distance bits, where the offset codes them by table.
    low: Option<u8>,
}

/// What a stream's blocks share on the encode side.
struct StreamEncoder<'a> {
    data: &'a [u8],
    /// Bytes of `data` already in a block.
    at: usize,
    /// The repeat slots as the decoder will hold them.
    reps: RepCache,
    out: Vec<u8>,
}

impl StreamEncoder<'_> {
    /// Writes the next block: `sequences`, then `trailing` literals.
    fn block(&mut self, sequences: &[Sequence], trailing: usize) {
        let start = self.at;
        let literals = literal_positions(start, sequences, trailing);
        self.at = start + covered(sequences) + trailing;

        let (coded, reps) = code_sequences(sequences, self.reps);
        let (lag, literal_stream) = encode_literals(self.data, &literals);
        let sequence_stream = encode_coded(&coded);
        let raw = &self.data[start..self.at];
        let coded_len = CODED_HEADER_LEN + literal_stream.len() + sequence_stream.len();
        if coded_len >= RAW_HEADER_LEN + raw.len() {
            self.out.push(KIND_RAW);
            self.put_u24(raw.len());
            self.out.extend_from_slice(raw);
            // The decoder never sees these sequences, so neither do the
            // slots.
            return;
        }
        self.reps = reps;
        self.out.push(u8::try_from(lag).expect("at most MAX_LAG"));
        self.put_u24(raw.len());
        self.put_u24(sequences.len());
        self.put_u24(literal_stream.len());
        self.put_u24(sequence_stream.len());
        self.out.extend_from_slice(&literal_stream);
        self.out.extend_from_slice(&sequence_stream);
    }

    /// A length in a block header. A block holds under [`BLOCK_LEN`] bytes
    /// and one sequence, so each fits.
    fn put_u24(&mut self, value: usize) {
        let bytes = u32::try_from(value)
            .expect("a block is under 2^24 bytes")
            .to_le_bytes();
        assert_eq!(bytes[3], 0, "a block is under 2^24 bytes");
        self.out.extend_from_slice(&bytes[..3]);
    }
}

/// Bytes `sequences` write.
fn covered(sequences: &[Sequence]) -> usize {
    sequences
        .iter()
        .map(|sequence| sequence.literals + sequence.len as usize)
        .sum()
}

/// Where the literals of `sequences` and the `trailing` ones after them lie,
/// the first sequence starting at `at`.
fn literal_positions(mut at: usize, sequences: &[Sequence], trailing: usize) -> Vec<usize> {
    let mut positions = Vec::new();
    for sequence in sequences {
        positions.extend(at..at + sequence.literals);
        at += sequence.literals + sequence.len as usize;
    }
    positions.extend(at..at + trailing);
    positions
}

/// A distance no slot holds, as its offset symbol and raw bits, and its low
/// bits where they code by table.
fn split_distance(distance: Distance) -> (Bucket, Option<u8>) {
    let mut offset = offset_bucket(distance);
    if offset.extra_bits < LOW_FROM {
        return (offset, None);
    }
    let low = offset.extra & ((1 << LOW_BITS) - 1);
    offset.extra >>= LOW_BITS;
    offset.extra_bits -= LOW_BITS;
    (offset, Some(u8::try_from(low).expect("LOW_BITS bits")))
}

/// `sequences` as symbols, and the slots after them, given the slots before.
fn code_sequences(sequences: &[Sequence], mut reps: RepCache) -> (Vec<CodedSequence>, RepCache) {
    let (mut previous_len, mut previous_was_slot) = (0, false);
    let coded = sequences
        .iter()
        .map(|sequence| {
            let run = u32::try_from(sequence.literals).expect("at most MAX_RUN");
            let slot = RepSlot::ALL
                .into_iter()
                .find(|&slot| reps.get(slot) == sequence.distance);
            let (offset, low) = if let Some(slot) = slot {
                reps.promote(slot);
                let bucket = Bucket {
                    symbol: u8::try_from(slot.index()).expect("under REP_SLOTS"),
                    extra: 0,
                    extra_bits: 0,
                };
                (bucket, None)
            } else {
                reps.push_front(sequence.distance);
                split_distance(sequence.distance)
            };
            let coded = CodedSequence {
                run: length_bucket(run),
                run_table: run_context(previous_len),
                offset,
                offset_table: offset_context(run, previous_was_slot),
                len: length_bucket(sequence.len - MIN_COPY_LEN),
                len_table: len_context(slot.is_some(), sequence.distance.get()),
                low,
            };
            (previous_len, previous_was_slot) = (sequence.len, slot.is_some());
            coded
        })
        .collect();
    (coded, reps)
}

/// How often each symbol occurs in each table of a sequence stream.
struct SequenceCounts {
    runs: [tans::Counts; RUN_TABLES],
    offsets: [tans::Counts; OFFSET_TABLES],
    lens: [tans::Counts; LEN_TABLES],
    lows: tans::Counts,
}

impl SequenceCounts {
    fn new(coded: &[CodedSequence]) -> Self {
        const NONE: tans::Counts = [0; tans::SYMBOLS];
        let mut counts = Self {
            runs: [NONE; RUN_TABLES],
            offsets: [NONE; OFFSET_TABLES],
            lens: [NONE; LEN_TABLES],
            lows: NONE,
        };
        for sequence in coded {
            counts.runs[sequence.run_table][usize::from(sequence.run.symbol)] += 1;
            counts.offsets[sequence.offset_table][usize::from(sequence.offset.symbol)] += 1;
            counts.lens[sequence.len_table][usize::from(sequence.len.symbol)] += 1;
            if let Some(low) = sequence.low {
                counts.lows[usize::from(low)] += 1;
            }
        }
        counts
    }
}

/// The sequence stream of `coded`.
fn encode_coded(coded: &[CodedSequence]) -> Vec<u8> {
    let mut out = BitWriter::new();
    if coded.is_empty() {
        return out.finish();
    }
    let counts = SequenceCounts::new(coded);
    let mut encoder = |counts: &tans::Counts| {
        let shares = tans::shares(counts);
        tans::write_shares(&mut out, &shares);
        tans::Encoder::new(&shares)
    };
    let runs = counts.runs.each_ref().map(&mut encoder);
    let offsets = counts.offsets.each_ref().map(&mut encoder);
    let lens = counts.lens.each_ref().map(&mut encoder);
    let lows = encoder(&counts.lows);

    // Last sequence first, each one's fields in reverse of their reading
    // order, so the list read backwards is the stream.
    let mut fields: Vec<(u32, u32)> = Vec::with_capacity(coded.len() * 7 + 4);
    let (mut run, mut offset, mut len, mut low) = (0, 0, 0, 0);
    for sequence in coded.iter().rev() {
        if let Some(symbol) = sequence.low {
            fields.push(lows.step(&mut low, symbol));
        }
        fields.push(lens[sequence.len_table].step(&mut len, sequence.len.symbol));
        fields.push(offsets[sequence.offset_table].step(&mut offset, sequence.offset.symbol));
        fields.push(runs[sequence.run_table].step(&mut run, sequence.run.symbol));
        for bucket in [sequence.len, sequence.offset, sequence.run] {
            fields.push((bucket.extra, bucket.extra_bits));
        }
    }
    for state in [low, len, offset, run] {
        fields.push((
            u32::try_from(state).expect("under STATES"),
            tans::STATE_BITS,
        ));
    }
    for &(value, bits) in fields.iter().rev() {
        out.write(value, bits);
    }
    out.finish()
}

/// The context of the byte of `data` at `at`.
fn literal_context(data: &[u8], at: usize, lag: usize) -> usize {
    at.checked_sub(lag).map_or(0, |at| usize::from(data[at]))
}

/// The literal stream of the bytes of `data` at `positions` under the lag
/// that makes it shortest, and that lag.
fn encode_literals(data: &[u8], positions: &[usize]) -> (usize, Vec<u8>) {
    let Some(tables) = LiteralTables::shortest(data, positions) else {
        return (1, Vec::new());
    };
    let lag = tables.lag;
    let mut out = tables.header;
    let codes: Vec<_> = tables.lengths.iter().map(huffman::codes).collect();
    for &at in positions {
        let table = tables.of_context[literal_context(data, at, lag)];
        let code = codes[usize::from(table)][usize::from(data[at])];
        out.write(code.bits, code.len);
    }
    debug_assert_eq!(out.bit_len(), tables.stream_bits);
    (lag, out.finish())
}

/// The literal tables of a block under one lag.
struct LiteralTables {
    lag: usize,
    of_context: [u8; ALPHABET],
    lengths: Vec<huffman::Lengths>,
    /// The stream up to its first literal.
    header: BitWriter,
    /// Bits of the whole stream.
    stream_bits: u64,
}

impl LiteralTables {
    /// The tables under the lag that makes the stream shortest; none where
    /// there is no literal to count.
    fn shortest(data: &[u8], positions: &[usize]) -> Option<Self> {
        if positions.is_empty() {
            return None;
        }
        (1..=MAX_LAG)
            .map(|lag| Self::new(data, positions, lag))
            .min_by_key(|tables| tables.stream_bits)
    }

    fn new(data: &[u8], positions: &[usize], lag: usize) -> Self {
        let mut counts = vec![[0; ALPHABET]; ALPHABET];
        for &at in positions {
            counts[literal_context(data, at, lag)][usize::from(data[at])] += 1;
        }
        let (groups, of_context) = group(&counts);
        let mut header = BitWriter::new();
        let mut nibble = |value: usize| {
            header.write(u32::try_from(value).expect("under 16"), 4);
        };
        nibble(groups.len() - 1);
        for same in of_context.chunk_by(|a, b| a == b) {
            for run in same.chunks(16) {
                nibble(usize::from(run[0]));
                nibble(run.len() - 1);
            }
        }
        let lengths: Vec<_> = groups.iter().map(huffman::code_lengths).collect();
        let mut body_bits = 0;
        for (counts, lengths) in groups.iter().zip(&lengths) {
            huffman::write_lengths(&mut header, lengths);
            body_bits += huffman::coded_bits(counts, lengths);
        }
        Self {
            lag,
            of_context,
            lengths,
            stream_bits: header.bit_len() + body_bits,
            header,
        }
    }
}

/// Estimated bits of a code table on the wire: a fixed part, and a part for
/// each byte it holds.
const TABLE_BITS: f64 = 20.0;
const TABLE_BYTE_BITS: f64 = 4.0;

/// Tables [`group`] may hold before it must merge the next context into one.
const OPEN_GROUPS: usize = 32;

/// Estimates what literal tables cost. `count` occurrences among `total`
/// take `count * log2(total / count)` bits, so a table takes
/// `weight(total)` less the sum of its bytes' `weight(count)`, and moving a
/// few counts moves only their terms.
struct TableCosts {
    /// `n * log2(n)` for the counts met most.
    weights: Vec<f64>,
}

impl TableCosts {
    /// Counts held in `weights`.
    const HELD: u32 = 1 << 12;

    fn new() -> Self {
        Self {
            weights: (0..Self::HELD).map(Self::compute).collect(),
        }
    }

    fn compute(count: u32) -> f64 {
        if count == 0 {
            return 0.0;
        }
        let count = f64::from(count);
        -count * crate::surprisal(count)
    }

    fn weight(&self, count: u32) -> f64 {
        match self.weights.get(count as usize) {
            Some(&weight) => weight,
            None => Self::compute(count),
        }
    }

    /// A table of `context` alone.
    fn alone(&self, context: &ContextCounts) -> f64 {
        let bytes: f64 = context
            .bytes
            .iter()
            .map(|&(_, count)| TABLE_BYTE_BITS - self.weight(count))
            .sum();
        TABLE_BITS + self.weight(context.total) + bytes
    }

    /// What `group`'s table grows by when `context` joins it.
    fn joining(&self, group: &Group, context: &ContextCounts) -> f64 {
        let bytes: f64 = context
            .bytes
            .iter()
            .map(|&(byte, count)| {
                let held = group.counts[byte];
                let new = if held == 0 { TABLE_BYTE_BITS } else { 0.0 };
                new + self.weight(held) - self.weight(held + count)
            })
            .sum();
        self.weight(group.total + context.total) - self.weight(group.total) + bytes
    }

    /// What one table for `a` and `b` costs over one each.
    fn merging(&self, a: &Group, b: &Group) -> f64 {
        let bytes: f64 = a
            .counts
            .iter()
            .zip(&b.counts)
            .filter(|&(&a, &b)| a > 0 && b > 0)
            .map(|(&a, &b)| self.weight(a) + self.weight(b) - self.weight(a + b) - TABLE_BYTE_BITS)
            .sum();
        self.weight(a.total + b.total) - self.weight(a.total) - self.weight(b.total) + bytes
            - TABLE_BITS
    }
}

/// How often each byte follows one context, the bytes that do alone.
struct ContextCounts {
    context: usize,
    bytes: Vec<(usize, u32)>,
    total: u32,
}

/// Contexts that share a table, as their counts together.
struct Group {
    counts: huffman::Counts,
    total: u32,
}

impl Group {
    fn add(&mut self, bytes: impl IntoIterator<Item = (usize, u32)>) {
        for (byte, count) in bytes {
            self.counts[byte] += count;
            self.total += count;
        }
    }
}

/// Groups the contexts of `counts` that share a table: each group's counts,
/// at most [`MAX_LITERAL_TABLES`] of them, and each context's group. Every
/// context, most frequent first, joins the group it costs least in or opens
/// one; then the pair whose merge saves most merges, while one saves or too
/// many are left. A context that never occurs is in group 0. Some context
/// must occur.
fn group(counts: &[huffman::Counts]) -> (Vec<huffman::Counts>, [u8; ALPHABET]) {
    let costs = TableCosts::new();
    let mut contexts: Vec<ContextCounts> = counts
        .iter()
        .enumerate()
        .map(|(context, counts)| {
            let bytes: Vec<_> = counts
                .iter()
                .copied()
                .enumerate()
                .filter(|&(_, count)| count > 0)
                .collect();
            let total = bytes.iter().map(|&(_, count)| count).sum();
            ContextCounts {
                context,
                bytes,
                total,
            }
        })
        .filter(|context| context.total > 0)
        .collect();
    contexts.sort_by_key(|context| std::cmp::Reverse(context.total));
    let mut groups: Vec<Group> = Vec::new();
    let mut of_context = [0usize; ALPHABET];
    for context in &contexts {
        let best = groups
            .iter()
            .map(|group| costs.joining(group, context))
            .enumerate()
            .min_by(|(_, a), (_, b)| a.total_cmp(b));
        let joined = match best {
            Some((group, added)) if added < costs.alone(context) || groups.len() >= OPEN_GROUPS => {
                group
            }
            _ => {
                groups.push(Group {
                    counts: [0; ALPHABET],
                    total: 0,
                });
                groups.len() - 1
            }
        };
        groups[joined].add(context.bytes.iter().copied());
        of_context[context.context] = joined;
    }
    // `growth[b][a]`, `a < b`: what merging the two would add. Groups keep
    // their numbers until the end, so a merge makes one group's costs stale.
    let mut growth: Vec<Vec<f64>> = groups
        .iter()
        .enumerate()
        .map(|(b, group)| {
            let before = groups[..b].iter();
            before.map(|other| costs.merging(other, group)).collect()
        })
        .collect();
    let mut live: Vec<usize> = (0..groups.len()).collect();
    loop {
        let pairs = live
            .iter()
            .enumerate()
            .flat_map(|(end, &b)| live[..end].iter().map(move |&a| (a, b)));
        let Some((a, b)) = pairs.min_by(|&(a, b), &(c, d)| growth[b][a].total_cmp(&growth[d][c]))
        else {
            break;
        };
        if growth[b][a] >= 0.0 && live.len() <= MAX_LITERAL_TABLES {
            break;
        }
        live.retain(|&group| group != b);
        let counts = groups[b].counts;
        groups[a].add(counts.into_iter().enumerate());
        for group in &mut of_context {
            if *group == b {
                *group = a;
            }
        }
        for &other in live.iter().filter(|&&other| other != a) {
            let (low, high) = (a.min(other), a.max(other));
            growth[high][low] = costs.merging(&groups[low], &groups[high]);
        }
    }
    // A group merges into a lower one, so group 0 is live.
    let number = |group| live.iter().position(|&kept| kept == group);
    (
        live.iter().map(|&group| groups[group].counts).collect(),
        of_context.map(|group| {
            let number = number(group).expect("a context is in a live group");
            u8::try_from(number).expect("under MAX_LITERAL_TABLES")
        }),
    )
}

/// Decodes `stream`, which [`encode`] made of `len` bytes, back to them.
///
/// `len` is the caller's declared length, checked before any allocation
/// against `max_len` capped at [`MAX_OUTPUT_LEN`], which bounds the output
/// buffer. The tables are of constant size. Work is bounded by `stream` and
/// `len`: a block writes at least one byte of output and a sequence at least
/// `MIN_COPY_LEN`, and a table is filled only from a block's own bytes.
///
/// # Errors
///
/// [`Error::TooLarge`] when `len` exceeds the capped `max_len`;
/// [`Error::OutOfMemory`] when the allocator refuses the output or a table;
/// [`Error::Truncated`] when `stream` ends inside a block or before `len`
/// bytes; [`Error::Corrupt`] when a block's fields contradict each other, its
/// streams or the declared length, a copy reaches before the output's start,
/// or bytes follow the last block.
///
/// # Panics
///
/// Never, on any `stream`.
pub fn decode(stream: &[u8], len: u32, max_len: u32) -> Result<Vec<u8>, Error> {
    Error::ensure_within(u64::from(len), max_len.min(MAX_OUTPUT_LEN))?;
    let mut output = try_filled_vec(len as usize, 0)?;
    let mut tables = Tables::try_new()?;
    let mut reps = RepCache::initial();
    let mut at = 0;
    let mut rest = stream;
    while at < output.len() {
        let (block, after) = Block::split(rest)?;
        rest = after;
        let end = at + block.len();
        if block.len() == 0 || end > output.len() {
            return Err(Error::Corrupt);
        }
        match block {
            Block::Raw(bytes) => output[at..end].copy_from_slice(bytes),
            Block::Coded { lag, coded, .. } => {
                let decode = match lag {
                    1 => decode_coded::<1>,
                    2 => decode_coded::<2>,
                    3 => decode_coded::<3>,
                    MAX_LAG => decode_coded::<MAX_LAG>,
                    _ => return Err(Error::Corrupt),
                };
                decode(&coded, &mut tables, &mut reps, &mut output, at, end)?;
            }
        }
        at = end;
    }
    if rest.is_empty() {
        Ok(output)
    } else {
        Err(Error::Corrupt)
    }
}

/// One block of a stream, split from the bytes after it.
enum Block<'a> {
    Raw(&'a [u8]),
    Coded {
        lag: usize,
        len: usize,
        coded: Coded<'a>,
    },
}

/// What a coded block's header names.
struct Coded<'a> {
    sequences: usize,
    literal_stream: &'a [u8],
    sequence_stream: &'a [u8],
}

impl<'a> Block<'a> {
    /// The block `bytes` starts with, and the bytes after it. Lengths are
    /// compared with the bytes present and never used as a size.
    fn split(bytes: &'a [u8]) -> Result<(Self, &'a [u8]), Error> {
        let (&kind, mut rest) = bytes.split_first().ok_or(Error::Truncated)?;
        let len = split_u24(&mut rest)?;
        if kind == KIND_RAW {
            let (data, rest) = rest.split_at_checked(len).ok_or(Error::Truncated)?;
            return Ok((Self::Raw(data), rest));
        }
        let sequences = split_u24(&mut rest)?;
        let literal_len = split_u24(&mut rest)?;
        let sequence_len = split_u24(&mut rest)?;
        let (literal_stream, rest) = rest.split_at_checked(literal_len).ok_or(Error::Truncated)?;
        let (sequence_stream, rest) = rest
            .split_at_checked(sequence_len)
            .ok_or(Error::Truncated)?;
        let coded = Coded {
            sequences,
            literal_stream,
            sequence_stream,
        };
        let lag = usize::from(kind);
        Ok((Self::Coded { lag, len, coded }, rest))
    }

    /// Bytes the block declares it decodes to.
    fn len(&self) -> usize {
        match *self {
            Self::Raw(data) => data.len(),
            Self::Coded { len, .. } => len,
        }
    }
}

/// Takes a `u24` off the front of `bytes`.
fn split_u24(bytes: &mut &[u8]) -> Result<usize, Error> {
    let (&[a, b, c], rest) = bytes.split_first_chunk::<3>().ok_or(Error::Truncated)?;
    *bytes = rest;
    Ok(u32::from_le_bytes([a, b, c, 0]) as usize)
}

/// Entries of all of a block's literal tables, back to back.
const LITERAL_ENTRIES: usize = MAX_LITERAL_TABLES * huffman::TABLE_LEN;

/// Literals decoded per refill.
const LITERALS_PER_REFILL: usize = 5;

/// Every table a decoder holds, allocated once a stream and refilled by
/// each coded block.
struct Tables {
    literals: Box<[huffman::Entry; LITERAL_ENTRIES]>,
    /// Each context's first entry in `literals`.
    of_context: [u16; ALPHABET],
    runs: Box<[tans::Table; RUN_TABLES]>,
    offsets: Box<[tans::Table; OFFSET_TABLES]>,
    lens: Box<[tans::Table; LEN_TABLES]>,
    lows: Box<[tans::Table; 1]>,
}

/// `N` copies of `value` on the heap, or `Err` where `Box::new` would abort.
fn try_boxed_array<T: Copy, const N: usize>(value: T) -> Result<Box<[T; N]>, Error> {
    let boxed: Box<[T]> = try_filled_vec(N, value)?.into_boxed_slice();
    Ok(boxed
        .try_into()
        .unwrap_or_else(|_| unreachable!("the vector holds N values")))
}

impl Tables {
    fn try_new() -> Result<Self, Error> {
        const ABSENT: tans::Table = [tans::Entry::ABSENT; tans::STATES];
        Ok(Self {
            literals: try_boxed_array(0)?,
            of_context: [0; ALPHABET],
            runs: try_boxed_array(ABSENT)?,
            offsets: try_boxed_array(ABSENT)?,
            lens: try_boxed_array(ABSENT)?,
            lows: try_boxed_array(ABSENT)?,
        })
    }

    /// Reads a literal stream's tables off its front.
    fn read_literals(&mut self, bits: &mut BufferedReader<'_>) -> Result<(), Error> {
        bits.refill();
        let tables = bits.take(4) + 1;
        let mut context = 0;
        while context < ALPHABET {
            bits.refill();
            let table = bits.take(4);
            let run = bits.take(4) + 1;
            if table >= tables {
                return Err(Error::Corrupt);
            }
            let first = u16::try_from(table * huffman::TABLE_LEN).map_err(|_| Error::Corrupt)?;
            self.of_context
                .get_mut(context..context + run)
                .ok_or(Error::Corrupt)?
                .fill(first);
            context += run;
        }
        for table in &mut self.literals.as_chunks_mut().0[..tables] {
            huffman::fill_table(&huffman::read_lengths(bits)?, table)?;
        }
        Ok(())
    }

    /// Makes every literal spend bits, for a block whose literal stream is
    /// empty: one that reads a literal anyway then fails the check that the
    /// stream is read exactly to its end.
    fn forbid_literals(&mut self) {
        const SPENDING: huffman::Entry = 1 << 8;
        self.of_context.fill(0);
        self.literals[..huffman::TABLE_LEN].fill(SPENDING);
    }

    /// Reads a sequence stream's tables off its front.
    fn read_sequences(&mut self, bits: &mut BufferedReader<'_>) -> Result<(), Error> {
        let lengths = |symbol| narrow(length_values(u32::from(symbol)));
        let offsets = |symbol| narrow(offset_values(u32::from(symbol)));
        for table in &mut *self.runs {
            tans::fill_table(&tans::read_shares(bits, tans::SYMBOLS)?, lengths, table);
        }
        for table in &mut *self.offsets {
            tans::fill_table(&tans::read_shares(bits, tans::SYMBOLS)?, offsets, table);
        }
        for table in &mut *self.lens {
            tans::fill_table(&tans::read_shares(bits, tans::SYMBOLS)?, lengths, table);
        }
        let shares = tans::read_shares(bits, 1 << LOW_BITS)?;
        tans::fill_table(&shares, |symbol| (u32::from(symbol), 0), &mut self.lows[0]);
        Ok(())
    }
}

/// A symbol's values with the bit count as a table entry holds it.
fn narrow((base, extra_bits): (u32, u32)) -> (u32, u8) {
    (base, u8::try_from(extra_bits).expect("at most 30"))
}

/// Decodes one coded block into `output[at..end]`, its literals' contexts
/// `LAG` bytes back.
fn decode_coded<const LAG: usize>(
    block: &Coded<'_>,
    tables: &mut Tables,
    reps: &mut RepCache,
    output: &mut [u8],
    mut at: usize,
    end: usize,
) -> Result<(), Error> {
    let mut literals = BufferedReader::new(block.literal_stream);
    if block.literal_stream.is_empty() {
        tables.forbid_literals();
    } else {
        tables.read_literals(&mut literals)?;
    }
    let mut bits = BufferedReader::new(block.sequence_stream);
    let (mut run_state, mut offset_state, mut len_state, mut low_state) = (0, 0, 0, 0);
    if block.sequences > 0 {
        tables.read_sequences(&mut bits)?;
        bits.refill();
        run_state = bits.take(tans::STATE_BITS);
        offset_state = bits.take(tans::STATE_BITS);
        len_state = bits.take(tans::STATE_BITS);
        low_state = bits.take(tans::STATE_BITS);
    }
    let tables = &*tables;
    let (mut previous_len, mut previous_was_slot) = (0, false);
    for _ in 0..block.sequences {
        // A table no symbol uses gives a value past every bound checked
        // here (`tans::Entry::ABSENT`); no sum of four values overflows.
        bits.refill();
        let entry = tables.runs[run_context(previous_len)][run_state % tans::STATES];
        let run = entry.base + take_u32(&mut bits, u32::from(entry.extra_bits));
        let offset_entry =
            tables.offsets[offset_context(run, previous_was_slot)][offset_state % tans::STATES];
        let low_entry = tables.lows[0][low_state % tans::STATES];
        let offset_bits = u32::from(offset_entry.extra_bits);
        let has_low = offset_bits >= LOW_FROM;
        let offset = offset_entry.base
            + if has_low {
                (take_u32(&mut bits, offset_bits - LOW_BITS) << LOW_BITS) + low_entry.base
            } else {
                take_u32(&mut bits, offset_bits)
            };
        let is_slot = offset <= DISTANCE_BIAS;
        let distance = if is_slot {
            let slot = RepSlot::from_index(offset as usize);
            let distance = reps.get(slot);
            reps.promote(slot);
            distance
        } else {
            let distance = Distance::new(offset - DISTANCE_BIAS).ok_or(Error::Corrupt)?;
            reps.push_front(distance);
            distance
        };
        let len_entry = tables.lens[len_context(is_slot, distance.get())][len_state % tans::STATES];
        let len =
            len_entry.base + take_u32(&mut bits, u32::from(len_entry.extra_bits)) + MIN_COPY_LEN;

        bits.refill();
        run_state = entry.advance(&mut bits);
        offset_state = offset_entry.advance(&mut bits);
        len_state = len_entry.advance(&mut bits);
        if has_low {
            low_state = low_entry.advance(&mut bits);
        }

        let (run, copied) = (run as usize, len as usize);
        if run + copied > end - at {
            return Err(Error::Corrupt);
        }
        decode_literals::<LAG>(&mut literals, tables, output, at, run);
        at += run;
        copy_sequence(output, at, distance, copied)?;
        at += copied;
        (previous_len, previous_was_slot) = (len, is_slot);
    }
    decode_literals::<LAG>(&mut literals, tables, output, at, end - at);
    let settled = [run_state, offset_state, len_state, low_state] == [0; 4];
    if settled && bits.is_spent() && literals.is_spent() {
        Ok(())
    } else {
        Err(Error::Corrupt)
    }
}

/// [`BufferedReader::take`] as the `u32` it always fits.
#[inline]
fn take_u32(bits: &mut BufferedReader<'_>, count: u32) -> u32 {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "`take` returns at most 32 bits"
    )]
    let field = bits.take(count) as u32;
    field
}

/// Decodes `run` literals into `output` from `at` on, which the caller
/// checked lie inside it.
#[inline]
fn decode_literals<const LAG: usize>(
    bits: &mut BufferedReader<'_>,
    tables: &Tables,
    output: &mut [u8],
    at: usize,
    run: usize,
) {
    // The last bytes, newest first, zero before the output's start.
    let mut recent: [u8; MAX_LAG] =
        std::array::from_fn(|back| at.checked_sub(back + 1).map_or(0, |at| output[at]));
    for chunk in output[at..at + run].chunks_mut(LITERALS_PER_REFILL) {
        bits.refill();
        for byte in chunk {
            let first = usize::from(tables.of_context[usize::from(recent[LAG - 1])]);
            let entry =
                tables.literals[(first + bits.peek(huffman::MAX_CODE_BITS)) % LITERAL_ENTRIES];
            bits.skip(u32::from(entry >> 8));
            [*byte, _] = entry.to_le_bytes();
            recent = [*byte, recent[0], recent[1], recent[2]];
        }
    }
}

/// Bytes [`copy_sequence`] moves at a time.
const COPY_CHUNK: usize = 16;

/// Copies `len` bytes to `output[at..]` from `distance` back, the source
/// repeating where it runs into the copy. The caller checked that the copy
/// ends inside `output`; bytes of `output` after it may be overwritten too,
/// none of them decoded yet.
///
/// # Errors
///
/// [`Error::Corrupt`] when `distance` reaches before the start of `output`.
#[inline]
fn copy_sequence(
    output: &mut [u8],
    at: usize,
    distance: Distance,
    len: usize,
) -> Result<(), Error> {
    let distance = distance.get() as usize;
    let from = at.checked_sub(distance).ok_or(Error::Corrupt)?;
    // The source at 0, the copy at `distance`.
    let span = &mut output[from..];
    if span.len() < distance + len + COPY_CHUNK {
        for k in 0..len {
            span[distance + k] = span[k];
        }
        return Ok(());
    }
    if distance >= COPY_CHUNK {
        let mut done = 0;
        while done < len {
            span.copy_within(done..done + COPY_CHUNK, distance + done);
            done += COPY_CHUNK;
        }
        return Ok(());
    }
    for k in 0..COPY_CHUNK {
        span[distance + k] = span[k];
    }
    // From here the copy repeats itself a whole number of periods back, the
    // most that fit a chunk, which is over half of one: the two never
    // overlap.
    let back = COPY_CHUNK / distance * distance;
    let mut done = COPY_CHUNK;
    while done < len {
        let to = distance + done;
        span.copy_within(to - back..to - back + COPY_CHUNK / 2, to);
        done += COPY_CHUNK / 2;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
