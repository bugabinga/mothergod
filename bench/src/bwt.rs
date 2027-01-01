//! The Burrows-Wheeler transform of a block and its inverse, the sort
//! `research/JOURNAL.md` S1-P10 puts ahead of a context-mixing back end.
//!
//! The order is of suffixes, not rotations: a virtual end marker below
//! every byte follows the block, so a suffix that is a prefix of another
//! sorts first. The marker is never written; `primary` says which row it
//! would stand in, the whole block's.
//!
//! The suffix array is built by induced sorting (SA-IS: Nong, Zhang and
//! Chan, "Two Efficient Algorithms for Linear Time Suffix Array
//! Construction", 2011), linear in the block whatever it holds, where a
//! comparison sort is quadratic on a run.

/// A block behind [`forward`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sorted {
    /// The byte before each suffix, the suffixes in ascending order and the
    /// empty one first; as many bytes as the block.
    pub bytes: Vec<u8>,
    /// How many non-empty suffixes sort before the whole block, the one
    /// suffix with no byte before it. The empty suffix's row comes first, so
    /// the whole block's is row `primary + 1`, counted from 0, and
    /// `primary + 1` of `bytes` precede it. Below the block's length, or 0
    /// when the block is empty.
    pub primary: u32,
}

/// Sorts `block`. [`inverse`] undoes it.
///
/// Peak allocation follows the content, not the length alone: 10 bytes per
/// byte on 16 MiB of zeros, 22 on noise, 24 on a block whose every second
/// byte opens an LMS suffix (`research/JOURNAL.md` S2-A222).
///
/// # Panics
///
/// If `block` holds `u32::MAX` bytes or more: positions are `u32`.
#[must_use]
pub fn forward(block: &[u8]) -> Sorted {
    let Some(&last) = block.last() else {
        return Sorted {
            bytes: Vec::new(),
            primary: 0,
        };
    };
    let text: Vec<u32> = block.iter().copied().map(u32::from).collect();
    let mut bytes = Vec::with_capacity(block.len());
    bytes.push(last);
    let mut primary = 0;
    for start in suffix_array(&text, usize::from(u8::MAX) + 1) {
        if start == 0 {
            primary = index(bytes.len() - 1);
        } else {
            bytes.push(block[start as usize - 1]);
        }
    }
    Sorted { bytes, primary }
}

/// The block [`forward`] sorted, by LF mapping: one counting pass, then one
/// step per byte from the block's end to its start.
///
/// # Panics
///
/// If `primary` is not below a non-empty `bytes`' length, which no
/// [`forward`] returns.
#[must_use]
pub fn inverse(sorted: &Sorted) -> Vec<u8> {
    let Sorted { bytes, primary } = sorted;
    if bytes.is_empty() {
        return Vec::new();
    }
    let primary = *primary as usize;
    assert!(primary < bytes.len(), "the primary row is inside the block");

    // `next[byte]`: the row of the next suffix opening with `byte`. Row 0 is
    // the empty suffix, so the first byte's rows start at 1.
    let mut next = [0u32; 256];
    for &byte in bytes {
        next[usize::from(byte)] += 1;
    }
    let mut row = 1;
    for slot in &mut next {
        row += std::mem::replace(slot, row);
    }
    let links: Vec<u32> = bytes
        .iter()
        .map(|&byte| {
            let slot = &mut next[usize::from(byte)];
            let row = *slot;
            *slot += 1;
            row
        })
        .collect();

    let mut block = vec![0; bytes.len()];
    let mut row = 0;
    for out in block.iter_mut().rev() {
        // `bytes` skips the whole block's row, `primary + 1`, so every row
        // past it sits one place earlier.
        let at = if row > primary { row - 1 } else { row };
        *out = bytes[at];
        row = links[at] as usize;
    }
    block
}

/// A position as the `u32` every array here holds.
fn index(position: usize) -> u32 {
    u32::try_from(position).expect("a block's positions fit u32")
}

/// A suffix array slot nothing is written to yet. No position equals it:
/// [`suffix_array`] refuses a text that long.
const EMPTY: u32 = u32::MAX;

/// Where each symbol's suffixes sit in the suffix array. Within one
/// symbol's range every L-type suffix (greater than the suffix one to its
/// right) precedes every S-type one (smaller than it).
struct Buckets {
    /// First slot of each symbol's range, then the array's length.
    starts: Vec<u32>,
    /// First S-type slot of each symbol's range.
    s_starts: Vec<u32>,
}

impl Buckets {
    fn new(text: &[u32], is_s: &[bool], symbols: usize) -> Self {
        let mut l_counts = vec![0u32; symbols];
        let mut s_counts = vec![0u32; symbols];
        for (&symbol, &is_s) in text.iter().zip(is_s) {
            let counts = if is_s { &mut s_counts } else { &mut l_counts };
            counts[symbol as usize] += 1;
        }
        let mut starts = Vec::with_capacity(symbols + 1);
        let mut s_starts = Vec::with_capacity(symbols);
        let mut slot = 0;
        for (l_count, s_count) in l_counts.into_iter().zip(s_counts) {
            starts.push(slot);
            s_starts.push(slot + l_count);
            slot += l_count + s_count;
        }
        starts.push(slot);
        Self { starts, s_starts }
    }
}

/// Fills `suffixes` with every suffix of `text`, given its LMS suffixes
/// (S-type with an L-type one to the left) in `lms`.
///
/// Invariant: with `lms` in suffix order the result is the suffix array;
/// with `lms` in any order the result still sorts the LMS substrings,
/// which is all the naming in [`suffix_array`] reads.
fn induce(text: &[u32], is_s: &[bool], buckets: &Buckets, lms: &[u32], suffixes: &mut [u32]) {
    suffixes.fill(EMPTY);
    let mut heads = buckets.s_starts.clone();
    for &start in lms {
        let head = &mut heads[text[start as usize] as usize];
        suffixes[*head as usize] = start;
        *head += 1;
    }

    // L-type suffixes, ascending: each is placed by the suffix one to its
    // right, which is smaller and so already visited. The last suffix is
    // L-type, placed by the end marker.
    let mut heads = buckets.starts.clone();
    let mut place = |suffixes: &mut [u32], start: usize| {
        let head = &mut heads[text[start] as usize];
        suffixes[*head as usize] = index(start);
        *head += 1;
    };
    place(suffixes, text.len() - 1);
    for slot in 0..suffixes.len() {
        let right = suffixes[slot];
        if right != EMPTY && right != 0 && !is_s[right as usize - 1] {
            place(suffixes, right as usize - 1);
        }
    }

    // S-type suffixes, descending, by the same argument mirrored; the
    // provisional LMS entries are overwritten on the way down.
    let mut tails = buckets.starts[1..].to_vec();
    for slot in (0..suffixes.len()).rev() {
        let right = suffixes[slot];
        if right != EMPTY && right != 0 && is_s[right as usize - 1] {
            let start = right as usize - 1;
            let tail = &mut tails[text[start] as usize];
            *tail -= 1;
            suffixes[*tail as usize] = index(start);
        }
    }
}

/// The start of every suffix of `text`, the suffixes ascending; every
/// symbol is below `symbols`.
fn suffix_array(text: &[u32], symbols: usize) -> Vec<u32> {
    let len = text.len();
    assert!(
        u32::try_from(len).is_ok_and(|len| len < EMPTY),
        "a block's positions fit u32"
    );
    if len < 2 {
        return (0..index(len)).collect();
    }

    let mut is_s = vec![false; len];
    for at in (0..len - 1).rev() {
        is_s[at] = text[at] < text[at + 1] || (text[at] == text[at + 1] && is_s[at + 1]);
    }
    let lms: Vec<u32> = (1..len)
        .filter(|&at| is_s[at] && !is_s[at - 1])
        .map(index)
        .collect();
    let buckets = Buckets::new(text, &is_s, symbols);
    let mut suffixes = vec![EMPTY; len];
    induce(text, &is_s, &buckets, &lms, &mut suffixes);
    if lms.len() < 2 {
        return suffixes;
    }

    // The LMS substrings are sorted now. Name each by its rank, equal
    // substrings alike, and the suffixes of the string of names sort as the
    // LMS suffixes do.
    let mut ordinal = vec![EMPTY; len];
    for (at, &start) in lms.iter().enumerate() {
        ordinal[start as usize] = index(at);
    }
    // An LMS substring runs through the next LMS position; the last one runs
    // to the end marker, so it equals no other.
    let substring = |at: u32| {
        let end = *lms.get(at as usize + 1)? as usize;
        Some(&text[lms[at as usize] as usize..=end])
    };
    let mut names = vec![0u32; lms.len()];
    let mut name = 0;
    let mut previous = None;
    for at in suffixes.iter().map(|&start| ordinal[start as usize]) {
        if at == EMPTY {
            continue;
        }
        if let Some(previous) = previous {
            let same = match (substring(previous), substring(at)) {
                (Some(left), Some(right)) => left == right,
                _ => false,
            };
            name += u32::from(!same);
        }
        names[at as usize] = name;
        previous = Some(at);
    }
    drop(ordinal);

    let order = suffix_array(&names, name as usize + 1);
    let lms: Vec<u32> = order.into_iter().map(|at| lms[at as usize]).collect();
    induce(text, &is_s, &buckets, &lms, &mut suffixes);
    suffixes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::baseline;

    /// [`forward`] by its definition: every suffix compared whole.
    fn by_comparison(block: &[u8]) -> Sorted {
        let mut starts: Vec<usize> = (0..=block.len()).collect();
        starts.sort_by_key(|&start| &block[start..]);
        let primary = starts.iter().position(|&start| start == 0).unwrap();
        Sorted {
            bytes: starts
                .iter()
                .filter(|&&start| start > 0)
                .map(|&start| block[start - 1])
                .collect(),
            primary: u32::try_from(primary.saturating_sub(1)).unwrap(),
        }
    }

    /// The textbook block, its rows written out: suffixes of `banana` in
    /// order are the empty one, `a`, `ana`, `anana`, `banana`, `na`,
    /// `nana`.
    #[test]
    fn banana_sorts_to_its_textbook_rows() {
        let sorted = forward(b"banana");
        assert_eq!(sorted.bytes, b"annbaa");
        assert_eq!(sorted.primary, 3);
        assert_eq!(inverse(&sorted), b"banana");
    }

    /// Every block of up to 8 symbols over three, the shortest inputs on
    /// which substring names tie and the sort recurses, against the
    /// definition.
    #[test]
    fn every_short_block_sorts_as_the_definition_does_and_inverts() {
        for len in 0..=8u32 {
            for code in 0..3u32.pow(len) {
                let block: Vec<u8> = (0..len)
                    .map(|place| b"\x00a\xff"[(code / 3u32.pow(place) % 3) as usize])
                    .collect();
                let sorted = forward(&block);
                assert_eq!(sorted, by_comparison(&block), "{block:?}");
                assert_eq!(inverse(&sorted), block);
            }
        }
    }

    /// Blocks whose names tie for several levels of recursion: a run, two
    /// short periods, and the Fibonacci word, whose every level repeats.
    #[test]
    fn repetitive_blocks_sort_as_the_definition_does_and_invert() {
        let mut fibonacci = (b"b".to_vec(), b"a".to_vec());
        while fibonacci.1.len() < 2000 {
            let next = [fibonacci.1.as_slice(), &fibonacci.0].concat();
            fibonacci = (fibonacci.1, next);
        }
        let blocks = [
            vec![0xff; 2000],
            b"ab".repeat(1000),
            b"abcabd".repeat(300),
            fibonacci.1,
        ];
        for block in blocks {
            let sorted = forward(&block);
            assert_eq!(sorted, by_comparison(&block));
            assert_eq!(inverse(&sorted), block);
        }
    }

    /// The structured classes S1-P10's back end is priced on, each train
    /// case whole.
    #[test]
    fn every_train_case_inverts() {
        for case in baseline::cases() {
            assert!(
                inverse(&forward(&case.data)) == case.data,
                "{} must round-trip",
                case.name
            );
        }
    }

    #[test]
    #[should_panic(expected = "the primary row is inside the block")]
    fn a_primary_past_the_block_is_refused() {
        let _ = inverse(&Sorted {
            bytes: b"ab".to_vec(),
            primary: 2,
        });
    }
}
