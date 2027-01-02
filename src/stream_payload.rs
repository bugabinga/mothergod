//! The payload [`crate::Method::Cm`] and [`crate::Method::StaticTables`]
//! frames share: a filter's selector, two lengths, and one coded stream of
//! the filtered bytes. What the stream is, each method's module says; what
//! surrounds it is stated here once.
//!
//! # Layout
//!
//! ```text
//! offset  size  field
//! 0       2     selector: [kind, param] (`filters::select::Candidate`)
//! 2       4     declared length of the filtered bytes, u32 LE
//! 6       8     coded length: the stream's byte count, u64 LE
//! 14      ...   the stream, of the FILTERED bytes
//! ```

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use crate::codec::{self, Extent, SELECTOR_LEN};
use crate::filters::select::Candidate;
use crate::{Error, fan_out};

/// The most bytes a frame of either method outputs, the block length
/// [`crate::compress`] cuts at, so no frame this crate writes is refused.
/// Both decoders hold the whole output.
pub(crate) const MAX_OUTPUT_LEN: u32 = 16 * 1024 * 1024;

const _: () = assert!(
    MAX_OUTPUT_LEN <= codec::MAX_DECODED_LEN,
    "these frames are coded frames, under the coded frames' ceiling"
);

/// Byte length of a payload's fields between its selector and its stream:
/// the declared length of the filtered bytes, a `u32` as `Method::Lz`'s is,
/// then the coded length, a `u64` for the reason `Method::Lz`'s is.
const LENGTHS_LEN: usize = size_of::<u32>() + size_of::<u64>();

/// Bytes at the front of a payload that [`declared_extent`] reads: the
/// selector and both lengths.
pub(crate) const EXTENT_PREFIX_LEN: usize = SELECTOR_LEN + LENGTHS_LEN;

/// The fields of a payload before its stream.
struct Header {
    candidate: Candidate,
    declared_len: u32,
    coded_len: u64,
}

/// Reads the [`EXTENT_PREFIX_LEN`] header off the front of `payload`,
/// returning it and the bytes after it. The selector is read first, so a bad
/// one in a prefix cut short is [`Error::Corrupt`], as `Method::Lz`'s is.
fn split_header(payload: &[u8]) -> Result<(Header, &[u8]), Error> {
    let (&selector, rest) = payload.split_first_chunk().ok_or(Error::Truncated)?;
    // `Method::Lz` carries its reach in the kind byte's top bits; this layout
    // has no reach, so a set bit names no kind and is rejected here.
    let candidate = Candidate::from_header_bytes(selector).ok_or(Error::Corrupt)?;
    let (&declared_len, rest) = rest.split_first_chunk().ok_or(Error::Truncated)?;
    let (&coded_len, rest) = rest.split_first_chunk().ok_or(Error::Truncated)?;
    let header = Header {
        candidate,
        declared_len: u32::from_le_bytes(declared_len),
        coded_len: u64::from_le_bytes(coded_len),
    };
    Ok((header, rest))
}

/// The [`Extent`] the first [`EXTENT_PREFIX_LEN`] bytes of a payload
/// declare, trusting nothing else: no decode work and no allocation, as
/// [`codec::declared_extent`] is for `Method::Lz`.
///
/// # Errors
///
/// [`Error::Truncated`] if `bytes` is shorter than the prefix or the coded
/// length overflows `usize`; [`Error::Corrupt`] if the selector names no
/// [`Candidate`].
pub(crate) fn declared_extent(bytes: &[u8]) -> Result<Extent, Error> {
    let (header, _) = split_header(bytes)?;
    let coded_len = usize::try_from(header.coded_len).map_err(|_| Error::Truncated)?;
    Ok(Extent {
        payload_len: EXTENT_PREFIX_LEN
            .checked_add(coded_len)
            .ok_or(Error::Truncated)?,
        output_len: header.candidate.output_len(header.declared_len),
    })
}

/// The smallest payload for `data` among `candidates`, each applied and its
/// stream made by `code`, a tie to the earlier candidate, so the payload is
/// the one a serial search writes. Up to `workers` trials run at once, the
/// calling thread being one; each hands `code` the workers it may use itself:
/// all of them for a candidate alone, one beside others.
///
/// # Panics
///
/// If `candidates` is empty, or `data.len()` exceeds `u32::MAX`:
/// [`crate::compress`] stores such input before any trial.
pub(crate) fn encode(
    data: &[u8],
    candidates: &[Candidate],
    workers: NonZeroUsize,
    code: impl Fn(&[u8], NonZeroUsize) -> Vec<u8> + Sync,
) -> Vec<u8> {
    let of_a_trial = if candidates.len() == 1 {
        workers
    } else {
        NonZeroUsize::MIN
    };
    let next = AtomicUsize::new(0);
    let (_, candidate, declared_len, stream) = thread::scope(|scope| {
        let work = || {
            let mut kept: Option<(usize, Candidate, usize, Vec<u8>)> = None;
            loop {
                // Relaxed: the counter hands out each index once and orders
                // nothing else.
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(&candidate) = candidates.get(index) else {
                    break;
                };
                let filtered = codec::apply_filter(candidate, data);
                let stream = code(&filtered, of_a_trial);
                if kept.as_ref().is_none_or(|(.., incumbent)| {
                    crate::candidate_beats_incumbent(stream.len(), incumbent.len())
                }) {
                    kept = Some((index, candidate, filtered.len(), stream));
                }
            }
            kept
        };
        fan_out(scope, workers.get().min(candidates.len()), work)
            .into_iter()
            .flatten()
            .min_by_key(|(index, .., stream)| (stream.len(), *index))
            .expect("filters::select::pick always returns at least Candidate::Identity")
    });
    let declared_len = u32::try_from(declared_len).expect("a block's filtered length fits u32");
    let coded_len = stream.len() as u64;
    let mut out = Vec::with_capacity(EXTENT_PREFIX_LEN + stream.len());
    out.extend_from_slice(&candidate.to_header_bytes());
    out.extend_from_slice(&declared_len.to_le_bytes());
    out.extend_from_slice(&coded_len.to_le_bytes());
    out.extend(stream);
    out
}

/// The bytes a `payload` decodes to: its stream through `decode_stream`,
/// called with the stream, the declared length and the most bytes it may
/// output, then the selector's filter undone.
///
/// The frame's output, [`Candidate::output_len`] of the declared length, is
/// checked against `max_len` capped at [`MAX_OUTPUT_LEN`] before any
/// allocation; `decode_stream` bounds its own work and allocates fallibly,
/// and so does the filter's undo.
///
/// # Errors
///
/// - [`Error::Truncated`] if `payload` is shorter than its header or than
///   the stream it declares.
/// - [`Error::TooLarge`] if the output exceeds the capped `max_len`.
/// - [`Error::Corrupt`] if the selector names no [`Candidate`] or bytes
///   follow the stream.
/// - [`Error::OutOfMemory`] if the allocator refuses the undo buffer.
/// - Whatever `decode_stream` returns.
pub(crate) fn decode(
    payload: &[u8],
    max_len: u32,
    decode_stream: impl FnOnce(&[u8], u32, u32) -> Result<Vec<u8>, Error>,
) -> Result<Vec<u8>, Error> {
    let (header, stream) = split_header(payload)?;
    let max_len = max_len.min(MAX_OUTPUT_LEN);
    Error::ensure_within(header.candidate.output_len(header.declared_len), max_len)?;
    codec::ensure_coded_len(stream, header.coded_len)?;
    // Every kind's output is at least its filtered bytes, so `max_len` bounds
    // the declared length too.
    let filtered = decode_stream(stream, header.declared_len, max_len)?;
    codec::undo_filter(header.candidate, filtered)
}

#[cfg(test)]
mod tests;
