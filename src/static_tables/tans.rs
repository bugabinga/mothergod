//! Table asymmetric numeral systems (Duda 2013, in the shape of FSE) over
//! alphabets of at most [`SYMBOLS`] symbols: one table lookup a symbol, at a
//! fraction of a bit's precision, where a Huffman code spends whole bits.
//!
//! A stream is encoded last symbol first and decoded first symbol first. The
//! state is one of [`STATES`]; the encoder starts at state zero, so a decoder
//! that read an intact stream ends there.

use crate::Error;
use crate::coder::raw::{BitWriter, BufferedReader};

/// `log2` of the states.
pub(super) const STATE_BITS: u32 = 9;

/// States of a table, and what its symbols' shares sum to.
pub(super) const STATES: usize = 1 << STATE_BITS;

/// The widest alphabet a table codes.
pub(super) const SYMBOLS: usize = 50;

/// How often each symbol occurs.
pub(super) type Counts = [u32; SYMBOLS];

/// Each symbol's share of the states: all zero for a table no symbol uses,
/// else summing to [`STATES`].
pub(super) type Shares = [u16; SYMBOLS];

/// Bits of the count of shares listed, and of each share's width.
const LISTED_BITS: u32 = 6;
const WIDTH_BITS: u32 = 4;

/// One state's decoding: the values its symbol stands for, and the states
/// after it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Entry {
    /// The least value the symbol stands for.
    pub(super) base: u32,
    /// The next state is this plus `state_bits` bits of the stream.
    next: u16,
    state_bits: u8,
    /// Raw bits added to `base` to give the value.
    pub(super) extra_bits: u8,
}

/// A decode table.
pub(super) type Table = [Entry; STATES];

impl Entry {
    /// Every entry of a table no symbol uses. Its value is past any length
    /// or distance a frame can hold, so a stream that reads one anyway fails
    /// the bounds check every value meets, and the decode loop needs no
    /// check of its own.
    pub(super) const ABSENT: Self = Self {
        base: 1 << 30,
        next: 0,
        state_bits: 0,
        extra_bits: 0,
    };

    /// The state after this one, always under [`STATES`].
    #[inline]
    pub(super) fn advance(self, bits: &mut BufferedReader<'_>) -> usize {
        usize::from(self.next) + bits.take(u32::from(self.state_bits))
    }
}

/// `counts` as shares: proportional, at least one for a symbol that occurs,
/// the rounding error put where it costs the fewest bits. Moving a share of
/// `n` by one changes a symbol's cost by about `count / (n + 1/2)` upward
/// and `count / (n - 1/2)` downward, compared here in integers, so every
/// platform picks the same shares.
pub(super) fn shares(counts: &Counts) -> Shares {
    let total: u64 = counts.iter().map(|&count| u64::from(count)).sum();
    let mut shares = [0u16; SYMBOLS];
    if total == 0 {
        return shares;
    }
    let mut sum = 0;
    for (share, &count) in shares.iter_mut().zip(counts) {
        if count > 0 {
            let nearest = (u64::from(count) * STATES as u64 + total / 2) / total;
            *share = u16::try_from(nearest.max(1)).expect("a share is at most STATES");
            sum += usize::from(*share);
        }
    }
    // `count / (n + 1/2)` against another symbol's, the halves doubled away.
    while sum < STATES {
        let weight = |symbol: usize| 2 * u64::from(shares[symbol]) + 1;
        let most = (0..SYMBOLS)
            .filter(|&symbol| counts[symbol] > 0)
            .max_by(|&a, &b| {
                (u64::from(counts[a]) * weight(b)).cmp(&(u64::from(counts[b]) * weight(a)))
            })
            .expect("a nonzero total has a symbol");
        shares[most] += 1;
        sum += 1;
    }
    while sum > STATES {
        let weight = |symbol: usize| 2 * u64::from(shares[symbol]) - 1;
        let least = (0..SYMBOLS)
            .filter(|&symbol| shares[symbol] > 1)
            .min_by(|&a, &b| {
                (u64::from(counts[a]) * weight(b)).cmp(&(u64::from(counts[b]) * weight(a)))
            })
            .expect("fewer symbols than states, so a share is above one");
        shares[least] -= 1;
        sum -= 1;
    }
    shares
}

/// The symbol at each state, for shares that sum to [`STATES`]: each
/// symbol's states scattered by an odd step, which visits every state once.
fn spread(shares: &Shares) -> [u8; STATES] {
    const STEP: usize = (STATES >> 1) + (STATES >> 3) + 3;
    let mut symbols = [0; STATES];
    let mut at = 0;
    for (symbol, &share) in (0u8..).zip(shares) {
        for _ in 0..share {
            symbols[at] = symbol;
            at = (at + STEP) % STATES;
        }
    }
    symbols
}

/// Fills `table` to decode `shares`, which are all zero or sum to
/// [`STATES`]. `values` gives what a symbol stands for: the least value, and
/// the raw bits added to it.
pub(super) fn fill_table(shares: &Shares, values: impl Fn(u8) -> (u32, u8), table: &mut Table) {
    if shares.iter().all(|&share| share == 0) {
        table.fill(Entry::ABSENT);
        return;
    }
    // A symbol of share `n` holds the numbers `n..2n`, one at each of its
    // states in order; `state_bits` bits of the stream lift one back into
    // `STATES..2 * STATES`, the next state plus STATES.
    let mut numbers = *shares;
    for (entry, symbol) in table.iter_mut().zip(spread(shares)) {
        let number = &mut numbers[usize::from(symbol)];
        let state_bits = STATE_BITS - number.ilog2();
        let (base, extra_bits) = values(symbol);
        #[allow(
            clippy::cast_possible_truncation,
            reason = "the lifted number is under 2 * STATES, the width at most STATE_BITS"
        )]
        {
            *entry = Entry {
                base,
                next: (*number << state_bits) - STATES as u16,
                state_bits: state_bits as u8,
                extra_bits,
            };
        }
        *number += 1;
    }
}

/// The encoder's side of one table.
pub(super) struct Encoder {
    shares: Shares,
    /// Each symbol's states in order, symbol after symbol.
    states: Vec<u16>,
    /// Where each symbol's states start in `states`.
    first: [usize; SYMBOLS],
}

impl Encoder {
    /// An encoder for `shares`. One whose shares are all zero encodes
    /// nothing.
    pub(super) fn new(shares: &Shares) -> Self {
        let mut first = [0; SYMBOLS];
        let mut end = 0;
        for (first, &share) in first.iter_mut().zip(shares) {
            *first = end;
            end += usize::from(share);
        }
        let mut states = vec![0; end];
        let mut next = first;
        for (state, symbol) in (0u16..).zip(spread(shares)).take(end) {
            let next = &mut next[usize::from(symbol)];
            states[*next] = state;
            *next += 1;
        }
        Self {
            shares: *shares,
            states,
            first,
        }
    }

    /// Moves `state` to the one from which a decoder reads `symbol` and
    /// arrives at `state`; returns the bits it reads on the way, and how
    /// many they are.
    pub(super) fn step(&self, state: &mut usize, symbol: u8) -> (u32, u32) {
        let symbol = usize::from(symbol);
        let share = usize::from(self.shares[symbol]);
        let lifted = STATES + *state;
        // The width that brings `lifted` into `share..2 * share`.
        let mut width = STATE_BITS - share.ilog2();
        if lifted >> width < share {
            width -= 1;
        }
        *state = usize::from(self.states[self.first[symbol] + (lifted >> width) - share]);
        let low = lifted & ((1 << width) - 1);
        (u32::try_from(low).expect("under STATES"), width)
    }
}

/// Writes `shares`: how many are listed, then each listed one plus one, as
/// its width and the bits below its top one.
pub(super) fn write_shares(out: &mut BitWriter, shares: &Shares) {
    let listed = shares
        .iter()
        .rposition(|&share| share > 0)
        .map_or(0, |last| last + 1);
    out.write(u32::try_from(listed).expect("at most SYMBOLS"), LISTED_BITS);
    for &share in &shares[..listed] {
        let value = u32::from(share) + 1;
        out.write(value.ilog2(), WIDTH_BITS);
        out.write(value, value.ilog2());
    }
}

/// Reads what [`write_shares`] wrote, for an alphabet of `symbols`.
///
/// # Errors
///
/// [`Error::Corrupt`] when shares past the alphabet are listed, or the
/// listed ones do not sum to [`STATES`].
pub(super) fn read_shares(bits: &mut BufferedReader<'_>, symbols: usize) -> Result<Shares, Error> {
    let mut shares = [0; SYMBOLS];
    bits.refill();
    let listed = bits.take(LISTED_BITS);
    if listed == 0 {
        return Ok(shares);
    }
    let mut left = STATES;
    for share in shares[..symbols].get_mut(..listed).ok_or(Error::Corrupt)? {
        bits.refill();
        let width = bits.take(WIDTH_BITS);
        let low = bits.take(u32::try_from(width).map_err(|_| Error::Corrupt)?);
        let value = ((1 << width) | low) - 1;
        left = left.checked_sub(value).ok_or(Error::Corrupt)?;
        *share = u16::try_from(value).map_err(|_| Error::Corrupt)?;
    }
    if left == 0 {
        Ok(shares)
    } else {
        Err(Error::Corrupt)
    }
}

#[cfg(test)]
mod tests;
