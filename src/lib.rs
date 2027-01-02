#![doc(
    html_logo_url = "https://raw.githubusercontent.com/bugabinga/mothergod/main/assets/logo.svg"
)]
#![forbid(unsafe_code)]
//! mothergod: general purpose compression.
//!
//! The library speaks a tiny framed container format. Every frame starts
//! with a magic number, a format version, and a method byte identifying
//! how the payload is encoded: `Stored` (no compression), `Lz`
//! (optimal-parse LZ over adaptive binary decisions, `research/JOURNAL.md`
//! S2-D2), `Cm` (context mixing over every byte, ADR-0079) or `StaticTables`
//! (optimal-parse LZ under entropy tables written ahead of the data,
//! ADR-0095). [`compress`] always picks whichever of the methods its level tries produces the
//! smaller frame.
//!
//! ```
//! let original = b"the quick brown fox jumps over the lazy dog".repeat(100);
//! let frame = mothergod::compress(&original);
//! assert!(frame.len() < original.len());
//! assert_eq!(mothergod::decompress(&frame), Ok(original));
//! ```

// Every `pub` module but `filters`, `read` and `write` is `#[doc(hidden)]`: the
// engine's internals, not a surface downstream crates are meant to call
// (ROADMAP M6). They stay `pub` because `bench`, `fuzz` and `tests` call into
// `cm_path`, `codec`, `coder`, `crc32`, `literal`, `logistic`, `lz` and
// `static_tables`; every other engine module is `pub(crate)`. `filters` is
// documented: S2-A2 judged it "a defensible standalone library surface on
// their own merits"
// (`research/JOURNAL.md`).
// `read` and `write` are the library idiom matrix's front page (ADR-0064,
// #979).
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub(crate) mod bittree;
#[doc(hidden)]
pub mod cm_path;
#[doc(hidden)]
pub mod codec;
#[doc(hidden)]
pub mod coder;
#[doc(hidden)]
pub mod crc32;
pub mod filters;
#[doc(hidden)]
pub mod literal;
#[doc(hidden)]
pub mod logistic;
#[doc(hidden)]
pub mod lz;
pub(crate) mod model;
pub mod read;
pub(crate) mod round;
pub(crate) mod sse;
#[doc(hidden)]
pub mod static_tables;
pub(crate) mod stream_payload;
pub mod write;

/// First bytes of every mothergod frame.
pub const MAGIC: [u8; 4] = *b"MGDC";

/// Container format version written into frames produced by this crate.
///
/// Every bump is a bitstream format change (CLAUDE.md hard rule 5); the
/// history of what each version changed lives in `docs/format/SPEC.md` and
/// the ADRs it cites. This build decodes exactly this version for every
/// method: every earlier version was retired outright, no release having
/// written any of them
/// (`docs/adr/0050-the-decode-forever-promise-starts-at-1-0.md`,
/// `docs/adr/0063-retire-format-versions-1-through-9.md`), and a frame
/// naming any other version is rejected as `UnsupportedVersion` before its
/// payload is read (`tests/golden/` pins the current version's
/// frames).
pub const FORMAT_VERSION: u8 = 31;

/// Payload encoding methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Method {
    /// Payload is a `u64` declared length, then the data verbatim, no
    /// compression.
    Stored = 0,
    /// Optimal-parse LZ tokens, entropy-coded by adaptive flag/length/
    /// offset/rep-slot binary decisions and a context-mixing literal model,
    /// over binary range coders, behind whichever filter
    /// ([`filters::select::Candidate`]) trial-selection found smallest.
    /// See [`codec`] for the payload layout.
    Lz = 1,
    /// Every byte coded through one context-mixing model, a match model
    /// among its inputs and no LZ tokens, over the same range coder, behind
    /// whichever filter trial-selection found smallest; written only at
    /// [`Level::Extreme`] (ADR-0079). See [`cm_path`].
    Cm = 2,
    /// Optimal-parse LZ sequences and literals in blocks, each under Huffman
    /// and tANS tables the encoder counted and wrote ahead of it, behind
    /// whichever filter trial-selection found smallest; written only at
    /// [`Level::Best`] and [`Level::Extreme`] (ADR-0095). See
    /// [`static_tables`] for the stream's layout.
    StaticTables = 3,
}

impl TryFrom<u8> for Method {
    type Error = Error;

    fn try_from(byte: u8) -> Result<Self, Error> {
        match byte {
            0 => Ok(Self::Stored),
            1 => Ok(Self::Lz),
            2 => Ok(Self::Cm),
            3 => Ok(Self::StaticTables),
            other => Err(Error::UnknownMethod(other)),
        }
    }
}

/// How hard the encoder looks for a small frame: the one dial between its
/// speed and its ratio, measured in `research/JOURNAL.md` S2-R37. Every
/// level writes frames any decoder of this version reads: the levels differ
/// in the search and in the methods it tries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Level {
    /// The shortlist's first filter and a greedy parse, nothing tried
    /// twice: the quickest encode.
    Fastest,
    /// The shortlist's first filter and one round of price-driven parsing,
    /// reaching [`lz::Reach::Wide`] on input longer than [`lz::WINDOW`].
    Fast,
    /// A [`Method::StaticTables`] frame under the full parse. A block under
    /// 64 KiB trials every filter the shortlist offers; a longer one codes
    /// the filter whose sample codes smallest (`research/JOURNAL.md`
    /// S2-A231). A block of at most 64 KiB is coded as [`Method::Lz`] too,
    /// with every filter trialled, and the smaller frame kept, because a
    /// short block does not pay for its tables (ADR-0095). What [`compress`]
    /// and [`copy_encode`] write.
    #[default]
    Best,
    /// Every filter the shortlist offers trial-encoded as [`Method::Lz`]
    /// under the full parse, then one reach trial, far past 2 MiB and wide
    /// past 1 MiB (`research/JOURNAL.md` S2-A184); or the
    /// [`Method::StaticTables`] frame [`Level::Best`] codes, or a
    /// [`Method::Cm`] one, when that is strictly smaller: the slowest
    /// encode, and never a longer frame than [`Level::Best`]'s, because it
    /// tries every method that level does (ADR-0095). On a block of 4 MiB or
    /// more, the `Method::Cm` search codes whole only the filters whose
    /// sample of four 256 KiB slices codes within a thousandth of the
    /// smallest (`research/JOURNAL.md` S2-A216). Its output decodes more than
    /// an order of magnitude slower than [`Level::Best`]'s on the held-out
    /// finals, Silesia and Canterbury, whose frontier tables in
    /// `docs/benchmarks/` carry the measured figures (ADR-0079).
    Extreme,
}

/// Errors produced when decoding a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Input ended before the frame was complete: inside the header, short
    /// of the length a [`Method::Stored`] payload or a coded payload's
    /// stream declares, or short of the check value that closes the frame.
    /// Bytes after the last frame of a stream read as the start of one more,
    /// so they are this or [`Error::BadMagic`].
    Truncated,
    /// Input does not start with [`MAGIC`].
    BadMagic,
    /// Frame was written by a newer, incompatible format version.
    UnsupportedVersion(u8),
    /// Method byte does not name a known [`Method`].
    UnknownMethod(u8),
    /// Payload does not decode to a value consistent with itself (a
    /// declared length its content does not match, a match/rep distance
    /// reaching before the start of decoded output, or similar):
    /// adversarial or corrupted input, never a bug in this decoder.
    Corrupt,
    /// The frame's check value does not match its bytes: a bit flipped, or
    /// a byte changed, after [`compress`] wrote it. Reported before any of
    /// the payload is decoded, so a damaged frame writes nothing.
    BadChecksum,
    /// Payload's declared (every coded method) or actual
    /// ([`Method::Stored`]) output length exceeds the bound in effect: [`codec::MAX_DECODED_LEN`]
    /// under [`decompress`], or a caller's own tighter `max_len` under
    /// [`decompress_bounded`]. `max` names whichever bound was actually
    /// violated, since the two can differ. A declared length alone is not
    /// bounded by the bytes that encode it: this format's adaptive models
    /// can make a handful of real payload bytes and a few million
    /// padding-decoded bytes indistinguishable by size, so the only sound
    /// bound is an explicit ceiling, checked before any allocation or
    /// decode work happens (`rust-craft` skill, allocation-discipline).
    TooLarge {
        /// The length that exceeded the bound.
        len: u32,
        /// The bound it exceeded (not always [`codec::MAX_DECODED_LEN`];
        /// see the variant's docs).
        max: u32,
    },
    /// The allocator could not satisfy an allocation partway through
    /// decode: the output buffer (`declared_len` bytes, already checked
    /// against the effective bound), a model's frequency table, or a
    /// filter's undo buffer. Hard rule 2 (`CLAUDE.md`) carves out no
    /// exception for allocator failure: each of those goes through a
    /// fallible reserve so this is an `Err`, not an abort
    /// (`tests/torture.rs`).
    OutOfMemory,
}

impl Error {
    /// `Ok` when `len` is at most `max`, else [`Error::TooLarge`] with `len`
    /// saturated to `u32::MAX`: the one check every output bound runs.
    pub(crate) fn ensure_within(len: u64, max: u32) -> Result<(), Self> {
        if len > u64::from(max) {
            return Err(Self::TooLarge {
                len: u32::try_from(len).unwrap_or(u32::MAX),
                max,
            });
        }
        Ok(())
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Truncated => write!(f, "input ended before the frame was complete"),
            Self::BadMagic => write!(f, "input is not a mothergod frame (bad magic)"),
            Self::UnsupportedVersion(v) => write!(f, "unsupported format version {v}"),
            Self::UnknownMethod(m) => write!(f, "unknown compression method {m}"),
            Self::Corrupt => write!(f, "compressed payload is corrupt"),
            Self::BadChecksum => write!(f, "frame check value does not match its bytes"),
            Self::TooLarge { len, max } => {
                write!(
                    f,
                    "output length {len} exceeds the decoder's bound ({max} bytes)"
                )
            }
            Self::OutOfMemory => write!(f, "allocator could not satisfy a decode allocation"),
        }
    }
}

impl std::error::Error for Error {}

impl From<Error> for std::io::Error {
    /// The [`std::io::ErrorKind`] each variant names, and nothing else:
    /// `io::Error::from(kind)` allocates no payload, where wrapping `err`
    /// through `io::Error::new` would box it and could abort under
    /// allocator pressure, the failure [`WriteError`] exists to avoid
    /// (issue #479). A caller that needs the variant matches on [`Error`]
    /// before converting.
    ///
    /// [`Error::Truncated`] is `UnexpectedEof`, [`Error::OutOfMemory`] is
    /// `OutOfMemory`, and every other variant is `InvalidData`, because the
    /// bytes are what is wrong with them.
    fn from(err: Error) -> Self {
        Self::from(match err {
            Error::Truncated => std::io::ErrorKind::UnexpectedEof,
            Error::OutOfMemory => std::io::ErrorKind::OutOfMemory,
            Error::BadMagic
            | Error::UnsupportedVersion(_)
            | Error::UnknownMethod(_)
            | Error::Corrupt
            | Error::BadChecksum
            | Error::TooLarge { .. } => std::io::ErrorKind::InvalidData,
        })
    }
}

impl From<std::collections::TryReserveError> for Error {
    /// Every fallible allocation on the decode path fails as
    /// [`Error::OutOfMemory`], never a panic (hard rule 2).
    fn from(_: std::collections::TryReserveError) -> Self {
        Self::OutOfMemory
    }
}

/// Error from [`decompress_to_writer`]: either the frame failed to decode
/// ([`Error`], same variants and meaning as [`decompress`]'s) or `writer`
/// itself failed.
///
/// Two owned variants and not a single [`std::io::Error`]: wrapping a decode
/// error through `std::io::Error::other` boxes it twice with no fallible
/// sibling on stable Rust, so *every* decode error, `Truncated` on a two-byte
/// input included, could abort the process under allocator pressure, against
/// hard rule 2 (issue #479). Plain enum construction allocates nothing.
#[derive(Debug)]
pub enum WriteError {
    /// The frame did not decode; see [`Error`] for what each variant means.
    Decode(Error),
    /// `writer` itself failed.
    Io(std::io::Error),
}

impl core::fmt::Display for WriteError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Decode(err) => write!(f, "{err}"),
            Self::Io(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for WriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Decode(err) => Some(err),
            Self::Io(err) => Some(err),
        }
    }
}

impl From<WriteError> for std::io::Error {
    /// A writer's own [`std::io::Error`] comes back as it was; a decode
    /// failure converts as [`Error`] does, so neither arm allocates.
    fn from(err: WriteError) -> Self {
        match err {
            WriteError::Decode(err) => err.into(),
            WriteError::Io(err) => err,
        }
    }
}

impl From<Error> for WriteError {
    fn from(err: Error) -> Self {
        Self::Decode(err)
    }
}

impl From<std::io::Error> for WriteError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

const VERSION_OFFSET: usize = MAGIC.len();
const METHOD_OFFSET: usize = VERSION_OFFSET + 1;
const HEADER_LEN: usize = METHOD_OFFSET + 1;

/// Width of the check value that closes every frame: the CRC-32 of every
/// byte of the frame before it, header included, as a `u32` little-endian
/// (ADR-0068).
const CHECK_LEN: usize = size_of::<u32>();

/// One frame of a stream, split off the front of the bytes that remain.
struct Frame<'a> {
    method: Method,
    /// Exactly the frame's payload: the bytes its method says it spans.
    payload: &'a [u8],
    /// What the frame decodes to, known from its header alone.
    output_len: u64,
}

impl Frame<'_> {
    /// The bytes the frame decodes to, a coded method under
    /// [`codec::MAX_DECODED_LEN`] because the caller's [`Budget`] admitted
    /// the frame against any tighter bound.
    fn decode(&self) -> Result<Vec<u8>, Error> {
        match self.method {
            Method::Stored => Ok(try_vec_from_slice(stored_data(self.payload))?),
            Method::Lz => codec::decode(self.payload, codec::MAX_DECODED_LEN),
            Method::Cm => cm_path::decode_payload(self.payload, codec::MAX_DECODED_LEN),
            Method::StaticTables => {
                static_tables::decode_payload(self.payload, codec::MAX_DECODED_LEN)
            }
        }
    }

    /// Whether the frame's decode outweighs starting a thread for it: a
    /// coded frame of at least [`CONCURRENT_MIN_OUTPUT`] bytes. A `Stored`
    /// frame's decode is one copy.
    fn worth_a_thread(&self) -> bool {
        self.method != Method::Stored && self.output_len >= CONCURRENT_MIN_OUTPUT
    }

    /// Whether [`decompress_to_writer`] may decode the frame whole on a
    /// thread while an earlier frame streams: [`Frame::worth_a_thread`] and
    /// declaring at most [`BLOCK_LEN`], the most [`compress`] puts in one
    /// frame. The cap is what bounds the held output: a hostile frame
    /// declaring up to [`codec::MAX_DECODED_LEN`] streams in its turn
    /// instead.
    fn decodes_ahead(&self) -> bool {
        self.worth_a_thread() && self.output_len <= BLOCK_LEN as u64
    }

    /// Writes the frame's output to `writer` as [`decompress_to_writer`]'s
    /// serial loop does: `Stored` from its payload slice, `Lz` streamed,
    /// `Cm` and `StaticTables` decoded whole and written once.
    fn write_to<W: std::io::Write>(&self, writer: &mut W) -> Result<(), WriteError> {
        match self.method {
            Method::Stored => writer.write_all(stored_data(self.payload))?,
            Method::Lz => codec::decode_to_writer(self.payload, codec::MAX_DECODED_LEN, writer)?,
            Method::Cm | Method::StaticTables => writer.write_all(&self.decode()?)?,
        }
        Ok(())
    }
}

/// Frames of one stream that [`decompress_bounded`] and
/// [`decompress_to_writer`] decode at once at most: four, the cores of the
/// host `research/JOURNAL.md` S2-R56 priced them on.
/// Each decode holds its own model, 127,100 KiB for a `Method::Cm` frame
/// (S2-A212), so four full `-4` frames peak 370,416 KiB above a serial
/// decode, measured on four full 16 MiB frames (S2-A217). A constant,
/// never read from the stream, so no input raises the memory multiple.
/// Public so a published decode rate names the threads behind it from this
/// one source (`mothergod-bench`'s machine line, issue #2271).
pub const MAX_CONCURRENT_DECODES: usize = 4;

/// The least output a coded frame declares for [`decompress_bounded`] to
/// decode it beside others. Below it a stream of small frames, as `cat`
/// makes, would pay a thread's start, about 32 us, for a decode that can
/// take 0.2 us; 64 KiB at the slowest level's decode rate is several
/// milliseconds.
const CONCURRENT_MIN_OUTPUT: u64 = 64 * 1024;

/// Up to [`MAX_CONCURRENT_DECODES`] frames split off a stream, each admitted
/// by its [`Budget`], and how the stream goes on after them.
struct Batch<'a> {
    frames: [Option<Frame<'a>>; MAX_CONCURRENT_DECODES],
    /// `None` when the batch filled and frames may follow; `Some(Ok)` when
    /// the stream ended in it; `Some(Err)` when the next frame failed to
    /// split or was refused by the budget. A serial decode meets that error
    /// only after every earlier frame decoded, so it is reported after the
    /// batch's own decode errors.
    end: Option<Result<(), Error>>,
}

impl<'a> Batch<'a> {
    /// The next batch of `frames`, each admitted by `budget` before any
    /// decode work.
    fn next(frames: &mut Frames<'a>, budget: &mut Budget) -> Self {
        let mut batch = Self {
            frames: [const { None }; MAX_CONCURRENT_DECODES],
            end: None,
        };
        for slot in &mut batch.frames {
            let admitted = frames.next().map(|split| {
                let frame = split?;
                budget.admit(frame.method, frame.output_len)?;
                Ok(frame)
            });
            match admitted {
                Some(Ok(frame)) => *slot = Some(frame),
                Some(Err(err)) => {
                    batch.end = Some(Err(err));
                    break;
                }
                None => {
                    batch.end = Some(Ok(()));
                    break;
                }
            }
        }
        batch
    }

    /// Decodes the batch onto `output`, in frame order, returning the first
    /// error a serial loop would meet. Two or more frames
    /// [`Frame::worth_a_thread`] decode on as many threads, up to the
    /// machine's cores; otherwise the calling thread decodes each in turn and
    /// starts none, so a stream of one frame allocates only what its decode
    /// does (`tests/torture.rs`).
    fn decode_onto(&self, output: &mut Option<Vec<u8>>) -> Result<(), Error> {
        let frames = self.frames.iter().map_while(Option::as_ref);
        let heavy = frames
            .clone()
            .filter(|frame| frame.worth_a_thread())
            .count();
        let cores = || std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        let Some(threads) = decode_threads(heavy, cores) else {
            for frame in frames {
                append(output, frame.decode()?)?;
            }
            return Ok(());
        };
        let decoded: [OnceLock<Result<Vec<u8>, Error>>; MAX_CONCURRENT_DECODES] =
            [const { OnceLock::new() }; MAX_CONCURRENT_DECODES];
        let next = AtomicUsize::new(0);
        let work = || {
            loop {
                // Relaxed: the counter hands out each index once and orders
                // nothing else; the scope's join publishes every slot.
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some((Some(frame), slot)) = self.frames.get(index).zip(decoded.get(index))
                else {
                    break;
                };
                // Empty: its index was handed out once, to this thread.
                let _ = slot.set(frame.decode());
            }
        };
        std::thread::scope(|scope| fan_out(scope, threads, work));
        for (_, slot) in frames.zip(decoded) {
            // Set: the calling thread ran `work` until the counter passed the
            // batch's last frame, every index below it went to a thread that
            // set its slot before taking another, and the scope joined them
            // all; a panic in one resumed on this thread instead.
            let Some(data) = slot.into_inner() else {
                unreachable!("every frame of a batch is decoded before its scope ends")
            };
            append(output, data?)?;
        }
        Ok(())
    }

    /// How many of the batch's frames [`Batch::write_onto`] decodes at once
    /// at most: the first if [`Frame::worth_a_thread`], streaming on the
    /// calling thread, and every later one that [`Frame::decodes_ahead`].
    fn writer_heavy(&self) -> usize {
        let mut frames = self.frames.iter().map_while(Option::as_ref);
        let first = frames.next().is_some_and(Frame::worth_a_thread);
        usize::from(first) + frames.filter(|frame| frame.decodes_ahead()).count()
    }

    /// Writes the batch onto `writer`, in frame order, with the output and
    /// the first error [`decompress_to_writer`]'s serial loop would leave.
    /// When [`decode_threads`] grants two or more threads for
    /// [`Batch::writer_heavy`], the first frame streams on the calling thread
    /// while every later frame that [`Frame::decodes_ahead`] decodes whole on
    /// the others, at most one per core, and each is written in its turn once
    /// the first ends. A frame decoded ahead that failed is written again by
    /// [`Frame::write_to`], so the partial output and the error are the
    /// serial loop's; that costs one more decode of one frame, and only on
    /// the stream's last. Otherwise each frame is written in turn on the
    /// calling thread and none starts.
    fn write_onto<W: std::io::Write>(&self, writer: &mut W) -> Result<(), WriteError> {
        let frames = self.frames.iter().map_while(Option::as_ref);
        let cores = || std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        let Some(threads) = decode_threads(self.writer_heavy(), cores) else {
            for frame in frames {
                frame.write_to(writer)?;
            }
            return Ok(());
        };
        let decoded: [OnceLock<Result<Vec<u8>, Error>>; MAX_CONCURRENT_DECODES] =
            [const { OnceLock::new() }; MAX_CONCURRENT_DECODES];
        // From 1: the first frame is the calling thread's, streamed.
        let next = AtomicUsize::new(1);
        let stop = AtomicBool::new(false);
        let work = || {
            // Relaxed, both: the counter hands out each index once and the
            // flag only saves work; the scope's join publishes every slot.
            while !stop.load(Ordering::Relaxed) {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some((Some(frame), slot)) = self.frames.get(index).zip(decoded.get(index))
                else {
                    break;
                };
                if frame.decodes_ahead() {
                    // Empty: its index was handed out once, to this thread.
                    let _ = slot.set(frame.decode());
                }
            }
        };
        let mut frames = frames.zip(&decoded);
        std::thread::scope(|scope| {
            let helpers = spawn_helpers(scope, threads, work);
            let first = frames
                .next()
                .map_or(Ok(()), |(frame, _)| frame.write_to(writer));
            if first.is_ok() {
                work();
            } else {
                stop.store(true, Ordering::Relaxed);
            }
            for helper in helpers {
                rejoin(helper.join());
            }
            first
        })?;
        for (frame, slot) in frames {
            match slot.get() {
                Some(Ok(data)) => writer.write_all(data)?,
                // Unset only for a frame that does not decode ahead: the
                // first frame wrote, so `stop` stayed clear and `work` ran
                // on this thread until the counter passed the batch.
                Some(Err(_)) | None => frame.write_to(writer)?,
            }
        }
        Ok(())
    }
}

/// Threads [`Batch::decode_onto`] decodes a batch on, given how many of its
/// frames are [`Frame::worth_a_thread`]: one per such frame and at most one
/// per core, or `None`, a serial decode on the calling thread, when that is
/// fewer than two. `Some` is therefore always two or more. `cores` is asked
/// only for two or more such frames, so a stream of one frame makes no call
/// beyond its own decode.
fn decode_threads(heavy: usize, cores: impl FnOnce() -> usize) -> Option<usize> {
    if heavy < 2 {
        return None;
    }
    Some(cores().min(heavy)).filter(|&threads| threads >= 2)
}

/// Appends a frame's decoded `data` to `output`, whose first frame's buffer
/// becomes the output itself.
fn append(output: &mut Option<Vec<u8>>, data: Vec<u8>) -> Result<(), Error> {
    match output {
        None => *output = Some(data),
        Some(output) => {
            output.try_reserve(data.len())?;
            output.extend_from_slice(&data);
        }
    }
    Ok(())
}

/// Width of the declared-length field that opens a [`Method::Stored`]
/// payload: `u64`, not the `u32` an `Lz` payload declares, because
/// [`compress`] stores inputs longer than `u32::MAX` bytes.
const STORED_LEN_BYTES: usize = size_of::<u64>();

/// The frames of a stream, in order, each split off by its header alone:
/// every frame names its own extent (a [`Method::Stored`] payload its data
/// length, a coded payload its coded length), so none is decoded
/// to find where it ends and a hostile length costs no allocation, only
/// the [`Error::Truncated`] of bytes that are not there. A frame is yielded
/// only once its check value matches, so a damaged one costs one pass over
/// its own bytes and no decode work ([`Error::BadChecksum`]). A stream is one
/// or more frames and nothing else: empty input yields [`Error::Truncated`],
/// and bytes after the last frame are not one, so they surface as the next
/// frame's [`Error::Truncated`] or [`Error::BadMagic`]. After an `Err` the
/// iterator is finished.
struct Frames<'a> {
    rest: &'a [u8],
    /// Set once a frame was yielded, so only the empty stream is an error.
    started: bool,
}

impl<'a> Frames<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self {
            rest: input,
            started: false,
        }
    }

    /// Splits one frame off `rest`, its header checked by [`parse_header`]
    /// and its extent read by [`declared_extent`].
    fn split(&mut self) -> Result<Frame<'a>, Error> {
        let (header, tail) = self
            .rest
            .split_first_chunk::<HEADER_LEN>()
            .ok_or(Error::Truncated)?;
        let method = parse_header(*header)?;
        let (payload_len, output_len) = declared_extent(method, tail)?;
        let (checked, rest) = payload_len
            .checked_add(HEADER_LEN + CHECK_LEN)
            .and_then(|len| self.rest.split_at_checked(len))
            .ok_or(Error::Truncated)?;
        let (covered, check) = checked.split_at(HEADER_LEN + payload_len);
        if crc32::crc32(covered).to_le_bytes() != check {
            return Err(Error::BadChecksum);
        }
        self.rest = rest;
        let payload = &covered[HEADER_LEN..];
        Ok(Frame {
            method,
            payload,
            output_len,
        })
    }
}

/// The [`Method`] a frame `header` names, checked against [`MAGIC`] and
/// [`FORMAT_VERSION`]: a frame of every method must name exactly
/// [`FORMAT_VERSION`], the one version this build decodes. A version
/// above it is reported before an unknown method, so a newer build's
/// frame says "unsupported version", not "unknown method".
fn parse_header(header: [u8; HEADER_LEN]) -> Result<Method, Error> {
    if header[..MAGIC.len()] != MAGIC {
        return Err(Error::BadMagic);
    }
    let version = header[VERSION_OFFSET];
    if version > FORMAT_VERSION {
        return Err(Error::UnsupportedVersion(version));
    }
    let method = Method::try_from(header[METHOD_OFFSET])?;
    if version != FORMAT_VERSION {
        return Err(Error::UnsupportedVersion(version));
    }
    Ok(method)
}

/// How many bytes past a frame's header [`declared_extent`] reads for
/// `method`.
fn extent_prefix_len(method: Method) -> usize {
    match method {
        Method::Stored => STORED_LEN_BYTES,
        Method::Lz => codec::EXTENT_PREFIX_LEN,
        Method::Cm | Method::StaticTables => stream_payload::EXTENT_PREFIX_LEN,
    }
}

/// The payload length and output length a frame declares, read from the
/// first [`extent_prefix_len`] bytes of `after_header`, the bytes after its
/// header, and trusting nothing else: a caller that has not read the payload
/// yet learns how much of the input the frame spans, with no allocation and
/// no decode work. That the payload is present is the caller's check, and a
/// bad selector in a prefix cut short is [`Error::Corrupt`], not
/// [`Error::Truncated`], as it is with the whole frame in hand.
fn declared_extent(method: Method, after_header: &[u8]) -> Result<(usize, u64), Error> {
    match method {
        Method::Stored => {
            let declared = u64::from_le_bytes(*after_header.first_chunk().ok_or(Error::Truncated)?);
            let len = usize::try_from(declared).map_err(|_| Error::Truncated)?;
            let payload_len = STORED_LEN_BYTES.checked_add(len).ok_or(Error::Truncated)?;
            Ok((payload_len, declared))
        }
        Method::Lz => under_stored_floor(&codec::declared_extent(after_header)?),
        Method::Cm | Method::StaticTables => {
            under_stored_floor(&stream_payload::declared_extent(after_header)?)
        }
    }
}

/// A coded payload's `extent` as [`declared_extent`] returns it, refused as
/// [`Error::Corrupt`] when it breaks the Stored floor (`docs/format/SPEC.md`,
/// "Invariants"): no conforming encoder writes a coded payload longer than
/// the `Stored` payload of the same output, so a reader that has seen only
/// the header may refuse before it buffers a byte.
fn under_stored_floor(extent: &codec::Extent) -> Result<(usize, u64), Error> {
    if extent.payload_len as u64 > extent.output_len + STORED_LEN_BYTES as u64 {
        return Err(Error::Corrupt);
    }
    Ok((extent.payload_len, extent.output_len))
}

impl<'a> Iterator for Frames<'a> {
    type Item = Result<Frame<'a>, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.started && self.rest.is_empty() {
            return None;
        }
        self.started = true;
        let frame = self.split();
        if frame.is_err() {
            self.rest = &[];
        }
        Some(frame)
    }
}

/// The caller's `max_len` applied across a stream's frames, shared by
/// [`decompress_bounded`] and [`decompress_to_writer`] so the two can't
/// drift on it.
struct Budget {
    /// `Some` only when the caller's `max_len` is strictly tighter than
    /// [`codec::MAX_DECODED_LEN`]: then it caps the stream's total output,
    /// `Stored` frames included. At or above it there is no total cap and
    /// each coded frame stays under [`codec::MAX_DECODED_LEN`], and a
    /// [`Method::Cm`] or [`Method::StaticTables`] frame under
    /// [`cm_path::MAX_OUTPUT_LEN`], the ceilings
    /// their worst-case decode times have been measured against. A
    /// `Stored` frame's length is read from `input`, never spoofable past
    /// what was already loaded, so [`codec::MAX_DECODED_LEN`] buys it no
    /// safety margin, only a compatibility break for large incompressible
    /// input; a stream of such frames is no different.
    cap: Option<u32>,
    /// Whether the output is held in memory (`decompress_bounded`) and not
    /// handed on as it is produced (`decompress_to_writer`). Then the coded
    /// frames' total is capped at [`codec::MAX_DECODED_LEN`] whatever
    /// `max_len` says: a coded frame's output is not bounded by its input
    /// bytes (a 1,440-byte `Lz` frame decodes to 64 MiB), so memory held
    /// across frames would grow without any input-proportional limit.
    collects: bool,
    /// Output admitted so far.
    produced: u64,
    /// Output of coded frames, every method but `Stored`, admitted so far.
    coded_produced: u64,
}

impl Budget {
    fn new(max_len: u32, collects: bool) -> Self {
        Self {
            cap: (max_len < codec::MAX_DECODED_LEN).then_some(max_len),
            collects,
            produced: 0,
            coded_produced: 0,
        }
    }

    /// Admits `frame`'s output against the total caps, before any decode
    /// work (`rust-craft` skill's allocation-discipline).
    fn admit(&mut self, method: Method, output_len: u64) -> Result<(), Error> {
        self.produced = self.produced.saturating_add(output_len);
        if let Some(max) = self.cap {
            Error::ensure_within(self.produced, max)?;
        }
        if self.collects && method != Method::Stored {
            self.coded_produced = self.coded_produced.saturating_add(output_len);
            Error::ensure_within(self.coded_produced, codec::MAX_DECODED_LEN)?;
        }
        Ok(())
    }
}

/// The data of a [`Method::Stored`] frame's `payload`, past its declared
/// length, which [`Frames`] already checked against the bytes present.
fn stored_data(payload: &[u8]) -> &[u8] {
    payload.get(STORED_LEN_BYTES..).unwrap_or_default()
}

/// `-log2(p)`: the Shannon price, in bits, of an outcome of probability `p`.
/// Every pricing path calls this one function, so the ADR-0024
/// `disallowed-methods` exemption for `log2` is stated once.
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "encoder-only: pricing never drives an Encoder or Decoder, so no bitstream depends on libm's last-ulp behavior here; a heuristic that prices differently picks a different valid frame, costing reproducibility, not correctness (ADR-0024 decision 3)"
)]
pub(crate) fn surprisal(p: f64) -> f64 {
    -p.log2()
}

/// An empty `Vec<T>` with room for exactly `n`, or `Err` where
/// `Vec::with_capacity` would abort (hard rule 2, `rust-craft` skill's
/// allocation-discipline, #453); `Vec::try_with_capacity` is unstable.
pub(crate) fn try_with_capacity<T>(n: usize) -> Result<Vec<T>, std::collections::TryReserveError> {
    let mut v = Vec::new();
    v.try_reserve_exact(n)?;
    Ok(v)
}

/// Builds a `Vec<T>` of `n` copies of `value`, `Err` where `vec!` would
/// abort. No `extend_from_within` after [`try_with_capacity`] grows the
/// length past `n`, so none asks the allocator for more than was reserved.
///
/// The fill stores at most one 16 KiB chunk element by element, then
/// memcpys that chunk across the rest, about `n * size_of::<T>() / 16 KiB`
/// copies: under the fuzz build's trace-compares every loop iteration calls
/// into the sanitizer runtime, and a per-element fill of a fresh
/// 2.4M-entry literal table (a model since deleted, issue #2260) cost most
/// of an empty input's execution (#1862). The source stays one cache-sized chunk because a
/// doubling copy's source outgrows the cache and costs release time
/// (`research/JOURNAL.md` S2-R40).
pub(crate) fn try_filled_vec<T: Copy>(
    n: usize,
    value: T,
) -> Result<Vec<T>, std::collections::TryReserveError> {
    let chunk = (16 * 1024 / size_of::<T>().max(1)).max(1);
    let mut v = try_with_capacity(n)?;
    v.resize(n.min(chunk), value);
    while v.len() < n {
        v.extend_from_within(..chunk.min(n - v.len()));
    }
    Ok(v)
}

/// `built`'s value, or an abort if the allocator refused: what `vec!` does,
/// stated once for every `new` that is its `try_new` with no `Err` to return.
pub(crate) fn abort_on_oom<T>(built: Result<T, std::collections::TryReserveError>) -> T {
    built.unwrap_or_else(|_| std::process::abort())
}

/// The value of a joined worker thread, or its panic resumed here: a panic on
/// a thread of an encode is the panic a serial encode raises.
pub(crate) fn rejoin<T>(joined: std::thread::Result<T>) -> T {
    joined.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

/// Runs `work` on up to `threads` threads of `scope`, as [`spawn_helpers`]
/// starts them, and returns every run's value: the caller's first, then each
/// helper's in spawn order.
pub(crate) fn fan_out<'scope, T: Send + 'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    threads: usize,
    work: impl Fn() -> T + Copy + Send + 'scope,
) -> Vec<T> {
    let helpers = spawn_helpers(scope, threads, work);
    let mut values = vec![work()];
    values.extend(helpers.into_iter().map(|helper| rejoin(helper.join())));
    values
}

/// `f` of every item, in the order of `items`, on up to `workers` threads,
/// the calling thread being one: each takes the next item nobody took until
/// none is left, so an item starts no later than any after it.
pub(crate) fn map_ordered<T: Sync, U: Send>(
    items: &[T],
    workers: std::num::NonZeroUsize,
    f: impl Fn(&T) -> U + Sync,
) -> Vec<U> {
    let next = AtomicUsize::new(0);
    let work = || -> Vec<(usize, U)> {
        let mut done = Vec::new();
        // Relaxed: the counter hands out each index once and orders nothing
        // else.
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(index) else {
                break;
            };
            done.push((index, f(item)));
        }
        done
    };
    let threads = workers.get().min(items.len());
    let mut done: Vec<(usize, U)> = std::thread::scope(|scope| fan_out(scope, threads, work))
        .into_iter()
        .flatten()
        .collect();
    done.sort_unstable_by_key(|&(index, _)| index);
    done.into_iter().map(|(_, value)| value).collect()
}

/// Starts `work` on up to `threads - 1` threads of `scope`, the calling
/// thread being the remaining one, and returns their handles in spawn order.
/// A refused spawn (the process is out of threads) is skipped: the work goes
/// to the threads that did start, the caller included.
fn spawn_helpers<'scope, T: Send + 'scope>(
    scope: &'scope std::thread::Scope<'scope, '_>,
    threads: usize,
    work: impl Fn() -> T + Copy + Send + 'scope,
) -> Vec<std::thread::ScopedJoinHandle<'scope, T>> {
    (1..threads)
        .filter_map(|_| std::thread::Builder::new().spawn_scoped(scope, work).ok())
        .collect()
}

/// Fallible `data.to_vec()`: `Err` instead of an abort if the allocator
/// cannot satisfy `data.len()` bytes (#453).
pub(crate) fn try_vec_from_slice(
    data: &[u8],
) -> Result<Vec<u8>, std::collections::TryReserveError> {
    let mut v = try_with_capacity(data.len())?;
    v.extend_from_slice(data);
    Ok(v)
}

/// Assembles a complete frame from `method` and its payload, the
/// concatenation of `parts`, so a large payload is copied once, closed by
/// the check value over everything before it.
fn build_frame(method: Method, parts: &[&[u8]]) -> Vec<u8> {
    let payload_len: usize = parts.iter().map(|part| part.len()).sum();
    let mut frame = Vec::with_capacity(HEADER_LEN + payload_len + CHECK_LEN);
    frame.extend_from_slice(&MAGIC);
    frame.push(FORMAT_VERSION);
    frame.push(method as u8);
    for part in parts {
        frame.extend_from_slice(part);
    }
    frame.extend_from_slice(&crc32::crc32(&frame).to_le_bytes());
    frame
}

/// A complete [`Method::Stored`] frame: the payload is `data`'s length as a
/// little-endian `u64`, then `data` verbatim.
fn build_stored_frame(data: &[u8]) -> Vec<u8> {
    let declared = data.len() as u64;
    build_frame(Method::Stored, &[&declared.to_le_bytes(), data])
}

/// Whether a `candidate_len`-byte encoding beats an `incumbent_len`-byte
/// incumbent in a shortest-wins search. Strict: a tie keeps the
/// incumbent, so search order is a stable tie-break. Shared by
/// [`compress`]'s choice among the methods and every filter-candidate search. The convention is ours;
/// `docs/format/SPEC.md` only bounds the frame from above, which either
/// choice satisfies on a tie.
///
/// Its own unit test is the only one that pins "strictly smaller": every
/// candidate is a valid lossless encoding, so no round-trip or selection
/// test observes which one a tie picks (#390's mutation sweep).
pub(crate) fn candidate_beats_incumbent(candidate_len: usize, incumbent_len: usize) -> bool {
    candidate_len < incumbent_len
}

/// The input bytes one [`compress`] frame covers. The optimal parse holds
/// 21 bytes of state per input byte, so this bounds one block's encode by the
/// block and not by the input length (#1341): 16 MiB of zeros peaks at
/// 364 MiB serially, `mozilla` at the `bench/corpus.toml` pin at 509 MiB
/// (`research/JOURNAL.md` S2-A123, S2-A125). Blocks encoding at once do not
/// add up to a multiple of either; [`write::Encoder`]'s doc and
/// `.github/scripts/memory-check` own that peak. The ratio a block gives up
/// by restarting its models is priced in S2-A116.
///
/// The 21 bytes, by array of the DP pass (`lz::dp_round`):
///
/// | bytes | array | why it is that wide |
/// |---|---|---|
/// | 12 | `parent` | one `Option<Token>` per position: a tag, a length and a distance, walked backward by `reconstruct`, so it cannot be a ring |
/// | 8 | match candidates | one `lz::MatchCandidate` per position, found once before the first round by a match finder of two `u32` tree links a position, freed before `parent` is allocated |
/// | 1 | the input | borrowed, counted because the block holds it |
///
/// `dp` and `cache` are rings of 64 Ki entries, 1.25 MiB whatever the
/// block, because no move reaches more than `MAX_MATCH_LEN` past the
/// position being expanded; they were 8 and 12 bytes per position until
/// S2-A123. The token lists between rounds and the models sit on top and
/// are not per-position constants, which is why
/// real data peaks above zeros (S2-A124).
const BLOCK_LEN: usize = 16 * 1024 * 1024;

const _: () = assert!(
    BLOCK_LEN <= stream_payload::MAX_OUTPUT_LEN as usize,
    "a block's frame stays under the ceiling its decoder enforces"
);

/// Compresses `input` into a self-describing stream of frames.
///
/// Cuts `input` into blocks of 16 MiB, one frame each, so the
/// encoder's memory is bounded by the blocks encoding at once, at most two,
/// and not by the input. Each frame
/// is the one [`Level::Best`] documents and falls back to
/// [`Method::Stored`] whenever that is no smaller (`docs/format/SPEC.md`'s Stored-floor
/// invariant): tiny, incompressible, or already-compressed input. An input
/// longer than [`codec::MAX_DECODED_LEN`] bytes is one [`Method::Stored`]
/// frame, because [`decompress`] caps the coded frames of a stream at that
/// total as [`Error::TooLarge`] and a stream this crate cannot read back is
/// not one it may write.
#[must_use]
pub fn compress(input: &[u8]) -> Vec<u8> {
    compress_level(input, Level::default())
}

/// [`compress`] at `level`: the same blocks and the same fallback to
/// [`Method::Stored`], found by a search as wide as `level` says.
#[must_use]
pub fn compress_level(input: &[u8], level: Level) -> Vec<u8> {
    compress_blocks(input, BLOCK_LEN, level)
}

/// [`compress_level`] with the block length a parameter, so a test cuts at a
/// length it can afford. `block_len` is nonzero.
fn compress_blocks(input: &[u8], block_len: usize, level: Level) -> Vec<u8> {
    if !u32::try_from(input.len()).is_ok_and(|len| len <= codec::MAX_DECODED_LEN) {
        return build_stored_frame(input);
    }
    if input.len() <= block_len {
        return compress_block(input, write::concurrent_encodes(), level);
    }
    let mut encoder = write::Encoder::with_block_len(Vec::new(), block_len, level);
    std::io::Write::write_all(&mut encoder, input).expect("a Vec sink does not fail");
    encoder.finish().expect("a Vec sink does not fail")
}

/// Compresses everything `source` yields into `sink` as a stream of frames,
/// holding at most two blocks of 16 MiB at a time: the encoder's memory
/// follows the blocks and not the input, which [`compress`] cannot offer because it
/// takes the whole input as a slice. The block is not the peak: encoding one
/// needs far more working memory, and a stream of 256 MiB of zeros encodes
/// in under 1 GiB, a bound `.github/scripts/memory-check` asserts weekly and
/// `tests/fit/cli.txt` records as `streaming-memory`. It is
/// [`io::copy`](std::io::copy) into a [`write::Encoder`], which a caller who
/// produces the bytes instead of pulling them uses directly.
///
/// An input of at most [`codec::MAX_DECODED_LEN`] bytes writes the bytes
/// [`compress`] returns. A longer one writes coded frames [`compress`] would
/// store, so its total coded output passes what [`decompress`] and
/// [`decompress_bounded`] hold in memory and they reject it as
/// [`Error::TooLarge`]; [`decompress_to_writer`] carries any length at a
/// `max_len` of [`codec::MAX_DECODED_LEN`] or more.
///
/// # Errors
///
/// The first error `source` or `sink` returns. `sink` then holds the frames
/// of the blocks before the failing one, a stream that decodes to a prefix.
pub fn copy_encode<R: std::io::Read, W: std::io::Write>(source: R, sink: W) -> std::io::Result<()> {
    copy_encode_level(source, sink, Level::default())
}

/// [`copy_encode`] at `level`, with the frames and the errors it documents.
///
/// # Errors
///
/// The first error `source` or `sink` returns, as [`copy_encode`].
pub fn copy_encode_level<R: std::io::Read, W: std::io::Write>(
    source: R,
    sink: W,
    level: Level,
) -> std::io::Result<()> {
    copy_encode_blocks(source, sink, BLOCK_LEN, level)
}

/// [`copy_encode_level`] with the block length a parameter, as
/// [`compress_blocks`] is for [`compress_level`]. `block_len` is nonzero.
fn copy_encode_blocks<R: std::io::Read, W: std::io::Write>(
    mut source: R,
    sink: W,
    block_len: usize,
    level: Level,
) -> std::io::Result<()> {
    let mut encoder = write::Encoder::with_block_len(sink, block_len, level);
    std::io::copy(&mut source, &mut encoder)?;
    encoder.finish().map(drop)
}

/// The longest block [`Level::Best`] also codes as [`Method::Lz`], whose
/// adaptive models need no tables in the frame. Past it the second encode
/// takes more of the time than the default level's encode rate has to spare
/// (`research/JOURNAL.md` S2-A229, ADR-0095). The encoder's alone: a decoder
/// reads the method byte.
const SHORT_BLOCK_LEN: usize = 64 * 1024;

/// One frame for `block`: the smallest coded payload of the methods [`Level`]
/// says `level` tries, a tie to the first, if it is smaller than the block,
/// else [`Method::Stored`]. Up to `workers` threads of one method run at
/// once; the frame is the same for any `workers`.
fn compress_block(block: &[u8], workers: std::num::NonZeroUsize, level: Level) -> Vec<u8> {
    let lz = || (Method::Lz, codec::encode_level(block, workers, level));
    let static_tables = || {
        let body = static_tables::encode_payload(block, workers);
        (Method::StaticTables, body)
    };
    let (method, body) = match level {
        Level::Fastest | Level::Fast => lz(),
        Level::Best if block.len() > SHORT_BLOCK_LEN => static_tables(),
        Level::Best => smaller(lz(), static_tables()),
        // Every method `Best` tries at any length, so this frame is never
        // the longer of the two: a level asked for size does not lose to
        // the default (ADR-0095).
        Level::Extreme => smaller(
            smaller(lz(), static_tables()),
            (Method::Cm, cm_path::encode_payload(block, workers)),
        ),
    };
    if candidate_beats_incumbent(body.len(), block.len()) {
        return build_frame(method, &[&body]);
    }
    build_stored_frame(block)
}

/// The payload of fewer bytes, a tie to `first`.
fn smaller(first: (Method, Vec<u8>), second: (Method, Vec<u8>)) -> (Method, Vec<u8>) {
    if candidate_beats_incumbent(second.1.len(), first.1.len()) {
        second
    } else {
        first
    }
}

/// Decodes a frame produced by [`compress`] back into the original bytes.
/// A stream of frames back to back, as `cat a.mgdc b.mgdc` makes, decodes to
/// their outputs concatenated; bytes that are not a frame after the last
/// one are an error, never dropped (`docs/format/SPEC.md`, "Streams").
///
/// Equivalent to [`decompress_bounded`] with [`codec::MAX_DECODED_LEN`] as
/// the bound, the largest output this decoder's worst-case decode time has
/// been measured against. The coded frames of a stream decode to at most
/// that much in total; a longer stream goes through [`decompress_to_writer`].
///
/// Decode time is bounded by that output times the dearest method's
/// per-byte rate, which is [`Method::Cm`]'s: a few kilobytes of hostile
/// `Cm` frames can cost minutes of CPU. A caller who cannot spend that
/// bounds its output with [`decompress_bounded`]. `hostile_decode` in the
/// bench crate prints the figure for a build (ADR-0090).
///
/// # Errors
///
/// Returns an [`Error`] when `input` is truncated, is not a mothergod
/// frame, uses a version or method this build does not understand, or (for
/// a coded method) is not internally consistent; see [`codec::decode`],
/// [`cm_path::decode_payload`] and [`static_tables::decode_payload`].
pub fn decompress(input: &[u8]) -> Result<Vec<u8>, Error> {
    decompress_bounded(input, codec::MAX_DECODED_LEN)
}

/// Like [`decompress`], but rejects a stream whose total output would exceed
/// `max_len` bytes, checked frame by frame from its header before any
/// allocation or decode work (`rust-craft` skill's allocation-discipline).
/// A coded frame is never allowed past [`codec::MAX_DECODED_LEN`], nor a
/// [`Method::Cm`] or [`Method::StaticTables`] frame past
/// [`cm_path::MAX_OUTPUT_LEN`], whatever `max_len` says: those are the ceilings this decoder's worst-case decode time has
/// been measured against (see their docs), so a
/// caller can tighten the bound for its own memory budget but never loosen
/// it past what has been proven safe. A `max_len` at or above it caps no
/// total of its own, but the coded frames' output together is still held to
/// [`codec::MAX_DECODED_LEN`], because the returned `Vec` is memory and a
/// coded frame's output is not bounded by its input bytes. `Stored` frames
/// add nothing to that total: each is as long as the input it was read from.
///
/// A caller embedding mothergod under a known memory budget (well below
/// [`codec::MAX_DECODED_LEN`]'s 256 MiB) should call this instead of
/// [`decompress`].
///
/// The same `max_len` bounds decode time: output times the dearest
/// method's per-byte rate, [`Method::Cm`]'s, so `max_len` is the lever on
/// both costs (ADR-0090).
///
/// Up to four frames decode at once, one thread each and at most one per
/// core, whenever two or more of them are coded frames declaring at least
/// 64 KiB: the 16 MiB blocks [`compress`] cuts a longer input into decode
/// side by side. Each holds its own model while it runs, so memory peaks at
/// up to four frames' decodes beside the output, about 124 MiB each for
/// [`Method::Cm`]. The output and the error are a serial decode's; a
/// stream of one frame, all an input of up to 16 MiB makes, starts no
/// thread.
///
/// # Errors
///
/// Same as [`decompress`], plus [`Error::TooLarge`] whenever the output so
/// far, with the next frame's, would exceed a `max_len` strictly below
/// [`codec::MAX_DECODED_LEN`] (an explicit opt-in to a smaller memory
/// budget), or the coded frames' declared output lengths together exceed
/// [`codec::MAX_DECODED_LEN`]. `max_len` at or above
/// [`codec::MAX_DECODED_LEN`] never rejects a [`Method::Stored`] frame on
/// size alone: its length is read from `input`, so unlike a coded frame's
/// declared length it cannot be spoofed past the bytes present.
pub fn decompress_bounded(input: &[u8], max_len: u32) -> Result<Vec<u8>, Error> {
    let mut budget = Budget::new(max_len, true);
    let mut frames = Frames::new(input);
    let mut output = None;
    loop {
        let batch = Batch::next(&mut frames, &mut budget);
        batch.decode_onto(&mut output)?;
        if let Some(end) = batch.end {
            end?;
            return output.ok_or(Error::Truncated);
        }
    }
}

/// [`std::io::BufWriter`] for [`decompress_to_writer`], with its buffer built
/// through `try_reserve_exact`: `BufWriter::new` allocates infallibly and
/// would abort under allocator failure (hard rule 2, `tests/torture.rs`).
/// [`codec::decode_to_writer`] writes one filtered byte at a time
/// (`codec::StreamUndo::apply`), so an unbuffered `writer` would take a
/// `write_all` call per byte.
struct TryBufWriter<'w, W: std::io::Write> {
    inner: &'w mut W,
    buf: Vec<u8>,
}

impl<'w, W: std::io::Write> TryBufWriter<'w, W> {
    /// Matches [`std::io::BufWriter`]'s own default buffer size.
    const CAPACITY: usize = 8 * 1024;

    fn try_new(inner: &'w mut W) -> Result<Self, std::collections::TryReserveError> {
        Ok(Self {
            inner,
            buf: try_with_capacity(Self::CAPACITY)?,
        })
    }

    /// Writes out and clears any bytes still buffered, without flushing
    /// `inner` itself (see [`std::io::Write::flush`] for that).
    fn flush_buf(&mut self) -> std::io::Result<()> {
        if !self.buf.is_empty() {
            self.inner.write_all(&self.buf)?;
            self.buf.clear();
        }
        Ok(())
    }
}

impl<W: std::io::Write> std::io::Write for TryBufWriter<'_, W> {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if data.len() > Self::CAPACITY - self.buf.len() {
            self.flush_buf()?;
        }
        if data.len() >= Self::CAPACITY {
            return self.inner.write(data);
        }
        // The flush above guarantees at least `CAPACITY - self.buf.len()`
        // room, and this arm is only reached when `data.len()` is at most
        // that: never grows `buf` past the capacity reserved in `try_new`.
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.flush_buf()?;
        self.inner.flush()
    }
}

impl<W: std::io::Write> Drop for TryBufWriter<'_, W> {
    /// Best-effort flush on drop, matching [`std::io::BufWriter`]'s own
    /// `Drop` impl: a caller that returns through `?` before reaching an
    /// explicit `flush()` call still gets whatever was buffered so far.
    /// Errors are unobservable this late (no `Result` to return them
    /// through) and so are ignored here exactly as `BufWriter` ignores
    /// them.
    fn drop(&mut self) {
        let _ = self.flush_buf();
    }
}

/// Like [`decompress_bounded`], but writes the decoded bytes to `writer`
/// incrementally instead of collecting them into one returned `Vec<u8>`.
/// Same frame-level checks, in the same order, through the same `Frames`
/// and `Budget`.
///
/// A [`Method::Lz`] frame whose encoder picked
/// [`filters::select::Candidate::Identity`], `Delta`, or `Bcj` streams:
/// filters whose undo step runs sequentially with small fixed lookback or
/// lookahead (a no-op, a stride, or a 5-byte call/jmp instruction), so the
/// decoded LZ token stream needs no whole-buffer pass afterward, and
/// `codec::decode_to_writer` bounds memory to the frame's declared
/// [`lz::Reach`] (1 MiB, 2 MiB for a wide frame, 16 MiB for a far one) for
/// any of them regardless of the frame's declared length, and to that
/// length when it is shorter.
/// [`Method::Stored`] writes its payload slice of `input` through the same
/// bounded writer and allocates no decoded buffer, so resident memory is the
/// input plus the write buffer. [`filters::select::Candidate::Transpose`],
/// [`filters::select::Candidate::Base64`],
/// [`filters::select::Candidate::Reverse`] and
/// [`filters::select::Candidate::ReverseDelta`] fall back to a whole-buffer
/// decode followed by one bulk write: no worse than [`decompress_bounded`],
/// just never streamed. So does every [`Method::Cm`] frame, whose model
/// reads the whole output so far, and every [`Method::StaticTables`] one,
/// whose copies may reach the output's start; neither declares more than
/// 16 MiB.
/// [`decodes_incrementally`] tells a caller which case a frame is without
/// decoding it, though this function does not require calling it first.
///
/// Up to four frames decode at once, as under [`decompress_bounded`], but
/// only the first of each four streams. The frames after it that are coded
/// and declare from 64 KiB to 16 MiB of output, the blocks [`compress`]
/// cuts a longer input into, decode whole beside it, one thread each and at
/// most one per core, and are written in order once it ends. That holds up
/// to three such frames' outputs and decode state above the bounds named
/// here: up to 48 MiB of output, plus about 124 MiB of model each for
/// [`Method::Cm`]. A frame declaring more than 16 MiB never decodes ahead,
/// so no input raises that. The bytes written and the error returned are a
/// serial decode's: a frame decoded ahead that failed is decoded again in
/// its turn, so the partial output it leaves is the serial one. A stream of
/// one frame, all an input of up to 16 MiB makes, starts no thread.
///
/// Decode time is bounded by the output times the dearest method's
/// per-byte rate, [`Method::Cm`]'s. A `max_len` at or above
/// [`codec::MAX_DECODED_LEN`] caps no total of coded output, so there the
/// bound is the input's length times the most output a byte of it can buy:
/// a few kilobytes of hostile `Cm` frames cost minutes of CPU, as under
/// [`decompress`], and each further 64 KiB the same again. A tighter
/// `max_len` bounds time as [`decompress_bounded`] does. `hostile_decode`
/// in the bench crate prints the rate for a build (ADR-0090).
///
/// # Errors
///
/// [`WriteError::Decode`] for anything [`decompress_bounded`] would itself
/// return as an `Err`, plus [`Error::OutOfMemory`] if the allocator cannot
/// satisfy the write buffer's own allocation; [`WriteError::Io`] if
/// `writer` itself fails.
pub fn decompress_to_writer<W: std::io::Write>(
    input: &[u8],
    max_len: u32,
    writer: &mut W,
) -> Result<(), WriteError> {
    use std::io::Write as _;

    let mut budget = Budget::new(max_len, false);
    let mut writer = TryBufWriter::try_new(writer).map_err(Error::from)?;
    let mut frames = Frames::new(input);
    loop {
        let batch = Batch::next(&mut frames, &mut budget);
        batch.write_onto(&mut writer)?;
        if let Some(end) = batch.end {
            end?;
            writer.flush()?;
            return Ok(());
        }
    }
}

/// Reports whether every frame of `input` streams under
/// [`decompress_to_writer`] (the filters it lists), without doing any of
/// that decode work itself. The answer is not uniform across frames, hence
/// the check.
///
/// [`Method::Stored`] always answers `true`: there is no filter step, so
/// nothing about a bound on resident memory depends on its content.
/// [`Method::Lz`]'s answer depends on which filter its encoder picked.
/// `Transpose` writes scattered across the *entire* buffer in column-major
/// order, `Base64` has no per-byte undo, and `Reverse` and `ReverseDelta`
/// emit the last byte first, so those need the whole buffer resident.
/// `Candidate::streaming` is the one list of which candidates stream,
/// shared with `decompress_to_writer`'s own dispatch. [`Method::Cm`] and
/// [`Method::StaticTables`] always answer `false`: both read back anywhere in
/// the output.
///
/// # Errors
///
/// Same as [`decompress`]'s header-parsing errors
/// ([`Error::Truncated`], [`Error::BadMagic`], [`Error::UnsupportedVersion`],
/// [`Error::UnknownMethod`]), plus [`Error::BadChecksum`] for a frame whose
/// check value does not match, and [`Error::Corrupt`] when a coded frame's
/// filter selector does not name a real [`filters::select::Candidate`]:
/// everything short of actually decoding the payload.
pub fn decodes_incrementally(input: &[u8]) -> Result<bool, Error> {
    let mut incremental = true;
    for frame in Frames::new(input) {
        let frame = frame?;
        match frame.method {
            Method::Stored => {}
            Method::Lz => {
                let (candidate, _reach, _rest) = codec::split_selector(frame.payload)?;
                incremental &= candidate.streaming().is_some();
            }
            Method::Cm | Method::StaticTables => incremental = false,
        }
    }
    Ok(incremental)
}

/// Shared test-only fixtures multiple modules' test suites had each
/// hand-rolled a copy of.
#[cfg(test)]
pub(crate) mod test_support;

#[cfg(test)]
mod tests;

// Not under Miri: same rationale as `coder.rs`'s `mod proptests` header
// comment (interpretation cost, issue #456).
#[cfg(test)]
#[cfg(not(miri))]
mod proptests;
