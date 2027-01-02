//! [`mothergod::static_tables`] against the default level's real frames
//! while no frame carries it (`research/JOURNAL.md` S1-P12): the size its
//! frames would have, for the verdict of each slice before the wiring one,
//! which deletes this module and reads `baseline_gate` instead.

use crate::literal_pairing::{self, PairingReport};
use crate::whole_stream;
use mothergod::codec;
use mothergod::filters::select;
use std::num::NonZeroUsize;

/// Bytes a frame spends around a payload: what `compress` adds to one byte
/// it stores, its length included.
fn frame_overhead() -> usize {
    mothergod::compress(&[0]).len() - 1
}

/// Bits of the smallest frame that would carry `data`: every filter
/// [`mothergod::static_tables::screen`] keeps of those [`select::pick`]
/// shortlists, each coded by [`mothergod::static_tables::encode`], the
/// filter's selector and the frame around it included.
///
/// # Panics
///
/// Panics if a stream does not decode to the bytes it was made of, or
/// `data` is longer than [`mothergod::static_tables::MAX_OUTPUT_LEN`].
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    reason = "a single measurement case stays far below 2^53 bits"
)]
pub fn coded_bits(data: &[u8]) -> f64 {
    let smallest = mothergod::static_tables::screen(data, &select::pick(data), NonZeroUsize::MIN)
        .into_iter()
        .map(|filter| {
            let filtered = codec::apply_filter(filter, data);
            let stream = mothergod::static_tables::encode(&filtered);
            let len = u32::try_from(filtered.len()).expect("encode took it");
            assert!(
                mothergod::static_tables::decode(&stream, len, len).is_ok_and(|d| d == filtered),
                "a stream decodes to its own bytes"
            );
            stream.len() + filter.to_header_bytes().len()
        })
        .min()
        .expect("pick always shortlists the identity");
    ((smallest + frame_overhead()) * 8) as f64
}

/// The recorded experiment: [`coded_bits`] over the train and sealed cases
/// against `compress`'s frames (`research/JOURNAL.md` S2-A224).
#[must_use]
pub fn train_and_sealed_vs_real_bitstream() -> PairingReport {
    literal_pairing::pair_cases(|data| whole_stream::delta_vs_real_bitstream(data, coded_bits))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A counter's rows repeat once `Delta(4)` has run, so the smallest
    /// stream is not the identity's, and the frame around it is counted.
    #[test]
    fn coded_bits_is_the_smallest_filtered_stream_in_a_frame() {
        let data: Vec<u8> = (0u32..1500)
            .flat_map(|i| i.wrapping_mul(40_503).to_le_bytes())
            .collect();
        let streams = select::pick(&data).into_iter().map(|filter| {
            mothergod::static_tables::encode(&codec::apply_filter(filter, &data)).len()
        });
        let smallest = streams.min().expect("pick shortlists the identity");
        assert!(smallest < mothergod::static_tables::encode(&data).len());
        // Magic, version, method, payload length and check, and a stored
        // frame's own length; then the selector.
        #[allow(clippy::cast_precision_loss, reason = "a test stream is small")]
        let expected = ((smallest + 14 + 4 + 2) * 8) as f64;
        let bits = coded_bits(&data);
        assert!((bits - expected).abs() < 1e-9, "{bits} against {expected}");
    }
}
