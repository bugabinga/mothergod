//! Canonical Huffman codes of at most [`MAX_CODE_BITS`] bits, decoded by one
//! table lookup a symbol.
//!
//! Codes are assigned by length, then by symbol, and read most significant
//! bit first, so a code of `n` bits owns one run of `2^(11 - n)` consecutive
//! table entries and the runs lie in code order.

use crate::Error;
use crate::bittree::ALPHABET;
use crate::coder::raw::{BitWriter, BufferedReader};

/// The longest code, and so the bits a lookup peeks at.
pub(super) const MAX_CODE_BITS: u32 = 11;

/// Entries of one decode table: one per [`MAX_CODE_BITS`]-bit prefix.
pub(super) const TABLE_LEN: usize = 1 << MAX_CODE_BITS;

/// How often each byte occurs.
pub(super) type Counts = [u32; ALPHABET];

/// Each byte's code length, zero for a byte the code does not hold. A code
/// of one byte alone gives it length 1 here and spends no bits on it.
pub(super) type Lengths = [u8; ALPHABET];

/// What a lookup returns: the byte in the low 8 bits, the bits its code
/// takes above them.
pub(super) type Entry = u16;

/// One byte's code: its `len` bits, right-aligned.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Code {
    pub(super) bits: u32,
    pub(super) len: u32,
}

/// Length symbols past the lengths themselves, `0..=11`: a run of zeros from
/// [`SHORT_ZEROS`] on, its excess in 4 bits; the last length repeated, from
/// [`REPEATS`] times on, its excess in 2; a run of zeros from [`LONG_ZEROS`]
/// on, its excess in 8.
const SYMBOL_SHORT_ZEROS: usize = 12;
const SYMBOL_REPEAT: usize = 13;
const SYMBOL_LONG_ZEROS: usize = 14;
const SYMBOL_BITS: u32 = 4;
const SHORT_ZEROS: usize = 3;
const SHORT_ZEROS_BITS: u32 = 4;
const LONG_ZEROS: usize = SHORT_ZEROS + (1 << SHORT_ZEROS_BITS);
const LONG_ZEROS_BITS: u32 = 8;
const _: () = assert!(
    LONG_ZEROS + (1 << LONG_ZEROS_BITS) > ALPHABET,
    "one symbol holds any run of zeros"
);
const REPEATS: usize = 3;
const REPEATS_BITS: u32 = 2;

/// The code lengths that code `counts` in the fewest bits under
/// [`MAX_CODE_BITS`], by package-merge (Larmore and Hirschberg, 1990): each
/// round pairs the last round's items into packages and merges them with the
/// bytes, all by weight; the lightest `2n - 2` items of the last round are
/// the code, and a byte is as long as the rounds it is taken in.
pub(super) fn code_lengths(counts: &Counts) -> Lengths {
    let mut lengths = [0; ALPHABET];
    let mut bytes: Vec<usize> = (0..ALPHABET).filter(|&byte| counts[byte] > 0).collect();
    if bytes.len() < 2 {
        for byte in bytes {
            lengths[byte] = 1;
        }
        return lengths;
    }
    bytes.sort_by_key(|&byte| counts[byte]);
    let mut weights: Vec<u64> = Vec::new();
    // Per round, whether its items are bytes, lightest item first.
    let mut rounds: Vec<Vec<bool>> = Vec::new();
    for _ in 0..MAX_CODE_BITS {
        let pairs = weights.as_chunks::<2>().0;
        let mut items: Vec<(u64, bool)> = bytes
            .iter()
            .map(|&byte| (u64::from(counts[byte]), true))
            .chain(pairs.iter().map(|[a, b]| (a + b, false)))
            .collect();
        // Stable, and both halves are sorted already: a merge.
        items.sort_by_key(|&(weight, _)| weight);
        weights = items.iter().map(|&(weight, _)| weight).collect();
        rounds.push(items.iter().map(|&(_, is_byte)| is_byte).collect());
    }
    let mut taken = 2 * bytes.len() - 2;
    for round in rounds.iter().rev() {
        let leaves = round[..taken].iter().filter(|&&is_byte| is_byte).count();
        for &byte in &bytes[..leaves] {
            lengths[byte] += 1;
        }
        taken = 2 * (taken - leaves);
    }
    lengths
}

/// Bits the bytes of `counts` take under `lengths`, which [`code_lengths`]
/// made for them.
pub(super) fn coded_bits(counts: &Counts, lengths: &Lengths) -> u64 {
    if counts.iter().filter(|&&count| count > 0).count() == 1 {
        return 0;
    }
    counts
        .iter()
        .zip(lengths)
        .map(|(&count, &len)| u64::from(count) * u64::from(len))
        .sum()
}

/// Hands `place` each byte of the code `lengths` describe: the byte, the
/// bits its code takes, and the first and the number of the table entries it
/// owns. Together they own every entry of a table once.
///
/// # Errors
///
/// [`Error::Corrupt`], with nothing placed, when `lengths` leave part of the
/// table unowned or claim it twice, or describe no byte at all. Every length
/// must be at most [`MAX_CODE_BITS`].
fn lay_out(lengths: &Lengths, mut place: impl FnMut(u8, u32, usize, usize)) -> Result<(), Error> {
    let mut of_length = [0usize; MAX_CODE_BITS as usize + 1];
    for &len in lengths {
        of_length[usize::from(len)] += 1;
    }
    let mut next = [0usize; MAX_CODE_BITS as usize + 1];
    let mut end = 0;
    for len in 1..next.len() {
        next[len] = end;
        end += of_length[len] * (TABLE_LEN >> len);
    }
    let lone = of_length[0] == ALPHABET - 1 && of_length[1] == 1;
    if end != TABLE_LEN && !lone {
        return Err(Error::Corrupt);
    }
    for (byte, &len) in (0..=u8::MAX).zip(lengths) {
        if len == 0 {
            continue;
        }
        if lone {
            place(byte, 0, 0, TABLE_LEN);
            continue;
        }
        let first = &mut next[usize::from(len)];
        let owned = TABLE_LEN >> len;
        place(byte, u32::from(len), *first, owned);
        *first += owned;
    }
    Ok(())
}

/// Each byte's code under `lengths`, which [`code_lengths`] made for at
/// least one byte.
pub(super) fn codes(lengths: &Lengths) -> [Code; ALPHABET] {
    let mut codes = [Code::default(); ALPHABET];
    lay_out(lengths, |byte, len, first, _| {
        let bits = u32::try_from(first).expect("a table index fits u32") >> (MAX_CODE_BITS - len);
        codes[usize::from(byte)] = Code { bits, len };
    })
    .expect("code_lengths leaves no entry unowned");
    codes
}

/// Fills `table` to decode the code `lengths` describe. Every entry is set,
/// so no lookup needs a check.
///
/// # Errors
///
/// [`Error::Corrupt`] when `lengths` are no complete code ([`lay_out`]).
pub(super) fn fill_table(lengths: &Lengths, table: &mut [Entry; TABLE_LEN]) -> Result<(), Error> {
    lay_out(lengths, |byte, len, first, owned| {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "len is at most MAX_CODE_BITS"
        )]
        let entry = Entry::from_le_bytes([byte, len as u8]);
        table[first..first + owned].fill(entry);
    })
}

/// Writes `lengths` as [`SYMBOL_BITS`]-bit symbols, runs shortened.
pub(super) fn write_lengths(out: &mut BitWriter, lengths: &Lengths) {
    let mut field = |value: usize, bits: u32| {
        out.write(
            u32::try_from(value).expect("a field of at most 8 bits"),
            bits,
        );
    };
    let mut at = 0;
    while let Some(&len) = lengths.get(at) {
        let run = lengths[at..].iter().take_while(|&&l| l == len).count();
        if len == 0 && run >= LONG_ZEROS {
            field(SYMBOL_LONG_ZEROS, SYMBOL_BITS);
            field(run - LONG_ZEROS, LONG_ZEROS_BITS);
            at += run;
        } else if len == 0 && run >= SHORT_ZEROS {
            field(SYMBOL_SHORT_ZEROS, SYMBOL_BITS);
            field(run - SHORT_ZEROS, SHORT_ZEROS_BITS);
            at += run;
        } else if run >= REPEATS && at > 0 && lengths[at - 1] == len {
            let excess = (run - REPEATS).min((1 << REPEATS_BITS) - 1);
            field(SYMBOL_REPEAT, SYMBOL_BITS);
            field(excess, REPEATS_BITS);
            at += REPEATS + excess;
        } else {
            field(usize::from(len), SYMBOL_BITS);
            at += 1;
        }
    }
}

/// Reads what [`write_lengths`] wrote, each length at most
/// [`MAX_CODE_BITS`].
///
/// # Errors
///
/// [`Error::Corrupt`] on a symbol with no meaning, a repeat with no length
/// before it, or a run past the last byte.
pub(super) fn read_lengths(bits: &mut BufferedReader<'_>) -> Result<Lengths, Error> {
    let mut lengths = [0; ALPHABET];
    let mut at = 0;
    while at < ALPHABET {
        bits.refill();
        let (len, run) = match bits.take(SYMBOL_BITS) {
            SYMBOL_SHORT_ZEROS => (0, SHORT_ZEROS + bits.take(SHORT_ZEROS_BITS)),
            SYMBOL_LONG_ZEROS => (0, LONG_ZEROS + bits.take(LONG_ZEROS_BITS)),
            SYMBOL_REPEAT => {
                let last = at.checked_sub(1).ok_or(Error::Corrupt)?;
                (lengths[last], REPEATS + bits.take(REPEATS_BITS))
            }
            symbol if symbol <= MAX_CODE_BITS as usize => {
                (u8::try_from(symbol).map_err(|_| Error::Corrupt)?, 1)
            }
            _ => return Err(Error::Corrupt),
        };
        lengths
            .get_mut(at..at + run)
            .ok_or(Error::Corrupt)?
            .fill(len);
        at += run;
    }
    Ok(lengths)
}

#[cfg(test)]
mod tests;
