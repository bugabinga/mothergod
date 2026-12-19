//! Charter #1922's binary range coder: LZMA's shape, a 32-bit
//! range split by one multiply and renormalized a byte at a time
//! (`research/JOURNAL.md` S2-A173).
//!
//! [`super::Decoder::decode_bit`] pays a 64-bit division a bit in
//! [`super::Decoder::target`] and renormalizes one input bit per loop
//! turn; on class (b)'s literal walk that per-bit work cost more than the
//! walk itself (`research/JOURNAL.md` S2-A172). Here a bit costs a shift,
//! a multiply and a compare, and the range refills eight bits per turn.
//!
//! A probability arrives as an integer in [`PROBABILITY_BITS`] fixed
//! point, the unit [`crate::literal::bit_mix::BitMix`] computes it in, so
//! no bit converts a float on the decode's serial chain: the model's
//! probability to the threshold is one shift and a clamp.
//!
//! A `Method::Lz` frame's literal stream is coded through it since version
//! 23 (ADR-0085); `mothergod_bench`'s class (b) rate driver decodes
//! [`crate::literal::bit_mix::BitMix`]'s walk through it too.

/// The fixed point of the probability [`BinaryEncoder::encode`] and
/// [`BinaryDecoder::decode`] take: `1 << PROBABILITY_BITS` is
/// certainty.
pub const PROBABILITY_BITS: u32 = 24;

/// The range never falls under this between bits: each split leaves both
/// sides at least `range >> 16` wide (see [`split`]), so the refill loop
/// restores it in at most two byte shifts.
const TOP: u32 = 1 << 24;

/// The bit-`1` side's width out of `range`: `(range >> 16) * threshold`.
///
/// Invariant: `range >= TOP` and `threshold` in `1..2^16`, so the
/// product fits `u32` (both factors under `2^16`) and both sides are
/// nonzero: the `1` side is at least `range >> 16`, and the `0` side,
/// `range - bound`, is at least `(range >> 16) + (range & 0xFFFF)`.
/// Shared by both sides so their splits cannot drift (hard rule 1).
#[inline]
fn split(range: u32, threshold: u32) -> u32 {
    (range >> 16) * threshold
}

/// `probability_of_one`, in [`PROBABILITY_BITS`] fixed point, as the
/// 16-bit threshold [`split`] multiplies by, clamped to `1..2^16` so
/// neither bit is ever given zero width, whatever the caller passes.
#[inline]
fn threshold(probability_of_one: u32) -> u32 {
    (probability_of_one >> (PROBABILITY_BITS - 16)).clamp(1, 0xFFFF)
}

/// Codes bits at caller-supplied probabilities into a byte stream
/// [`BinaryDecoder`] reads back.
#[derive(Debug)]
pub struct BinaryEncoder {
    /// The interval's low end, 32 bits plus a carry in bit 32.
    low: u64,
    range: u32,
    /// The last byte shifted out of `low`, held back because a carry may
    /// still add one to it.
    cache: u8,
    /// `0xFF` bytes held behind `cache`, which a carry turns to `0x00`.
    pending: u64,
    /// Whether `cache` holds a byte yet: the first one shifted out is
    /// always zero (the coded value lies in `[0, 1)`), so it is never
    /// written and [`BinaryDecoder::new`] never reads it.
    primed: bool,
    out: Vec<u8>,
}

impl Default for BinaryEncoder {
    fn default() -> Self {
        Self::new()
    }
}

impl BinaryEncoder {
    /// A fresh coder over the full interval.
    #[must_use]
    pub fn new() -> Self {
        Self {
            low: 0,
            range: u32::MAX,
            cache: 0,
            pending: 0,
            primed: false,
            out: Vec::new(),
        }
    }

    /// Codes `bit` at `probability_of_one`, in [`PROBABILITY_BITS`] fixed
    /// point: `1` takes the low side of the split, as
    /// [`super::Encoder::encode_bit`]'s does.
    pub fn encode(&mut self, bit: bool, probability_of_one: u32) {
        let bound = split(self.range, threshold(probability_of_one));
        if bit {
            self.range = bound;
        } else {
            self.low += u64::from(bound);
            self.range -= bound;
        }
        while self.range < TOP {
            self.range <<= 8;
            self.shift_low();
        }
    }

    /// Moves `low`'s top byte out, LZMA's `ShiftLow`: a byte that a later
    /// carry cannot change goes out with its pending `0xFF`s, each plus
    /// the carry; a `0xFF` waits, since a carry would wrap it.
    fn shift_low(&mut self) {
        if self.low < 0xFF00_0000 || self.low >= 1 << 32 {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "low < 2^33 by the interval invariant, so low >> 32 is the carry, 0 or 1"
            )]
            let carry = (self.low >> 32) as u8;
            if self.primed {
                self.out.push(self.cache.wrapping_add(carry));
            }
            self.primed = true;
            for _ in 0..self.pending {
                self.out.push(0xFF_u8.wrapping_add(carry));
            }
            self.pending = 0;
            #[allow(
                clippy::cast_possible_truncation,
                reason = "masked to bits 24..32 of low"
            )]
            let top = ((self.low >> 24) & 0xFF) as u8;
            self.cache = top;
        } else {
            self.pending += 1;
        }
        self.low = (self.low & 0x00FF_FFFF) << 8;
    }

    /// Flushes the shortest tail that decodes to the coded bits and every
    /// held byte, and returns the coded stream.
    ///
    /// Invariant: `range >= TOP` after every [`Self::encode`], so
    /// `[low, low + range)` holds a multiple of `2^24`, and any value in
    /// it decodes to the same bits. A multiple of `2^32` leaves four zero
    /// bytes, a multiple of `2^24` three; the stream then ends in zeros,
    /// and [`BinaryDecoder`] reads a stream shorter than its decode as
    /// trailing zero bytes, so they are dropped. `low + range` stays under
    /// `2^33`, the bound [`Self::shift_low`] carries on.
    #[must_use]
    pub fn finish(mut self) -> Vec<u8> {
        let end = self.low + u64::from(self.range);
        // `low` rounded up to a multiple of `2^bits`: in the interval when
        // under `end`, which the `2^24` one always is.
        let round_up = |bits: u32| (self.low + (1 << bits) - 1) & !((1_u64 << bits) - 1);
        let zero_word = round_up(32);
        self.low = if zero_word < end {
            zero_word
        } else {
            round_up(24)
        };
        for _ in 0..5 {
            self.shift_low();
        }
        while self.out.last() == Some(&0) {
            self.out.pop();
        }
        self.out
    }
}

/// Reads a stream [`BinaryEncoder`] wrote, driven by the same
/// probabilities in the same order.
///
/// Never panics and never allocates, on any input: a stream shorter than
/// the decode reads as trailing zero bytes, and a corrupt one decodes to
/// garbage bits, because every step is a split of `range` the encoder's
/// invariant bounds whatever `code` holds (hard rule 2).
#[derive(Debug)]
pub struct BinaryDecoder<'a> {
    range: u32,
    /// The coded value less the interval's low end.
    code: u32,
    data: &'a [u8],
    at: usize,
}

impl<'a> BinaryDecoder<'a> {
    /// Starts decoding `data`, its first four bytes primed into `code`.
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self {
        let mut decoder = Self {
            range: u32::MAX,
            code: 0,
            data,
            at: 0,
        };
        for _ in 0..4 {
            decoder.code = (decoder.code << 8) | u32::from(decoder.next_byte());
        }
        decoder
    }

    /// The next input byte; `0` past the end.
    #[inline]
    fn next_byte(&mut self) -> u8 {
        let byte = self.data.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        byte
    }

    /// Inverse of [`BinaryEncoder::encode`]: the bit whose side of the
    /// same split `code` falls on.
    // `#[inline]` here and on `split`, `threshold` and `next_byte`: a walk
    // instantiated in another crate, as the bench's rate driver does, sees
    // each non-generic one as a call a bit, where the frame, built in this
    // crate, inlines them (`research/JOURNAL.md` S2-R49).
    #[must_use]
    #[inline]
    pub fn decode(&mut self, probability_of_one: u32) -> bool {
        let bound = split(self.range, threshold(probability_of_one));
        let bit = self.code < bound;
        if bit {
            self.range = bound;
        } else {
            self.code -= bound;
            self.range -= bound;
        }
        while self.range < TOP {
            self.range <<= 8;
            self.code = (self.code << 8) | u32::from(self.next_byte());
        }
        bit
    }
}

#[cfg(test)]
mod tests;
