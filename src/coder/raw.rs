//! Raw bits: the unmodeled 50/50 bits below a copy length's or a match
//! distance's bucket, written as they are, most significant first, into a
//! stream of their own (`docs/adr/0087-raw-bits-leave-the-range-coder-version-24.md`).
//!
//! A bit no model predicts costs one bit in any coder, so coding it through
//! [`super::Decoder`] bought nothing and paid a narrowing and a
//! renormalization a bit (`research/JOURNAL.md` S2-A178). Here a field of up
//! to [`MAX_BITS`] bits costs one 8-byte load and two shifts.

/// The widest field [`BitWriter::write`] and [`BitReader::read`] take: a
/// `u32`. A `Method::Lz` frame's widest is a far-reach distance's 23
/// residual bits.
pub const MAX_BITS: u32 = u32::BITS;

/// Packs fields of raw bits, most significant first, into bytes
/// [`BitReader`] reads back.
#[derive(Debug, Default)]
pub struct BitWriter {
    /// Bits written but not yet a whole byte: the low `filled` bits.
    /// Invariant: the bits above them are bytes already pushed, and no
    /// read of `held` takes a bit at or above `filled + 8`, so they are
    /// never cleared and never matter; the shifts drop them off the top.
    held: u64,
    /// How many of `held`'s bits are pending, always under 8 between calls.
    filled: u32,
    out: Vec<u8>,
}

impl BitWriter {
    /// An empty stream.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Writes the low `bits` bits of `value`, most significant first.
    /// Invariant: `bits <= MAX_BITS`, so the pending bits, at most
    /// `7 + MAX_BITS`, fit `held`.
    pub fn write(&mut self, value: u32, bits: u32) {
        debug_assert!(bits <= MAX_BITS, "{bits} bits is wider than a u32");
        let mask = (1u64 << bits) - 1;
        self.held = (self.held << bits) | (u64::from(value) & mask);
        self.filled += bits;
        while self.filled >= 8 {
            self.filled -= 8;
            #[allow(
                clippy::cast_possible_truncation,
                reason = "keeps the byte at bits filled..filled + 8, the one wanted"
            )]
            self.out.push((self.held >> self.filled) as u8);
        }
    }

    /// The stream, its last byte padded with zero bits; empty when no bit
    /// was written.
    #[must_use]
    pub fn finish(mut self) -> Vec<u8> {
        if self.filled > 0 {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "the pending bits land at the byte's top, filled is under 8, and the \
                          bits above them fall past bit 7"
            )]
            self.out.push((self.held << (8 - self.filled)) as u8);
        }
        self.out
    }
}

/// Reads fields of raw bits from a stream [`BitWriter`] wrote, in the order
/// it wrote them.
///
/// Never panics and never allocates, on any input: past the end of the
/// stream every bit reads as zero, so a short or corrupt stream decodes to
/// wrong values the frame's other checks refuse (hard rule 2).
#[derive(Debug)]
pub struct BitReader<'a> {
    data: &'a [u8],
    /// Bits read so far: the next field starts at bit `pos % 8` of byte
    /// `pos / 8`, counted from its most significant bit.
    pos: usize,
}

impl<'a> BitReader<'a> {
    /// Starts reading `data` at its first bit.
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// The next `bits` bits as a number, the first one read its most
    /// significant. Invariant: `bits <= MAX_BITS`, which with the at most
    /// seven bits of the window's first byte already read keeps the field
    /// inside the 64-bit window.
    #[must_use]
    pub fn read(&mut self, bits: u32) -> u32 {
        debug_assert!(bits <= MAX_BITS, "{bits} bits is wider than a u32");
        let aligned = self.window(self.pos >> 3) << (self.pos & 7);
        // Saturating: past the end every read is zero anyway, and a hostile
        // frame's count of reads is bounded by its declared length, never
        // by this counter.
        self.pos = self.pos.saturating_add(bits as usize);
        // `>> 1 >> (63 - bits)` is `>> (64 - bits)` without the shift by 64
        // that `bits == 0` would ask for.
        #[allow(
            clippy::cast_possible_truncation,
            reason = "the shift leaves bits <= 32 bits"
        )]
        let field = ((aligned >> 1) >> (63 - bits)) as u32;
        field
    }

    /// The eight bytes from `byte` on, big-endian, zero past the end.
    fn window(&self, byte: usize) -> u64 {
        let rest = self.data.get(byte..).unwrap_or_default();
        if let Some(bytes) = rest.first_chunk::<8>() {
            u64::from_be_bytes(*bytes)
        } else {
            let mut bytes = [0; 8];
            bytes[..rest.len()].copy_from_slice(rest);
            u64::from_be_bytes(bytes)
        }
    }
}

#[cfg(test)]
mod tests;
