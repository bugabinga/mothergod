//! `Method::Lz` wiring (`research/JOURNAL.md` S2-D2):
//! [`crate::filters::select::pick`] shortlists candidate filters, each is
//! trial-encoded through the optimal-parse LZ parser ([`crate::lz`]), the
//! flag/length/offset/rep-slot adaptive binary decisions (`crate::model`)
//! over the division-free binary coder (`crate::coder::binary`), and the
//! literal walk
//! ([`crate::literal::bit_mix::BitMix`]) over the division-free binary coder
//! ([`crate::coder::binary`]), the raw bits below a length's or a distance's
//! bucket written as they are ([`crate::coder::raw`]), and whichever
//! candidate produces the smallest payload wins.
//!
//! # Payload layout
//!
//! ```text
//! offset  size  field
//! 0       2     selector: [kind | reach << 6, param] (`filters::select::Candidate`, `lz::Reach`)
//! 2       4     declared length of the filtered bytes, u32 LE
//! 6       4     token count, u32 LE
//! 10      8     raw bit stream length in bytes, u64 LE
//! 18      8     literal stream length in bytes, u64 LE
//! 26      8     coded length: the bytes after this header, u64 LE
//! 34      ...   token stream (crate::coder::binary), raw bit stream (crate::coder::raw), literal stream
//!               (crate::coder::binary), of the FILTERED bytes; the literal stream is the last
//!               `literal stream length` bytes, the raw bit stream the `raw bit stream length`
//!               bytes before it
//! ```
//!
//! [`decode`] reads exactly one wire version, `FORMAT_VERSION`: every
//! earlier version was retired outright, no release ever having written
//! one (`docs/adr/0050-the-decode-forever-promise-starts-at-1-0.md`,
//! `docs/adr/0063-retire-format-versions-1-through-9.md`), so
//! [`crate::decompress`] rejects any `Method::Lz` frame naming another
//! version before calling [`decode`] at all. Each literal byte codes
//! through [`crate::literal::bit_mix::BitMix::walk`] into the literal
//! stream, whatever the filter selector names
//! (`docs/adr/0085-the-lz-literal-walk-is-class-b-on-its-own-stream-version-23.md`).
//! A [`Token::Match`]'s and a [`Token::Rep`]'s
//! length bucket code through two independent trees of binary decisions
//! (`docs/adr/0057-wire-the-match-rep-length-model-split.md`), the bits
//! below a length's `lz::bucket` through an adaptive tree per kind and
//! bucket (`docs/adr/0061-wire-the-length-residual-trees.md`), and a
//! [`Token::Match`]'s `offset` (its distance) through one of four
//! independent models selected by a coarse bucket of that match's length
//! (`docs/adr/0058-wire-the-offset-length-state-split.md`). `slot` codes
//! through one model. All of these stay in the token stream; a distance's
//! residual bits, and a length's below the ones its tree models, are raw
//! and go to the raw bit stream
//! (`docs/adr/0087-raw-bits-leave-the-range-coder-version-24.md`).
//!
//! The declared length is [`decode`]'s allocation bound
//! (`docs/format/SPEC.md`, `rust-craft` skill's allocation-discipline): a
//! hostile payload can claim any token count or any match/rep length, but
//! [`decode`] rejects the token that would grow its output buffer past this
//! field. What the frame decodes to, [`Candidate::output_len`] of that
//! field, is itself capped at [`decode`]'s caller-supplied
//! `max_len`, in turn capped at [`MAX_DECODED_LEN`] by
//! [`crate::decompress_bounded`], so a tiny payload cannot declare an
//! unbounded length and force unbounded decode work; see [`MAX_DECODED_LEN`]'s
//! docs for why, and [`decode`]'s docs for the rest.

use std::num::{NonZeroU32, NonZeroUsize};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

use crate::coder::binary::{BinaryDecoder, BinaryEncoder};
use crate::coder::raw::{BitReader, BitWriter};
use crate::filters::{
    self,
    select::{Candidate, Streaming},
};
use crate::literal::Context;
use crate::literal::bit_mix::BitMix;
use crate::lz::{self, Reach, RepCache, RepSlot, Token};
use crate::model::{Decisions, TREE_NODES};
use crate::{Error, Level, fan_out, rejoin, try_with_capacity};

/// Largest output length [`decode`] accepts, checked before any
/// allocation or decode work: `rust-craft`'s allocation-discipline
/// reference calls this the "against a configured ceiling" bound, needed
/// because general-purpose compression has no bound on output size
/// derivable from the input alone.
///
/// A ratio-relative bound (declared length vs. remaining payload bytes)
/// cannot substitute for this: measured directly (a release-mode
/// `compress` run on a 60,000-byte single-repeated-byte input, the
/// degenerate case this format's adaptive models handle best), a
/// legitimate frame already reaches a ~3,158:1 ratio at a 19-byte payload,
/// with the ratio still climbing as input grows and the payload barely
/// moving: this format's models saturate fast enough that a real
/// encoder's output and a forged header become indistinguishable by size
/// alone. An explicit ceiling on the declared length itself is the only
/// bound left, and it caps total decode work too: every token contributes
/// at least one byte toward `declared_len` before `ensure_room` rejects
/// it, so bounding the declared length bounds loop iterations as well as
/// allocation.
///
/// 256 MiB, chosen to clear the largest single file in the M2 benchmark
/// corpus (Silesia's `mozilla`, ~51 MB) with headroom, while keeping a
/// worst-case adversarial decode bounded rather than unbounded. That
/// worst case is an all-literal stream (`research/JOURNAL.md` S2-A27):
/// every literal byte pays a flag decision and
/// [`crate::literal::bit_mix::BitMix::walk`]'s eight chained binary
/// decisions, each through a division-free coder, the most expensive of the three
/// token kinds per output byte (a match or rep byte, by contrast, is a
/// single unmodeled array copy in this module's `copy_checked`: 61 ns per
/// byte for 4-byte matches at a 4 MiB distance, `research/JOURNAL.md`
/// S2-A177).
/// The bench crate's `hostile_decode` times it (issue #1915); its read at
/// version 23, release build, AMD EPYC 9V45: a declared length of 256 MiB
/// decoded in 45.5 s, 169 ns per byte (at version 22, on an EPYC 7763:
/// 843 s, 3.1 µs per byte). A literal's work is a bounded
/// constant with no loop or allocation of its own, so the bound is linear
/// in `declared_len` (S2-A27 found no blowup from 1 MiB to 256 MiB). The
/// length and distance model selection costs a cheap `CopyKind` branch or
/// array index per copy token, strictly cheaper than the per-byte literal
/// cost this bound is measured against.
/// A `Method::Cm` frame codes every byte through [`crate::cm_path`], a
/// full model walk per output byte whatever its stream, so it has its own
/// ceiling below this one, [`crate::cm_path::MAX_OUTPUT_LEN`], and the
/// dearer per-byte rate: the time a caller's decode can take is this bound
/// times that rate (ADR-0090).
/// It bounds one coded frame's output and the total coded output of a stream
/// [`crate::decompress`] buffers; it is no file-size ceiling, because
/// [`crate::compress`] cuts its input into 16 MiB frames up to this length
/// (past it, one `Stored` frame) and [`crate::decompress_to_writer`]
/// carries a stream of any length at a `max_len` of this or more
/// (ADR-0067). The constant itself is a `research/JOURNAL.md` S1-P6
/// speed-tier target, not something to chase down here.
pub const MAX_DECODED_LEN: u32 = 256 * 1024 * 1024;

/// Which of the three kinds a token codes as: the flag symbol coded
/// before every token, as a unary run ([`FLAG_MAX`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum FlagKind {
    Literal = 0,
    Match = 1,
    Rep = 2,
}

impl FlagKind {
    /// The unary symbol this kind codes as.
    const fn index(self) -> usize {
        self as usize
    }

    /// Inverse of [`Self::index`]. [`Decisions::decode_unary`] at
    /// [`FLAG_MAX`] never returns anything past `Rep`.
    const fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Literal,
            1 => Self::Match,
            _ => Self::Rep,
        }
    }
}

/// The two token kinds that code a copy length, each through models of its
/// own ([`length_models`]).
#[derive(Clone, Copy)]
enum CopyKind {
    Match,
    Rep,
}

/// The largest [`FlagKind::index`]: a flag codes as a unary run of this
/// many decisions at most ([`Decisions::encode_unary`]), the first telling
/// a literal from a copy and the second a match from a rep.
const FLAG_MAX: usize = 2;

/// The largest [`RepSlot::index`], a unary run like the flag's.
const SLOT_MAX: usize = lz::REP_SLOTS - 1;

const _: () = assert!(
    lz::LENGTH_BUCKETS <= TREE_NODES && lz::Reach::Far.offset_buckets() <= TREE_NODES,
    "a bucket symbol fits the tree that codes it"
);

/// The adaptive tables `Method::Lz` drives, bundled so encode and decode
/// construct and thread them identically.
struct Models {
    /// Class (b)'s literal walk (ADR-0085): one per frame/trial, coded
    /// through the frame's literal stream, never the token stream.
    bit_mix: BitMix,
    /// One flag run per "was the previous token a copy" state: a literal
    /// run and a post-copy position have different flag distributions worth
    /// modeling separately. Indexed by [`flag_base`] of
    /// [`Context::after_copy`].
    flag: Decisions,
    /// [`Token::Match`]'s own copy-length bucket tree, independent of
    /// `length_rep` (`research/JOURNAL.md` S2-A109/S2-A110,
    /// `docs/adr/0057-wire-the-match-rep-length-model-split.md`).
    length_match: Decisions,
    /// [`Token::Rep`]'s own copy-length bucket tree, independent of
    /// `length_match`, same lifetime.
    length_rep: Decisions,
    /// [`ResidualTree`] beside `length_match`: codes the bits below a
    /// match length's bucket.
    length_match_residual: ResidualTree,
    /// [`ResidualTree`] beside `length_rep`, same lifetime.
    length_rep_residual: ResidualTree,
    /// [`OFFSET_LEN_STATES`] independent match-distance bucket trees, one
    /// per [`TREE_NODES`] slots, selected by [`offset_len_state`] of the
    /// triggering [`Token::Match`]'s own length (`research/JOURNAL.md`
    /// S2-A111/S2-A112,
    /// `docs/adr/0058-wire-the-offset-length-state-split.md`). Never
    /// consulted for a [`Token::Rep`], which has no `offset` symbol at all.
    offset_len: Decisions,
    /// The rep slot's unary run, [`SLOT_MAX`] decisions.
    slot: Decisions,
}

/// The first slot of the flag run [`Models::flag`] holds for `flag_table`
/// (`0` or `1`, [`Context::after_copy`]): [`FLAG_MAX`] slots a run.
const fn flag_base(flag_table: usize) -> usize {
    flag_table * FLAG_MAX
}

/// The first slot of the bucket tree [`Models::offset_len`] holds for
/// `len`'s [`offset_len_state`].
fn offset_base(len: u32) -> usize {
    offset_len_state(len) * TREE_NODES
}

impl Models {
    fn new() -> Self {
        crate::abort_on_oom(Self::try_new())
    }

    /// The one statement of the fresh tables, returning `Err` if the
    /// allocator cannot satisfy one of them. [`decode`] and
    /// [`decode_to_writer`] use this (hard rule 2, `rust-craft` skill's
    /// allocation-discipline, `tests/torture.rs`, #453); every encode path
    /// keeps [`Self::new`], this with an abort, where an allocator failure
    /// this small is already a fatal condition for the whole process.
    fn try_new() -> Result<Self, std::collections::TryReserveError> {
        Ok(Self {
            bit_mix: BitMix::try_new()?,
            flag: Decisions::try_new(2 * FLAG_MAX)?,
            length_match: Decisions::try_new(TREE_NODES)?,
            length_rep: Decisions::try_new(TREE_NODES)?,
            length_match_residual: ResidualTree::try_new(lz::LENGTH_BUCKETS)?,
            length_rep_residual: ResidualTree::try_new(lz::LENGTH_BUCKETS)?,
            offset_len: Decisions::try_new(OFFSET_LEN_STATES * TREE_NODES)?,
            slot: Decisions::try_new(SLOT_MAX)?,
        })
    }
}

/// Converts a [`lz::bucket`] alphabet index to the residual bit count
/// below it: `b` is at most `Reach::Far.offset_buckets() - 1` (23), the
/// largest bucket alphabet in use, so it always fits `u32` and is never
/// past [`crate::coder::raw::MAX_BITS`], the widest field
/// [`BitWriter::write`] and [`BitReader::read`] take.
fn bucket_bits(b: usize) -> u32 {
    u32::try_from(b).expect("bucket index is small, always fits u32")
}

/// A copy token's length models, the bucket tree and the [`ResidualTree`]
/// beside it: [`Models::length_match`] and its residual for
/// [`CopyKind::Match`], `length_rep` and its residual for [`CopyKind::Rep`].
/// [`EncodeSink`] and every [`DecodeSink`] select through here.
fn length_models(models: &mut Models, kind: CopyKind) -> (&mut Decisions, &mut ResidualTree) {
    match kind {
        CopyKind::Match => (&mut models.length_match, &mut models.length_match_residual),
        CopyKind::Rep => (&mut models.length_rep, &mut models.length_rep_residual),
    }
}

/// Applies `candidate`'s filter to `data`, or returns a copy of it
/// unchanged for [`Candidate::Identity`]. Every filter but
/// [`Candidate::Base64`] preserves length, so the result is `data.len()`
/// bytes; `Base64`'s is the decoded binary, which
/// [`Candidate::output_len`] inverts.
///
/// # Panics
///
/// If `candidate` is [`Candidate::Base64`] and `data` is not canonical
/// base64: [`filters::select::pick`] shortlists it only for data
/// [`filters::base64_unwrap::encode`] accepted.
#[must_use]
pub fn apply_filter(candidate: Candidate, data: &[u8]) -> Vec<u8> {
    match candidate {
        Candidate::Identity => data.to_vec(),
        Candidate::Delta(stride) => filters::delta::encode(data, stride),
        Candidate::Bcj => filters::bcj::encode(data),
        Candidate::Transpose(columns) => filters::transpose::encode(data, columns),
        Candidate::Base64 => filters::base64_unwrap::encode(data)
            .expect("pick() shortlists Base64 only for data base64_unwrap::encode accepted"),
        Candidate::Reverse => filters::reverse::encode(data),
        Candidate::ReverseDelta(stride) => {
            filters::delta::encode(&filters::reverse::encode(data), stride)
        }
    }
}

/// Inverse of [`apply_filter`]: reconstructs the original bytes from
/// `data` (the filtered bytes [`decode`] just reassembled) and the
/// `candidate` its payload named.
///
/// # Errors
///
/// Returns [`Error::OutOfMemory`] if the allocator cannot satisfy the
/// undo buffer a non-`Identity` candidate needs (hard rule 2,
/// `rust-craft` skill's allocation-discipline, `tests/torture.rs`, #453).
pub(crate) fn undo_filter(candidate: Candidate, mut data: Vec<u8>) -> Result<Vec<u8>, Error> {
    match candidate {
        Candidate::Identity => Ok(data),
        Candidate::Delta(stride) => Ok(filters::delta::try_decode(&data, stride)?),
        Candidate::Bcj => Ok(filters::bcj::try_decode(&data)?),
        Candidate::Transpose(columns) => Ok(filters::transpose::try_decode(&data, columns)?),
        Candidate::Base64 => Ok(filters::base64_unwrap::try_decode(&data)?),
        Candidate::Reverse => {
            // Self-inverse and length-preserving, so it reverses the owned
            // buffer in place and allocates nothing.
            data.reverse();
            Ok(data)
        }
        Candidate::ReverseDelta(stride) => {
            let mut undone = filters::delta::try_decode(&data, stride)?;
            undone.reverse();
            Ok(undone)
        }
    }
}

/// [`encode_tokens`]'s walk: codes `tokens` (already parsed from `data`) in
/// order through `sink`, advancing the literal-model context exactly as
/// [`Context::after_literal`]/[`Context::after_copy`] require.
fn walk_tokens(tokens: &[Token], data: &[u8], models: &mut Models, sink: &mut EncodeSink<'_>) {
    let mut context = Context::default();
    let mut pos = 0usize;

    for token in tokens {
        let flag_table = usize::from(context.after_copy);
        match *token {
            Token::Literal(byte) => {
                sink.flag(models, flag_table, FlagKind::Literal);
                sink.literal(models, context, byte);
                context = context.after_literal(byte);
                pos += 1;
            }
            Token::Match { len, distance } => {
                sink.flag(models, flag_table, FlagKind::Match);
                sink.length(models, CopyKind::Match, len);
                sink.offset(models, len, distance.get());
                let end = pos + len as usize;
                context = context.after_copy(&data[pos..end]);
                pos = end;
            }
            Token::Rep { len, slot } => {
                sink.flag(models, flag_table, FlagKind::Rep);
                sink.slot(models, slot.index());
                sink.length(models, CopyKind::Rep, len);
                let end = pos + len as usize;
                context = context.after_copy(&data[pos..end]);
                pos = end;
            }
        }
    }
}

/// Codes a token's flag/length/offset/slot symbols through the token
/// [`BinaryEncoder`], the raw bits below a length's or a distance's bucket
/// into the raw [`BitWriter`], and its literal bytes through the literal
/// [`BinaryEncoder`], for [`walk_tokens`]: three streams, because the
/// token symbols are binary decisions the division-free coder takes
/// (ADR-0088), the literal walk's probabilities are fixed-point integers
/// it takes too (ADR-0085), and a raw bit needs no coder at all
/// (ADR-0087).
struct EncodeSink<'a> {
    tokens: &'a mut BinaryEncoder,
    raw: &'a mut BitWriter,
    literals: &'a mut BinaryEncoder,
}

impl EncodeSink<'_> {
    fn flag(&mut self, models: &mut Models, flag_table: usize, kind: FlagKind) {
        models
            .flag
            .encode_unary(self.tokens, flag_base(flag_table), kind.index(), FLAG_MAX);
    }

    fn literal(&mut self, models: &mut Models, context: Context, byte: u8) {
        let landed = models.bit_mix.walk(context, |mid, probability_of_one| {
            let bit = usize::from(byte) >= mid;
            self.literals.encode(bit, probability_of_one);
            bit
        });
        debug_assert_eq!(
            landed, byte,
            "the walk lands on the byte its closure steered"
        );
    }

    fn length(&mut self, models: &mut Models, kind: CopyKind, value: u32) {
        let (bucket, residual) = length_models(models, kind);
        bucket.encode_tree(self.tokens, 0, lz::bucket(value));
        residual.encode(self.tokens, self.raw, value);
    }

    /// The [`lz::bucket`] symbol through the tree [`offset_len_state`]
    /// selects, then `value`'s residual low bits within that bucket as raw,
    /// unmodeled bits in the raw stream. `len` is the triggering [`Token::Match`]'s own
    /// already-emitted length: [`walk_tokens`] never calls this for a
    /// [`Token::Rep`] (which has no `offset` symbol at all) or a
    /// [`Token::Literal`].
    fn offset(&mut self, models: &mut Models, len: u32, value: u32) {
        let b = lz::bucket(value);
        models
            .offset_len
            .encode_tree(self.tokens, offset_base(len), b);
        self.raw.write(value, bucket_bits(b));
    }

    fn slot(&mut self, models: &mut Models, symbol: usize) {
        models.slot.encode_unary(self.tokens, 0, symbol, SLOT_MAX);
    }
}

/// Encodes already-filtered `data` through the LZ + context-mixing
/// pipeline: [`encode`]'s per-candidate trial body.
/// `reach` bounds the parse's match distances and is the one the payload's
/// selector must declare ([`selector`]).
/// Panics under the same condition as [`encode_tokens_with`], which this
/// delegates to.
fn encode_tokens(data: &[u8], reach: Reach) -> Vec<u8> {
    encode_tokens_with(data, &lz::parse_rounds(data, reach, lz::DP_ROUNDS))
}

/// Shared body of [`encode_tokens`] and the codec tests: encodes already-parsed
/// `tokens` through the token, raw bit and literal coders and returns the
/// real payload bytes. The payload's selector declares the reach every
/// token distance is within; the coders do not read it.
///
/// # Panics
///
/// Panics if `data.len()` exceeds `u32::MAX`: the declared-output-length
/// header field is a `u32`, the same bound [`lz::parse_greedy`] already
/// enforces. [`crate::compress`] checks this before calling in, so
/// nothing reachable from the public API hits it today.
fn encode_tokens_with(data: &[u8], tokens: &[Token]) -> Vec<u8> {
    let declared_len = u32::try_from(data.len())
        .expect("codec::encode: input longer than u32::MAX is not supported yet");
    let token_count = u32::try_from(tokens.len())
        .expect("token count bounded by input length, already checked to fit u32 above");

    let mut models = Models::new();
    let mut token_coder = BinaryEncoder::new();
    let mut raw = BitWriter::new();
    let mut literals = BinaryEncoder::new();
    walk_tokens(
        tokens,
        data,
        &mut models,
        &mut EncodeSink {
            tokens: &mut token_coder,
            raw: &mut raw,
            literals: &mut literals,
        },
    );

    let token_stream = token_coder.finish();
    // Empty when no token had a raw bit: the writer pads only a started
    // byte.
    let raw_stream = raw.finish();
    // Empty when no literal was coded: a coder that coded no bit flushes
    // to nothing.
    let literal_stream = literals.finish();
    let raw_len = raw_stream.len() as u64;
    let literal_len = literal_stream.len() as u64;
    let coded_len = token_stream.len() as u64 + raw_len + literal_len;
    let mut out = Vec::with_capacity(
        TOKEN_HEADER_LEN + token_stream.len() + raw_stream.len() + literal_stream.len(),
    );
    out.extend_from_slice(&declared_len.to_le_bytes());
    out.extend_from_slice(&token_count.to_le_bytes());
    out.extend_from_slice(&raw_len.to_le_bytes());
    out.extend_from_slice(&literal_len.to_le_bytes());
    out.extend_from_slice(&coded_len.to_le_bytes());
    out.extend(token_stream);
    out.extend(raw_stream);
    out.extend(literal_stream);
    out
}

/// The token stream of `count` literal tokens and nothing else: every flag
/// decodes as a literal, so [`decode`] reads `count` literals from a frame
/// that carries this stream, `count` as its token count and empty raw bit
/// and literal streams.
///
/// For `mothergod_bench`'s hostile payload (issue #1915): a zero stream no
/// longer decodes as flags of symbol 0, since the binary coder reads zero
/// input as bit `1`, so the worst-case frame needs real flags, and the
/// flags are written by the one statement of their coding. At 256 MiB of
/// literals the stream is under a kilobyte, each decision costing the
/// coder's clamp, about `2^-16` of a bit.
///
/// # Panics
///
/// Never.
#[doc(hidden)]
#[must_use]
pub fn literal_flag_stream(count: u32) -> Vec<u8> {
    let mut flag = crate::abort_on_oom(Decisions::try_new(2 * FLAG_MAX));
    let mut coder = BinaryEncoder::new();
    for _ in 0..count {
        // A literal leaves the previous token a non-copy, flag table 0.
        flag.encode_unary(
            &mut coder,
            flag_base(0),
            FlagKind::Literal.index(),
            FLAG_MAX,
        );
    }
    coder.finish()
}

/// How many independent bucket trees [`Models::offset_len`] holds, and the
/// bucket count [`offset_len_state`] ever returns: LZMA's own
/// `len_to_pos_state` uses four states (`lzma-specification.txt`,
/// `research/JOURNAL.md` S2-A111/S2-A112).
const OFFSET_LEN_STATES: usize = 4;

/// LZMA's `len_to_pos_state` formula, adapted to this crate's own
/// [`lz::MIN_MATCH_LEN`] floor (LZMA's own floor is 2, not 4): the first
/// [`OFFSET_LEN_STATES`] match lengths each get their own state, every
/// longer length saturates into the last one. `len` is always a real
/// [`Token::Match`] length (`>= lz::MIN_MATCH_LEN` by that variant's own
/// construction), so the saturating subtraction only ever guards against
/// that invariant being violated, never a real underflow.
fn offset_len_state(len: u32) -> usize {
    (len as usize)
        .saturating_sub(lz::MIN_MATCH_LEN)
        .min(OFFSET_LEN_STATES - 1)
}

/// How many of a bucketed length's residual bits, counted from the most
/// significant, [`ResidualTree`] models instead of sending raw: registered
/// before measuring (`research/JOURNAL.md` S2-A114), never tuned.
const RESIDUAL_MODELED_BITS: u32 = 4;

/// One adaptive binary tree per [`lz::bucket`] over the top
/// [`RESIDUAL_MODELED_BITS`] residual bits of a bucketed value, the rest
/// raw, LZMA-style (`lzma-specification.txt` models every length bit).
/// Invariant: bucket `b`'s nodes are `nodes[b << RESIDUAL_MODELED_BITS..][1..1
/// << RESIDUAL_MODELED_BITS]`; a walk of `k <= RESIDUAL_MODELED_BITS` bits
/// starts at node 1 and visits nodes below `1 << k`, so it never leaves
/// its own bucket's slice, and a `b` below the `buckets` the tree was
/// built for stays inside `nodes`.
struct ResidualTree {
    nodes: Decisions,
}

impl ResidualTree {
    /// A fresh tree, or `Err` if the allocator refuses (hard rule 2).
    fn try_new(buckets: usize) -> Result<Self, std::collections::TryReserveError> {
        Ok(Self {
            nodes: Decisions::try_new(buckets << RESIDUAL_MODELED_BITS)?,
        })
    }

    /// Residual bit count of bucket `b`, split into `(modeled, raw)`: the
    /// top part through the tree, the rest sent raw.
    fn split(b: usize) -> (u32, u32) {
        let residual = bucket_bits(b);
        let modeled = residual.min(RESIDUAL_MODELED_BITS);
        (modeled, residual - modeled)
    }

    /// Residual bits of `value` sent raw, the ones [`Self::walk`] leaves to
    /// its caller.
    fn raw_bits(value: u32) -> u32 {
        Self::split(lz::bucket(value)).1
    }

    /// Hands `code` each node's slot on the path of `value`'s modeled
    /// residual bits, most significant first, with the bit taken there: the
    /// one walk that [`Self::encode`] codes.
    fn walk(value: u32, mut code: impl FnMut(usize, bool)) {
        let b = lz::bucket(value);
        let (modeled, raw) = Self::split(b);
        let base = b << RESIDUAL_MODELED_BITS;
        let mut node = 1usize;
        for shift in (raw..raw + modeled).rev() {
            let bit = (value >> shift) % 2 == 1;
            code(base + node, bit);
            node = node * 2 + usize::from(bit);
        }
    }

    /// Codes `value`'s residual bits below its [`lz::bucket`]: the top
    /// `min(b, RESIDUAL_MODELED_BITS)` through this tree into `tokens`, most
    /// significant first, then the rest into `raw`.
    fn encode(&mut self, tokens: &mut BinaryEncoder, raw: &mut BitWriter, value: u32) {
        let nodes = &mut self.nodes;
        Self::walk(value, |slot, bit| nodes.encode(tokens, slot, bit));
        raw.write(value, Self::raw_bits(value));
    }

    /// Inverse of [`Self::encode`] for the decoded bucket `b`: returns the
    /// whole value, `(1 << b) | residual`. Never panics on adversarial
    /// input: `b` is a decoded bucket symbol the caller has checked below
    /// the `buckets` this tree was built for, and [`Decisions::decode`] and
    /// [`BitReader::read`] are panic-free on any input.
    fn decode(&mut self, tokens: &mut BinaryDecoder<'_>, raw: &mut BitReader, b: usize) -> u32 {
        let (modeled, raw_bits) = Self::split(b);
        let base = b << RESIDUAL_MODELED_BITS;
        let mut node = 1usize;
        for _ in 0..modeled {
            node = node * 2 + usize::from(self.nodes.decode(tokens, base + node));
        }
        // `node` is a leading 1 over the `modeled` decoded bits, so
        // shifting it left by `raw_bits` already places the bucket's own bit.
        let top = u32::try_from(node).expect("node stays below 1 << (RESIDUAL_MODELED_BITS + 1)");
        (top << raw_bits) | raw.read(raw_bits)
    }
}

/// Encodes `data` into a `Method::Lz` payload: trials every candidate
/// filter [`filters::select::pick`] shortlists at [`Reach::Standard`], keeps
/// whichever produces the smallest `encode_tokens` body, and prefixes that
/// body with the winning candidate's 2-byte selector (see the module docs'
/// "Payload layout"). Each candidate is applied to the raw input: one
/// filter, or [`Candidate::ReverseDelta`], the one fixed composition.
///
/// Input of 4 MiB or more trials only the one candidate whose sample parses
/// smallest (`screen`), the screen costing a fixed 1 MiB of parse a candidate
/// where a trial costs the whole input (`research/JOURNAL.md` S2-A182).
///
/// Input longer than [`lz::WINDOW`] gets one more trial, the winning
/// candidate at one longer reach, [`Reach::Far`] on input longer than
/// [`lz::WIDE_WINDOW`] and [`Reach::Wide`] below, kept only when strictly
/// smaller: the repeats more than 1 MiB back that real files have shrink
/// them, and where the longer reach loses (`research/JOURNAL.md` S2-R35's
/// `interleaved_audio16`, `access_log`, `gradient_image`) the payload is the
/// one a narrow encode writes (S2-A137, S2-A184). A shorter input has
/// nothing to reach, so it pays no trial.
///
/// Up to `workers` trials run at once, the calling thread being one of them.
/// The trials are independent encodes, so the payload is the one a serial
/// search writes, a tie going to the earlier candidate; each running trial
/// holds a working set of its own, which is what bounds the caller's choice
/// of `workers` (`research/JOURNAL.md` S2-A126).
///
/// # Panics
///
/// Panics if `data.len()` exceeds `u32::MAX`; see `encode_tokens`'s
/// docs, which this delegates to per candidate.
#[must_use]
pub fn encode(data: &[u8], workers: NonZeroUsize) -> Vec<u8> {
    encode_level(data, workers, Level::Best)
}

/// [`encode`] at `level`. [`Level::Best`] is the search [`encode`]
/// documents; the other two skip it and trial the shortlist's first
/// candidate alone (`quick_trial`), so `workers` has nothing to spread and
/// goes unused. Every level writes a payload [`decode`] reads the same way:
/// the selector declares the filter and the reach, and nothing in the
/// bitstream says how the parse was found.
///
/// # Panics
///
/// Same as [`encode`].
#[must_use]
pub fn encode_level(data: &[u8], workers: NonZeroUsize, level: Level) -> Vec<u8> {
    let candidates = filters::select::pick(data);
    let first = candidates.first().copied();
    let (candidate, reach, body) = match level {
        // `Extreme` is `Best`'s search without the screen, so its `Method::Lz`
        // candidate is the one the full search finds; `crate::compress_block`
        // trials `Method::Cm` beside it.
        Level::Best => search(data, &screen(data, &candidates, workers), workers),
        Level::Extreme => search(data, &candidates, workers),
        Level::Fast => first.map(|candidate| {
            let reach = if data.len() > lz::WINDOW {
                Reach::Wide
            } else {
                Reach::Standard
            };
            quick_trial(data, candidate, reach, 1)
        }),
        Level::Fastest => first.map(|candidate| quick_trial(data, candidate, Reach::Standard, 0)),
    }
    .expect("filters::select::pick always returns at least Candidate::Identity");
    let mut out = Vec::with_capacity(SELECTOR_LEN + body.len());
    out.extend_from_slice(&selector(candidate, reach));
    out.extend(body);
    out
}

/// A finished trial: the candidate's position in the shortlist, the
/// candidate, and its body at [`Reach::Standard`].
type Winner = (usize, Candidate, Vec<u8>);

/// A trial's result, and what [`search`] settles on: the candidate, the
/// [`Reach`] its body was parsed at, and the body.
type Trial = (Candidate, Reach, Vec<u8>);

/// One trial: `data` through `candidate`'s filter, then [`encode_tokens`] at
/// `reach`. The one statement of what a trial is, for [`search`]'s narrow
/// trials and the reach trial [`encode`] documents alike.
fn trial_body(data: &[u8], candidate: Candidate, reach: Reach) -> Vec<u8> {
    encode_tokens(&apply_filter(candidate, data), reach)
}

/// The reach [`search`] trials the narrow winner at on a `len`-byte input:
/// [`Reach::Far`] past [`lz::WIDE_WINDOW`], [`Reach::Wide`] past
/// [`lz::WINDOW`], none on shorter input, which has nothing to reach.
/// One reach trial, never both: far's window holds wide's, and on far-sized
/// input the wide trial cost a third of a block's trials for bytes the far
/// trial nearly always beat (`research/JOURNAL.md` S2-A184).
fn reach_trial(len: usize) -> Option<Reach> {
    if len > lz::WIDE_WINDOW {
        Some(Reach::Far)
    } else if len > lz::WINDOW {
        Some(Reach::Wide)
    } else {
        None
    }
}

/// The one trial [`Level::Fast`] and [`Level::Fastest`] run: no search over
/// filters, and `rounds` DP rounds where [`encode`]'s parse runs
/// [`lz::DP_ROUNDS`]. [`Level::Fast`] passes one and reaches wide on input
/// longer than [`lz::WINDOW`], where [`encode`] pays a second trial to find
/// out whether wide wins; [`Level::Fastest`] passes zero,
/// [`lz::parse_greedy`], which never sees past the standard window and so
/// declares [`Reach::Standard`].
fn quick_trial(data: &[u8], candidate: Candidate, reach: Reach, rounds: usize) -> Trial {
    let filtered = apply_filter(candidate, data);
    let tokens = lz::parse_rounds(&filtered, reach, rounds);
    let body = encode_tokens_with(&filtered, &tokens);
    (candidate, reach, body)
}

/// Length of one [`screen`] slice.
pub(crate) const SCREEN_SLICE_LEN: usize = 256 * 1024;

/// Slices of a filtered stream every screen samples, evenly spaced from its
/// first byte to its last.
pub(crate) const SCREEN_SLICES: usize = 4;

/// Input shorter than this skips [`screen`] and `cm_path`'s screen: a trial
/// of every candidate is cheap there, and the screen's own samples would cost
/// about what they save.
pub(crate) const SCREEN_MIN_LEN: usize = 4 * SCREEN_SLICES * SCREEN_SLICE_LEN;

/// `stream`'s [`SCREEN_SLICES`] slices of `slice_len` bytes, evenly spaced
/// with the first at byte 0 and the last at its end, joined.
/// `stream` is at least `slice_len` bytes, or the subtraction below
/// underflows. That holds because every screen reads only input of two
/// samples or more, [`SCREEN_MIN_LEN`] bytes for this module's and
/// `cm_path`'s, and the filters keep its length but `Candidate::Base64`,
/// whose stream is at least three quarters of it less two bytes
/// ([`Candidate::output_len`]): six slices, less two bytes.
pub(crate) fn screen_sample(stream: &[u8], slice_len: usize) -> Vec<u8> {
    let span = stream.len() - slice_len;
    (0..SCREEN_SLICES)
        .flat_map(|slice| {
            let start = span / (SCREEN_SLICES - 1) * slice;
            stream[start..start + slice_len].iter().copied()
        })
        .collect()
}

/// `candidate`'s score on `data` under any screen: what `code` makes of its
/// [`screen_sample`], scaled to the whole filtered stream. A filter that
/// changes the length (`Candidate::Base64`) leaves a sample that covers a
/// different share of the input, and unscaled it would lose to a candidate
/// whose stream is longer. A sample codes to under 2^21 bytes and a filtered
/// stream is under 2^33, so the product is exact.
pub(crate) fn sample_score(
    data: &[u8],
    candidate: Candidate,
    slice_len: usize,
    code: impl FnOnce(&[u8]) -> Vec<u8>,
) -> u64 {
    let filtered = apply_filter(candidate, data);
    let coded = code(&screen_sample(&filtered, slice_len));
    coded.len() as u64 * filtered.len() as u64
}

/// `candidate`'s [`screen`] score on `data`: its sample's body at
/// [`Reach::Standard`].
fn screen_score(data: &[u8], candidate: Candidate) -> u64 {
    sample_score(data, candidate, SCREEN_SLICE_LEN, |sample| {
        encode_tokens(sample, Reach::Standard)
    })
}

/// The candidates worth a full [`search`]: all of `candidates` on input
/// shorter than [`SCREEN_MIN_LEN`], else the one whose sample codes
/// smallest, the first of equals.
///
/// A candidate's sample is [`screen_sample`] of its filtered stream, parsed
/// as one input and scored by [`screen_score`], so a candidate costs a fixed
/// [`SCREEN_SLICES`] times [`SCREEN_SLICE_LEN`] bytes of parse where a trial
/// costs the whole input. The payload still comes from full trials of the
/// winner, so every frame decodes as it did.
fn screen(data: &[u8], candidates: &[Candidate], workers: NonZeroUsize) -> Vec<Candidate> {
    if data.len() < SCREEN_MIN_LEN || candidates.len() < 2 {
        return candidates.to_vec();
    }
    vec![smallest_score(candidates, workers, |candidate| {
        screen_score(data, candidate)
    })]
}

/// The candidate whose `score` is the smallest, the first of equals, scored
/// as [`screen_scores`] does. `candidates` is not empty.
pub(crate) fn smallest_score(
    candidates: &[Candidate],
    workers: NonZeroUsize,
    score: impl Fn(Candidate) -> u64 + Sync,
) -> Candidate {
    let (_, index) = screen_scores(candidates, workers, score)
        .into_iter()
        .min()
        .expect("a candidate was scored");
    candidates[index]
}

/// Every candidate's `score` paired with its position, `(score, index)`, in
/// `candidates`' order. Up to `workers` threads take the next unscored
/// candidate until none is left. Every screen scores through this, [`screen`],
/// `cm_path`'s and `static_tables`', so they differ only in the score and in
/// which scores they keep.
pub(crate) fn screen_scores(
    candidates: &[Candidate],
    workers: NonZeroUsize,
    score: impl Fn(Candidate) -> u64 + Sync,
) -> Vec<(u64, usize)> {
    let next = AtomicUsize::new(0);
    let work = || -> Vec<(u64, usize)> {
        let mut scored = Vec::new();
        // Relaxed: the counter hands out each index once and orders nothing
        // else.
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(&candidate) = candidates.get(index) else {
                break;
            };
            scored.push((score(candidate), index));
        }
        scored
    };
    let mut scored: Vec<(u64, usize)> =
        thread::scope(|scope| fan_out(scope, workers.get().min(candidates.len()), work))
            .into_iter()
            .flatten()
            .collect();
    scored.sort_unstable_by_key(|&(_, index)| index);
    scored
}

/// The winner among `candidates`: the first candidate in the list to reach
/// the smallest body at [`Reach::Standard`], what a serial loop that replaces
/// its incumbent only on a strictly smaller body keeps, then the reach trial
/// [`encode`] documents. `None` for no candidates.
///
/// Up to `workers` threads take the next untried candidate until none is
/// left; each keeps its own winner, which is its first smallest because it
/// takes candidates in list order, and the merge by list position then picks
/// the global first smallest.
///
/// A thread that finds none left while another trial still runs would idle
/// until the winner is known, so it starts the reach trial of the smallest
/// body finished so far. That guess is the winner when the running trial
/// loses, and then the reach body is ready when the narrow search ends; when
/// it is not, the real reach trial starts at once beside the wasted one, so
/// the working sets stay at `workers` and the payload is the serial one
/// either way (`research/JOURNAL.md` S2-A129).
///
/// A shortlist of one on input that has a reach trial goes to [`lone`],
/// which needs no narrow winner to start it.
fn search(data: &[u8], candidates: &[Candidate], workers: NonZeroUsize) -> Option<Trial> {
    let reach = reach_trial(data.len());
    if let (&[candidate], Some(reach)) = (candidates, reach) {
        return Some(lone(data, candidate, reach, workers));
    }
    let sizes: Vec<AtomicUsize> = candidates
        .iter()
        .map(|_| AtomicUsize::new(PENDING))
        .collect();
    let next = AtomicUsize::new(0);
    let speculating = AtomicBool::new(false);

    thread::scope(|scope| {
        let work = || -> (Option<Winner>, Option<(usize, ReachTrial<'_>)>) {
            let mut best: Option<Winner> = None;
            loop {
                // Relaxed: the counter hands out each index once and orders
                // nothing else.
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(&candidate) = candidates.get(index) else {
                    break;
                };
                let body = trial_body(data, candidate, Reach::Standard);
                sizes[index].store(body.len(), Ordering::Relaxed);
                if best.as_ref().is_none_or(|(_, _, existing)| {
                    crate::candidate_beats_incumbent(body.len(), existing.len())
                }) {
                    best = Some((index, candidate, body));
                }
            }
            let guess = match reach {
                Some(reach) if sizes.iter().any(|size| finished(size).is_none()) => leader(&sizes)
                    .filter(|_| !speculating.swap(true, Ordering::Relaxed))
                    .map(|index| (index, reach)),
                _ => None,
            };
            // A refused spawn (the process is out of threads) is no guess.
            let trial = guess.and_then(|(index, reach)| {
                let candidate = candidates[index];
                thread::Builder::new()
                    .spawn_scoped(scope, move || trial_body(data, candidate, reach))
                    .ok()
                    .map(|handle| (index, handle))
            });
            (best, trial)
        };

        let (winners, trials): (Vec<_>, Vec<_>) =
            fan_out(scope, workers.get().min(candidates.len()), work)
                .into_iter()
                .unzip();
        let trial = trials.into_iter().flatten().next();
        // Smallest body, a tie to the earlier candidate: the serial rule.
        let winner = winners
            .into_iter()
            .flatten()
            .min_by_key(|(index, _, body)| (body.len(), *index))?;
        Some(if let Some(reach) = reach {
            widen(data, winner, trial, reach)
        } else {
            let (_, candidate, body) = winner;
            (candidate, Reach::Standard, body)
        })
    })
}

/// [`search`]'s last step: the narrow `winner` against its trial at
/// `reach`, the input's [`reach_trial`], the reach body kept only when
/// strictly smaller. Where the reach loses, the payload is the one the
/// narrow parse wrote, and the result is what a serial search writes
/// whichever thread ran each trial.
///
/// `trial` is the early guess and the index it was made for. A right guess
/// is the reach trial and is joined. A wrong guess is left running and
/// joined when the scope ends; it holds a working set until then, so the
/// real reach trial runs here beside it. Every trial on a block holds a
/// block-sized working set, so live trials never pass `workers`
/// (`research/JOURNAL.md` S2-A126, S2-A137).
fn widen(
    data: &[u8],
    (index, candidate, body): Winner,
    trial: Option<(usize, ReachTrial<'_>)>,
    reach: Reach,
) -> Trial {
    let reached = match trial {
        Some((guessed, handle)) if guessed == index => rejoin(handle.join()),
        _ => trial_body(data, candidate, reach),
    };
    settle(candidate, body, reach, reached)
}

/// [`search`] for a shortlist of one on input with a reach trial at
/// `reach`: the reach trial's candidate is known before the narrow trial
/// ends, so with two workers it runs on a thread of its own from the start
/// while the calling thread runs the narrow trial. The block then costs the
/// larger of the two trials, where [`widen`] after a narrow search costs
/// their sum, and live trials stay at `workers` (`research/JOURNAL.md`
/// S2-A183). One worker runs the two in [`widen`]'s order. The bodies and
/// the rule that settles them are [`widen`]'s, so the payload is the serial
/// one.
fn lone(data: &[u8], candidate: Candidate, reach: Reach, workers: NonZeroUsize) -> Trial {
    let trial = move |reach| trial_body(data, candidate, reach);
    thread::scope(|scope| {
        // A refused spawn (the process is out of threads) runs the reach
        // trial serially below, as one worker does.
        let beside = (workers.get() > 1)
            .then(|| {
                thread::Builder::new()
                    .spawn_scoped(scope, move || trial(reach))
                    .ok()
            })
            .flatten();
        let body = trial(Reach::Standard);
        let reached = beside.map_or_else(|| trial(reach), |handle| rejoin(handle.join()));
        settle(candidate, body, reach, reached)
    })
}

/// The reach `candidate`'s trials settle on: `reached`, the body at
/// `reach`, when strictly smaller than the narrow `body`, else the narrow
/// body. A tie keeps the narrow reach.
fn settle(candidate: Candidate, body: Vec<u8>, reach: Reach, reached: Vec<u8>) -> Trial {
    if crate::candidate_beats_incumbent(reached.len(), body.len()) {
        (candidate, reach, reached)
    } else {
        (candidate, Reach::Standard, body)
    }
}

/// A reach trial running on a thread of [`search`]'s scope.
type ReachTrial<'scope> = thread::ScopedJoinHandle<'scope, Vec<u8>>;

/// What a trial's size slot holds while it runs or waits; a body never has
/// that length.
const PENDING: usize = usize::MAX;

/// The body size a trial's slot holds, `None` while it is [`PENDING`].
/// Relaxed: the guess it feeds never changes the payload, only what runs
/// early.
fn finished(size: &AtomicUsize) -> Option<usize> {
    Some(size.load(Ordering::Relaxed)).filter(|&len| len != PENDING)
}

/// The first candidate among the finished trials to reach the smallest
/// body, the serial loop's rule; `None` when no trial has finished.
fn leader(sizes: &[AtomicUsize]) -> Option<usize> {
    sizes
        .iter()
        .enumerate()
        .filter_map(|(index, size)| Some((index, finished(size)?)))
        .min_by_key(|&(_, size)| size)
        .map(|(index, _)| index)
}

/// Byte length of [`encode_tokens_with`]'s header: declared output length
/// and token count, each a little-endian `u32`, then the raw bit stream's
/// and the literal stream's byte lengths and the coded length, each a
/// little-endian `u64` (this
/// module's own "Payload layout" doc names the fields), right before the
/// streams. [`read_header`] inverts it exactly, so a caller sizing a buffer
/// around that header (encode's own capacity hint, a test computing
/// coded-bits-past-header) reads this constant instead of re-deriving it.
/// The coded length is the header's last field and the byte count of
/// everything after the header, so a frame's extent reads the same as for
/// every other method; the three lengths are `u64` for the reason a
/// `Stored` payload's is (ADR-0065): no bound short of `u64` is proved for
/// what the coders emit.
const TOKEN_HEADER_LEN: usize = 2 * size_of::<u32>() + 3 * size_of::<u64>();

/// Byte length of the selector that opens a `Method::Lz` or `Method::Cm`
/// payload.
pub(crate) const SELECTOR_LEN: usize = 2;

/// Where a selector's `kind` byte holds the frame's [`Reach`]: its top two
/// bits, 0 [`Reach::Standard`], 1 [`Reach::Wide`], 2 [`Reach::Far`], 3
/// rejected. [`Candidate::to_header_bytes`] leaves them clear, its kinds
/// being under 64.
const REACH_SHIFT: u32 = 6;

/// The 2-byte selector that opens a `Method::Lz` payload: `candidate`'s
/// bytes, `kind` carrying `reach` in its top two bits.
fn selector(candidate: Candidate, reach: Reach) -> [u8; SELECTOR_LEN] {
    let [kind, param] = candidate.to_header_bytes();
    [kind | (reach as u8) << REACH_SHIFT, param]
}

/// Splits a `Method::Lz` payload into the filter [`Candidate`] and the
/// [`Reach`] its 2-byte selector names, and the rest, which [`read_header`]
/// expects.
///
/// # Errors
///
/// Returns [`Error::Truncated`] if `payload` is shorter than the selector,
/// [`Error::Corrupt`] if the selector names no [`Candidate`] or reach code
/// 3, which names no [`Reach`].
pub(crate) fn split_selector(payload: &[u8]) -> Result<(Candidate, Reach, &[u8]), Error> {
    let (&[kind, param], rest) = payload.split_first_chunk().ok_or(Error::Truncated)?;
    let reach = match kind >> REACH_SHIFT {
        0 => Reach::Standard,
        1 => Reach::Wide,
        2 => Reach::Far,
        _ => return Err(Error::Corrupt),
    };
    let filter_kind = kind & ((1 << REACH_SHIFT) - 1);
    let candidate = Candidate::from_header_bytes([filter_kind, param]).ok_or(Error::Corrupt)?;
    Ok((candidate, reach, rest))
}

/// The five fields of an `Lz` payload's header, before the streams.
struct TokenHeader {
    declared_len: u32,
    token_count: u32,
    /// Bytes of the raw bit stream, right before the literal stream.
    raw_len: u64,
    /// Bytes of the literal stream, the tail of the coded bytes.
    literal_len: u64,
    /// Bytes after the header: the token stream, the raw bit stream, then
    /// the literal stream.
    coded_len: u64,
}

/// Reads the [`TOKEN_HEADER_LEN`]-byte header off the front of `rest` (a
/// payload past its filter selector), returning it and the bytes after it.
fn split_token_header(rest: &[u8]) -> Result<(TokenHeader, &[u8]), Error> {
    let (&declared_len, rest) = rest.split_first_chunk().ok_or(Error::Truncated)?;
    let (&token_count, rest) = rest.split_first_chunk().ok_or(Error::Truncated)?;
    let (&raw_len, rest) = rest.split_first_chunk().ok_or(Error::Truncated)?;
    let (&literal_len, rest) = rest.split_first_chunk().ok_or(Error::Truncated)?;
    let (&coded_len, rest) = rest.split_first_chunk().ok_or(Error::Truncated)?;
    let header = TokenHeader {
        declared_len: u32::from_le_bytes(declared_len),
        token_count: u32::from_le_bytes(token_count),
        raw_len: u64::from_le_bytes(raw_len),
        literal_len: u64::from_le_bytes(literal_len),
        coded_len: u64::from_le_bytes(coded_len),
    };
    Ok((header, rest))
}

/// What a frame's framing needs of a coded payload, `Method::Lz` or
/// `Method::Cm`, without decoding it: how many bytes it spans and how many it
/// decodes to.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Extent {
    /// Bytes the payload spans: selector, header and range-coded stream.
    pub(crate) payload_len: usize,
    /// What the payload decodes to: the declared length of the filtered
    /// bytes, put through the selector's [`Candidate::output_len`].
    pub(crate) output_len: u64,
}

/// Bytes at the front of a `Method::Lz` payload that [`declared_extent`]
/// reads: the selector and the header, before the range-coded stream.
pub(crate) const EXTENT_PREFIX_LEN: usize = SELECTOR_LEN + TOKEN_HEADER_LEN;

/// The [`Extent`] the first [`EXTENT_PREFIX_LEN`] bytes of a `Method::Lz`
/// payload declare, whatever follows them: reads the selector and header
/// and trusts nothing else, so it costs no decode work and no allocation,
/// and a reader that has not yet seen the stream can learn how long it is.
///
/// # Errors
///
/// [`Error::Truncated`] if `bytes` is shorter than the header or the
/// declared stream length overflows `usize`; [`Error::Corrupt`] if the
/// selector names no [`Candidate`].
pub(crate) fn declared_extent(bytes: &[u8]) -> Result<Extent, Error> {
    let (candidate, _, rest) = split_selector(bytes)?;
    let (header, _) = split_token_header(rest)?;
    let coded_len = usize::try_from(header.coded_len).map_err(|_| Error::Truncated)?;
    Ok(Extent {
        payload_len: EXTENT_PREFIX_LEN
            .checked_add(coded_len)
            .ok_or(Error::Truncated)?,
        output_len: candidate.output_len(header.declared_len),
    })
}

/// A `Method::Lz` payload past its selector, split by [`read_header`].
struct Coded<'a> {
    declared_len: usize,
    token_count: u32,
    /// The token stream, read by [`BinaryDecoder`].
    tokens: &'a [u8],
    /// The raw bit stream, read by [`BitReader`]; empty in a frame whose
    /// tokens carry no raw bit.
    raw: &'a [u8],
    /// The literal stream, read by [`BinaryDecoder`]; empty in a frame
    /// that codes no literal.
    literals: &'a [u8],
}

/// Splits `payload` into its declared length, token count, token stream,
/// raw bit stream and literal stream, rejecting a frame whose output
/// ([`Candidate::output_len`] of the declared length) is past `max_len`
/// (clamped to [`MAX_DECODED_LEN`]) before any allocation or decode work.
/// The streams are exactly the bytes the coded length names: `payload` is
/// one frame's, so a payload with bytes past them is corrupt.
///
/// # Errors
///
/// Returns [`Error::Truncated`] if `payload` is shorter than the
/// [`TOKEN_HEADER_LEN`]-byte header or than the streams it declares,
/// [`Error::TooLarge`] if the output exceeds the clamped `max_len`,
/// [`Error::Corrupt`] if bytes follow the streams or the raw bit and
/// literal streams together are declared longer than the coded bytes they
/// are the tail of.
fn read_header(payload: &[u8], max_len: u32, candidate: Candidate) -> Result<Coded<'_>, Error> {
    let max_len = max_len.min(MAX_DECODED_LEN);
    let (header, coded) = split_token_header(payload)?;
    let output_len = candidate.output_len(header.declared_len);
    Error::ensure_within(output_len, max_len)?;
    ensure_coded_len(coded, header.coded_len)?;
    let (rest, literals) = split_tail(coded, header.literal_len)?;
    let (tokens, raw) = split_tail(rest, header.raw_len)?;
    Ok(Coded {
        declared_len: header.declared_len as usize,
        token_count: header.token_count,
        tokens,
        raw,
        literals,
    })
}

/// Splits the last `len` bytes off `bytes`: a stream length from the header
/// is compared with the bytes present, never used as a size, so a length
/// past them is [`Error::Corrupt`] however large.
fn split_tail(bytes: &[u8], len: u64) -> Result<(&[u8], &[u8]), Error> {
    let len = usize::try_from(len).map_err(|_| Error::Corrupt)?;
    let at = bytes.len().checked_sub(len).ok_or(Error::Corrupt)?;
    Ok(bytes.split_at(at))
}

/// Checks that `stream`, the bytes of one frame's payload past its header,
/// is exactly the `coded_len` bytes the header declares: the rule a
/// `Method::Lz` and a `Method::Cm` payload share.
///
/// # Errors
///
/// [`Error::Truncated`] if `stream` is shorter, [`Error::Corrupt`] if bytes
/// follow it.
pub(crate) fn ensure_coded_len(stream: &[u8], coded_len: u64) -> Result<(), Error> {
    match (stream.len() as u64).cmp(&coded_len) {
        std::cmp::Ordering::Less => Err(Error::Truncated),
        std::cmp::Ordering::Equal => Ok(()),
        std::cmp::Ordering::Greater => Err(Error::Corrupt),
    }
}

/// Rejects a token whose declared size would grow `output` past
/// `declared_len`: `docs/format/SPEC.md`'s allocation-bound invariant,
/// checked before every write rather than trusted from the header.
fn ensure_room(output_len: usize, additional: usize, declared_len: usize) -> Result<(), Error> {
    match output_len.checked_add(additional) {
        Some(total) if total <= declared_len => Ok(()),
        _ => Err(Error::Corrupt),
    }
}

/// Rejects a match distance past the frame's declared [`Reach`].
/// [`decode_offset`] can return distances up to `2^offset_buckets - 1`,
/// the top bucket plus its residual bits: [`lz::WIDE_WINDOW`] for a
/// [`Reach::Standard`] or [`Reach::Wide`] frame, [`lz::FAR_WINDOW`] for a
/// [`Reach::Far`] one. A [`Reach::Standard`] frame's encoder never searches
/// past `WINDOW`, so a wider distance there is adversarial, and rejecting it
/// here, before it ever reaches `RepCache`, keeps every cached rep distance
/// within the reach too, so this is the only place that needs the check.
fn ensure_within_window(distance: NonZeroU32, reach: Reach) -> Result<(), Error> {
    if distance.get() as usize > reach.window() {
        Err(Error::Corrupt)
    } else {
        Ok(())
    }
}

/// Copies `len` bytes to the end of `output` from `distance` bytes before
/// its current end, the bytes `len` pushes of `output[output.len() -
/// distance]` would append: a distance shorter than `len` (a run, not a
/// disjoint repeat) repeats the source, each copied byte visible to later
/// reads in the same call. It appends by chunk, not by byte.
///
/// Returns [`Error::Corrupt`], never panics, when `distance` reaches before
/// the start of `output`: this runs on a token stream decoded from an
/// adversarial bitstream (`rust-craft` skill, panic-discipline: decode-path
/// input is never trusted). [`lz::replay`], whose tokens [`lz::parse_optimal`]
/// just produced, calls it too and treats that error as a bug.
pub(crate) fn copy_checked(
    output: &mut Vec<u8>,
    len: u32,
    distance: NonZeroU32,
) -> Result<(), Error> {
    let distance = distance.get() as usize;
    let start = output.len().checked_sub(distance).ok_or(Error::Corrupt)?;
    let mut remaining = len as usize;
    while remaining > 0 {
        // `output[start..]` repeats with period `distance`, and every chunk
        // before this one appended a whole number of periods: the first
        // `distance` bytes, then each chunk as long as everything from
        // `start` on, doubling. So the bytes from `start` are the ones a
        // byte-at-a-time copy would read next, and none of them is past
        // the end (`start + chunk <= output.len()`).
        let chunk = remaining.min(output.len() - start);
        output.extend_from_within(start..start + chunk);
        remaining -= chunk;
    }
    Ok(())
}

/// Where a decoded token's literal byte and match/rep copy land: real
/// output for [`decode`]'s [`VecSink`], undone-and-written-immediately
/// output for [`decode_to_writer`]'s `StreamingSink`. The two
/// walks must decode the same flag/length/offset/slot symbols, in the same
/// order, off the same token stream, or one silently drifts from what the
/// other produces; routing both through [`decode_tokens`] makes that a
/// single piece of code instead of two loops kept in sync by hand, mirroring
/// [`EncodeSink`]/[`walk_tokens`] on the encode side.
trait DecodeSink {
    /// Widens with every accepted output byte, checked against
    /// `declared_len` before decoding one more.
    type Err: From<Error>;

    /// Bytes produced so far, for [`ensure_room`]'s bound.
    fn len(&self) -> usize;

    /// Decodes and applies one literal byte at `context`.
    fn literal(
        &mut self,
        models: &mut Models,
        literals: &mut BinaryDecoder<'_>,
        context: Context,
    ) -> Result<u8, Self::Err>;

    /// Applies an already-decoded `len`-byte copy from `distance` bytes
    /// back, returning the context after it.
    fn copy(
        &mut self,
        len: u32,
        distance: NonZeroU32,
        context: Context,
    ) -> Result<Context, Self::Err>;
}

/// Rejects a decoded bucket symbol past its alphabet: a tree has more
/// leaves than the alphabet it codes ([`TREE_NODES`]), so a corrupt stream
/// can name a bucket the encoder never writes.
fn ensure_bucket(b: usize, alphabet: usize) -> Result<usize, Error> {
    if b < alphabet {
        Ok(b)
    } else {
        Err(Error::Corrupt)
    }
}

/// Decodes a copy token's length: the bucket symbol through
/// the tree [`length_models`] selects by `kind`, the residual bits below it
/// through the [`ResidualTree`] beside that tree and `raw`. Mirrors
/// [`EncodeSink::length`].
///
/// # Errors
///
/// [`Error::Corrupt`] if the bucket is past [`lz::LENGTH_BUCKETS`].
fn decode_length(
    models: &mut Models,
    tokens: &mut BinaryDecoder<'_>,
    raw: &mut BitReader,
    kind: CopyKind,
) -> Result<u32, Error> {
    let (bucket, residual) = length_models(models, kind);
    let b = ensure_bucket(bucket.decode_tree(tokens, 0), lz::LENGTH_BUCKETS)?;
    Ok(residual.decode(tokens, raw, b))
}

/// Decodes a match's distance: the bucket symbol through whichever of
/// [`Models::offset_len`]'s [`OFFSET_LEN_STATES`] trees [`offset_len_state`]
/// of the already-decoded `len` selects, then the residual bits off `raw`,
/// as `(1 << bucket) | residual_bits`, so never zero. Mirrors
/// [`EncodeSink::offset`]. Never panics on adversarial input:
/// [`Decisions::decode_tree`] and [`BitReader::read`] are both panic-free on
/// any input (see their own docs), and the shift is bounded by the checked
/// bucket, below `reach`'s [`Reach::offset_buckets`].
///
/// # Errors
///
/// [`Error::Corrupt`] if the bucket is past `reach`'s alphabet.
fn decode_offset(
    models: &mut Models,
    tokens: &mut BinaryDecoder<'_>,
    raw: &mut BitReader,
    len: u32,
    reach: Reach,
) -> Result<u32, Error> {
    let b = models.offset_len.decode_tree(tokens, offset_base(len));
    let bits = bucket_bits(ensure_bucket(b, reach.offset_buckets())?);
    Ok((1u32 << bits) | raw.read(bits))
}

/// The shared skeleton behind [`decode`] and [`decode_to_writer`]:
/// decodes `coded`'s tokens in coding order with fresh
/// models and rep cache, routing every literal byte and copy through `sink`,
/// and advancing the literal-model context and the rep cache exactly as
/// [`decode`] and [`decode_to_writer`] both require. See [`DecodeSink`]'s
/// docs for why this exists.
fn decode_tokens<S: DecodeSink>(
    coded: &Coded<'_>,
    reach: Reach,
    sink: &mut S,
) -> Result<(), S::Err> {
    let Coded {
        declared_len,
        token_count,
        tokens,
        raw,
        literals,
    } = *coded;
    let mut tokens = BinaryDecoder::new(tokens);
    let mut raw = BitReader::new(raw);
    let mut literals = BinaryDecoder::new(literals);
    let mut models = Models::try_new().map_err(Error::from)?;
    let mut reps = RepCache::initial();
    let mut context = Context::default();
    for _ in 0..token_count {
        let flag_table = usize::from(context.after_copy);
        let flag = models
            .flag
            .decode_unary(&mut tokens, flag_base(flag_table), FLAG_MAX);
        match FlagKind::from_index(flag) {
            FlagKind::Literal => {
                ensure_room(sink.len(), 1, declared_len)?;
                let byte = sink.literal(&mut models, &mut literals, context)?;
                context = context.after_literal(byte);
            }
            FlagKind::Match => {
                let len = decode_length(&mut models, &mut tokens, &mut raw, CopyKind::Match)?;
                let distance = decode_offset(&mut models, &mut tokens, &mut raw, len, reach)?;
                let distance =
                    NonZeroU32::new(distance).expect("decode_offset's result is always >= 1");
                ensure_within_window(distance, reach)?;
                ensure_room(sink.len(), len as usize, declared_len)?;
                context = sink.copy(len, distance, context)?;
                reps.push_front(distance);
            }
            FlagKind::Rep => {
                // RepSlot::from_index documents why models.slot's decode
                // is safe to feed it directly.
                let slot = RepSlot::from_index(models.slot.decode_unary(&mut tokens, 0, SLOT_MAX));
                let len = decode_length(&mut models, &mut tokens, &mut raw, CopyKind::Rep)?;
                let distance = reps.get(slot);
                ensure_room(sink.len(), len as usize, declared_len)?;
                context = sink.copy(len, distance, context)?;
                reps.promote(slot);
            }
        }
    }
    Ok(())
}

/// [`DecodeSink`] for [`decode`]'s whole-buffer path: a literal byte is
/// pushed onto `output`, and a copy replays [`copy_checked`] over what
/// `output` already holds.
struct VecSink<'a> {
    output: &'a mut Vec<u8>,
}

impl DecodeSink for VecSink<'_> {
    type Err = Error;

    fn len(&self) -> usize {
        self.output.len()
    }

    fn literal(
        &mut self,
        models: &mut Models,
        literals: &mut BinaryDecoder<'_>,
        context: Context,
    ) -> Result<u8, Error> {
        let byte = models.bit_mix.walk(context, |_, probability_of_one| {
            literals.decode(probability_of_one)
        });
        self.output.push(byte);
        Ok(byte)
    }

    fn copy(&mut self, len: u32, distance: NonZeroU32, context: Context) -> Result<Context, Error> {
        copy_checked(self.output, len, distance)?;
        Ok(context.after_copy(&self.output[self.output.len() - len as usize..]))
    }
}

/// Decodes a payload produced by [`encode`] back into the original bytes.
///
/// Bounds decode work and allocation to the frame's declared length
/// (`docs/format/SPEC.md`, `rust-craft` skill's allocation-discipline):
/// `output` is reserved fallibly and exactly once, up front, to
/// `declared_len` (`try_with_capacity`, so a real allocator failure is
/// [`Error::OutOfMemory`], not an abort), and every token is rejected the
/// moment it would grow `output` past that length. A payload lying about the
/// declared length or the token count therefore cannot cost more work or
/// memory than the length it declared allows. `max_len` bounds what it may
/// declare, clamped to [`MAX_DECODED_LEN`] whatever the caller passes:
/// [`crate::decompress_bounded`] clamps too, so the clamp here covers other
/// callers of this `#[doc(hidden)]` `pub` function. See [`MAX_DECODED_LEN`]'s
/// docs for why a fixed ceiling, not a ratio against the payload's own size,
/// is the sound bound.
///
/// Every literal decodes through [`BitMix`] off the frame's literal stream,
/// whatever its filter (see the module docs' "Payload layout").
/// `payload` is a `Method::Lz` payload of the current
/// `FORMAT_VERSION`: [`crate::decompress`] rejects any other version before
/// calling this.
///
/// # Errors
///
/// - [`Error::Truncated`] if `payload` is shorter than the filter selector,
///   the header, or the stream the header declares.
/// - [`Error::TooLarge`] if the frame's output ([`Candidate::output_len`] of
///   the declared length) exceeds `max_len`, checked before any allocation
///   or decode work.
/// - [`Error::OutOfMemory`] if the allocator cannot satisfy `output`'s
///   reservation, one of the model's fixed-size tables, or (for
///   [`Candidate::Delta`], [`Candidate::Bcj`], [`Candidate::Transpose`],
///   [`Candidate::Base64`], [`Candidate::Reverse`] and
///   [`Candidate::ReverseDelta`]) the filter's undo buffer.
/// - [`Error::Corrupt`] if the filter selector names no [`Candidate`]; bytes
///   follow the stream; a match distance exceeds the frame's [`Reach`] (the
///   encoder's match finder never searches past it, so a wider one is never
///   legitimate, and left unrejected would force the decoder to retain
///   output far past what any real bitstream needs, `research/JOURNAL.md`
///   M4); a match or rep distance reaches before the start of decoded
///   output; a token would grow decoded output past the declared length; or
///   the final decoded length differs from it.
///
/// # Panics
///
/// Never, on any `payload`.
pub fn decode(payload: &[u8], max_len: u32) -> Result<Vec<u8>, Error> {
    let (candidate, reach, payload) = split_selector(payload)?;
    let coded = read_header(payload, max_len, candidate)?;
    let declared_len = coded.declared_len;

    // Reserved fallibly and exactly up front, not left to grow through
    // `push`/`extend`'s doubling: `declared_len` is already bounded above,
    // so nothing past this point ever asks `output` to grow past what it
    // holds here, and `try_reserve_exact` turns a real allocator failure
    // into `Error::OutOfMemory` instead of the process aborting through
    // `push`'s infallible growth path (hard rule 2, torture-swept by
    // `tests/torture.rs`, #453).
    let mut output: Vec<u8> = try_with_capacity(declared_len)?;

    let mut sink = VecSink {
        output: &mut output,
    };
    decode_tokens(&coded, reach, &mut sink)?;

    if output.len() != declared_len {
        return Err(Error::Corrupt);
    }
    undo_filter(candidate, output)
}

/// A stream's decoded bytes by the token class that wrote them: the
/// per-byte-class split charter #1922 prices a literal coder and a token
/// coder against (issue #1930, `research/JOURNAL.md` S2-R43).
///
/// A [`crate::Method::Lz`] frame's counts are of the filtered stream its
/// tokens write, so `literals + copied` is its declared length, which
/// differs from its output length only under a filter that changes length
/// ([`Candidate::Base64`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ByteClasses {
    /// Bytes coded as literal tokens, one byte each.
    pub literals: u64,
    /// Match and rep tokens.
    pub copies: u64,
    /// Bytes the copies write.
    pub copied: u64,
    /// Output bytes of [`crate::Method::Stored`] and [`crate::Method::Cm`]
    /// frames, which code no tokens.
    pub untokened: u64,
}

/// Every frame of `input`, as [`crate::decompress`] reads it, counted into
/// [`ByteClasses`]. A [`crate::Method::Lz`] frame runs [`decode`]'s token
/// loop through a counting sink, and its output is dropped once its length is
/// checked, so memory is one frame's declared length, bounded by
/// [`MAX_DECODED_LEN`]; no filter is undone. Other frames are counted from
/// their headers and never decoded.
///
/// # Errors
///
/// An [`Error`] wherever [`crate::decompress`] would return one on the
/// frames it reaches, except a [`crate::Method::Cm`] frame's payload, which
/// is not decoded, a filter undo, which is not run, and the stream budget,
/// which is not applied: each frame is bounded alone by [`MAX_DECODED_LEN`],
/// so frames that together declare more return their counts and not
/// [`Error::TooLarge`].
///
/// # Panics
///
/// Never, on any `input`.
pub fn byte_classes(input: &[u8]) -> Result<ByteClasses, Error> {
    let mut classes = ByteClasses::default();
    for frame in crate::Frames::new(input) {
        let frame = frame?;
        match frame.method {
            crate::Method::Lz => count_tokens(frame.payload, &mut classes)?,
            crate::Method::Stored | crate::Method::Cm => classes.untokened += frame.output_len,
        }
    }
    Ok(classes)
}

/// [`decode`] up to its length check, through [`Counted`], adding one
/// [`crate::Method::Lz`] payload's tokens to `classes`.
fn count_tokens(payload: &[u8], classes: &mut ByteClasses) -> Result<(), Error> {
    let (candidate, reach, payload) = split_selector(payload)?;
    let coded = read_header(payload, MAX_DECODED_LEN, candidate)?;
    let declared_len = coded.declared_len;
    let mut output: Vec<u8> = try_with_capacity(declared_len)?;
    let mut sink = Counted {
        inner: VecSink {
            output: &mut output,
        },
        classes,
    };
    decode_tokens(&coded, reach, &mut sink)?;
    if output.len() != declared_len {
        return Err(Error::Corrupt);
    }
    Ok(())
}

/// [`DecodeSink`] that runs `inner` and counts each token into `classes`,
/// for [`byte_classes`]. [`decode`] and [`decode_to_writer`] run their sinks
/// bare, so the count costs their token loop nothing.
struct Counted<'c, S> {
    inner: S,
    classes: &'c mut ByteClasses,
}

impl<S: DecodeSink> DecodeSink for Counted<'_, S> {
    type Err = S::Err;

    fn len(&self) -> usize {
        self.inner.len()
    }

    fn literal(
        &mut self,
        models: &mut Models,
        literals: &mut BinaryDecoder<'_>,
        context: Context,
    ) -> Result<u8, S::Err> {
        let byte = self.inner.literal(models, literals, context)?;
        self.classes.literals += 1;
        Ok(byte)
    }

    fn copy(
        &mut self,
        len: u32,
        distance: NonZeroU32,
        context: Context,
    ) -> Result<Context, S::Err> {
        let context = self.inner.copy(len, distance, context)?;
        self.classes.copies += 1;
        self.classes.copied += u64::from(len);
        Ok(context)
    }
}

/// Streaming counterpart to [`decode`], reached only through
/// [`crate::decompress_to_writer`].
///
/// A candidate [`StreamUndo`] has a variant for (`Identity`, `Delta`, `Bcj`)
/// undoes the LZ token stream one filtered byte at a time as it is produced,
/// so it bounds resident memory to the frame's [`Reach::window`] via [`lz::Window`]
/// regardless of `declared_len` (`research/JOURNAL.md`
/// S1-P7/S2-D5/S2-A74, ROADMAP M4's bounded-memory decode guarantee). The
/// rest need their filter undone over the complete buffer, so they take
/// [`decode`]'s whole-buffer path and one bulk write: `Transpose` scatters
/// across the whole buffer (`research/JOURNAL.md` S2-D4), `Base64` has no
/// per-byte undo, `Reverse` and `ReverseDelta` emit the last byte first.
///
/// # Errors
///
/// [`crate::WriteError::Decode`] for the same errors [`decode`] itself
/// would return; [`crate::WriteError::Io`] for whatever `writer`'s own
/// `write_all` returns. Neither boxes its payload through
/// `std::io::Error::other` (issue #479): both are plain enum
/// construction.
pub(crate) fn decode_to_writer<W: std::io::Write>(
    payload: &[u8],
    max_len: u32,
    writer: &mut W,
) -> Result<(), crate::WriteError> {
    let (candidate, reach, filtered_payload) = split_selector(payload)?;
    let Some(streaming) = candidate.streaming() else {
        writer.write_all(&decode(payload, max_len)?)?;
        return Ok(());
    };
    let mut undo = match streaming {
        Streaming::Identity => StreamUndo::Identity,
        Streaming::Delta(stride) => {
            StreamUndo::Delta(filters::delta::Undo::try_new(stride).map_err(Error::from)?)
        }
        Streaming::Bcj => StreamUndo::Bcj(filters::bcj::Undo::try_new().map_err(Error::from)?),
    };
    let coded = read_header(filtered_payload, max_len, candidate)?;

    let mut window = lz::Window::try_new(reach, coded.declared_len).map_err(Error::from)?;

    let mut sink = StreamingSink {
        window: &mut window,
        undo: &mut undo,
        writer: &mut *writer,
    };
    decode_tokens(&coded, reach, &mut sink)?;

    undo.finish(writer)?;

    if window.written_len() != coded.declared_len {
        return Err(Error::Corrupt.into());
    }
    Ok(())
}

/// Per-byte filter undo for [`decode_to_writer`], one variant per
/// [`filters::select::Candidate`] this function's caller streams.
enum StreamUndo {
    /// `undo_filter` is the identity transform: pass the byte through.
    Identity,
    /// `undo_filter` is [`filters::delta::decode`]; undone one byte at a
    /// time by [`filters::delta::Undo`].
    Delta(filters::delta::Undo),
    /// `undo_filter` is [`filters::bcj::decode`]; undone one filtered byte
    /// at a time by [`filters::bcj::Undo`], which may buffer a few bytes
    /// before a call resolves any output (see its own docs).
    Bcj(filters::bcj::Undo),
}

/// Raw bytes [`StreamUndo::apply`] undoes a [`StreamUndo::Delta`] run into
/// before each write.
const UNDO_CHUNK: usize = 256;

impl StreamUndo {
    /// Undoes `filtered`, the next filtered bytes in stream order, writing
    /// whatever they resolve to `writer` immediately (for [`Self::Bcj`],
    /// fewer while it is still buffering a candidate instruction; exactly
    /// `filtered.len()` otherwise).
    fn apply<W: std::io::Write>(&mut self, filtered: &[u8], writer: &mut W) -> std::io::Result<()> {
        match self {
            Self::Identity => writer.write_all(filtered),
            Self::Delta(undo) => {
                let mut raw = [0; UNDO_CHUNK];
                for chunk in filtered.chunks(UNDO_CHUNK) {
                    for (out, &byte) in raw.iter_mut().zip(chunk) {
                        *out = undo.apply(byte);
                    }
                    writer.write_all(&raw[..chunk.len()])?;
                }
                Ok(())
            }
            Self::Bcj(undo) => filtered
                .iter()
                .try_for_each(|&byte| writer.write_all(undo.apply(byte).as_slice())),
        }
    }

    /// Flushes any bytes an undo step is still buffering at end of stream.
    /// A no-op for [`Self::Identity`]/[`Self::Delta`], which never buffer;
    /// [`Self::Bcj`] may hold up to `INSTRUCTION_LEN - 1` unresolved bytes
    /// ([`filters::bcj::Undo::finish`]).
    fn finish<W: std::io::Write>(&mut self, writer: &mut W) -> std::io::Result<()> {
        if let Self::Bcj(undo) = self {
            writer.write_all(undo.finish().as_slice())?;
        }
        Ok(())
    }
}

/// [`DecodeSink`] for [`decode_to_writer`]'s path: a literal byte (and a
/// copy's replayed bytes) land in `window`, then are undone through `undo`
/// and written to `writer` immediately. `window` holds the *filtered* byte
/// stream throughout: matches and reps reference positions in what the
/// encoder's LZ pass actually saw, which is filtered data (`apply_filter`
/// runs before `encode_tokens`), so only the byte handed to `writer` differs
/// per candidate, never what goes into `window` or `context`.
struct StreamingSink<'a, W: std::io::Write> {
    window: &'a mut lz::Window,
    undo: &'a mut StreamUndo,
    writer: &'a mut W,
}

impl<W: std::io::Write> DecodeSink for StreamingSink<'_, W> {
    type Err = crate::WriteError;

    fn len(&self) -> usize {
        self.window.written_len()
    }

    fn literal(
        &mut self,
        models: &mut Models,
        literals: &mut BinaryDecoder<'_>,
        context: Context,
    ) -> Result<u8, crate::WriteError> {
        let byte = models.bit_mix.walk(context, |_, probability_of_one| {
            literals.decode(probability_of_one)
        });
        self.window.push(byte);
        self.undo.apply(std::slice::from_ref(&byte), self.writer)?;
        Ok(byte)
    }

    /// `context` folds over the *filtered* bytes `window` holds, never
    /// `undo`'s output. One [`Context::after_copy`] per run
    /// [`lz::Window::copy_back`] emits equals [`VecSink::copy`]'s one call
    /// over the whole copy, which is not available here: `window`'s ring
    /// buffer does not hold the copy contiguously when it wraps. A
    /// zero-length copy still validates `distance` against what has been
    /// written ([`copy_checked`]'s rejection) and still marks the context
    /// as after a copy.
    fn copy(
        &mut self,
        len: u32,
        distance: NonZeroU32,
        context: Context,
    ) -> Result<Context, crate::WriteError> {
        let mut context = context.after_copy(&[]);
        let (undo, writer) = (&mut *self.undo, &mut *self.writer);
        self.window
            .copy_back(distance.get() as usize, len as usize, |run| {
                context = context.after_copy(run);
                undo.apply(run, writer).map_err(crate::WriteError::from)
            })?;
        Ok(context)
    }
}

#[cfg(test)]
mod tests;
