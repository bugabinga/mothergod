//! The frame check value (ADR-0068): CRC-32 as gzip, zlib and xz define it
//! (reflected polynomial `0xEDB88320`, initial value and final XOR
//! `0xFFFF_FFFF`), so any tool that speaks it reproduces a frame's check
//! from the bytes before it. It detects every burst of 32 bits or fewer,
//! hence every single bit flip, which is the failure the frame guards
//! against; it is no defence against an adversary, who can forge a frame
//! with a matching check at will, and the decoder's bounds never lean on it.
//! `pub` for the sibling crates that build frames by hand (the fuzz targets
//! re-seal a mutated one, so the decoder behind the check stays reachable)
//! and for `tests/`, which share this one implementation.

/// The reflected polynomial of CRC-32/ISO-HDLC.
const POLYNOMIAL: u32 = 0xEDB8_8320;

/// Bytes [`crc32`] takes at once, each through a table of its own. Sixteen
/// was the fastest width tried (`research/JOURNAL.md` S2-A230).
const STEP: usize = 16;

/// `TABLES[k][byte]` is the remainder of `byte` followed by `k` zero bytes,
/// divided by [`POLYNOMIAL`]. Remainders add by XOR, so the bytes of a step
/// are looked up independently of each other, where a byte at a time each
/// lookup waits for the one before it. Built at compile time so there is no
/// table to keep in step with the polynomial.
static TABLES: [[u32; 256]; STEP] = {
    let mut tables = [[0u32; 256]; STEP];
    let mut byte = 0;
    while byte < 256 {
        #[allow(clippy::cast_possible_truncation, reason = "byte < 256")]
        let mut remainder = byte as u32;
        let mut zeros = 0;
        while zeros < STEP {
            let mut bit = 0;
            while bit < 8 {
                remainder = if remainder % 2 == 1 {
                    (remainder / 2) ^ POLYNOMIAL
                } else {
                    remainder / 2
                };
                bit += 1;
            }
            tables[zeros][byte] = remainder;
            zeros += 1;
        }
        byte += 1;
    }
    tables
};

/// The CRC-32 of `bytes`.
#[must_use]
pub fn crc32(bytes: &[u8]) -> u32 {
    let (steps, rest) = bytes.as_chunks::<STEP>();
    let crc = steps.iter().fold(!0u32, |crc, step| {
        let mut step = *step;
        for (byte, carried) in step.iter_mut().zip(crc.to_le_bytes()) {
            *byte ^= carried;
        }
        // The first byte has the most bytes after it, so the last table.
        step.iter()
            .zip(TABLES.iter().rev())
            .fold(0, |sum, (&byte, table)| sum ^ table[usize::from(byte)])
    });
    !rest.iter().fold(crc, |crc, &byte| {
        TABLES[0][usize::from(crc.to_le_bytes()[0] ^ byte)] ^ (crc >> 8)
    })
}

#[cfg(test)]
mod tests;
