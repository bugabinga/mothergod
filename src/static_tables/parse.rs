//! The parse [`super::encode`] codes: a forward dynamic program over every
//! match a binary tree finds, priced by the tables the block format itself
//! would write (`research/JOURNAL.md` S2-A223, S2-A224).
//!
//! `data` is parsed in segments of [`SEGMENT_LEN`] bytes, each in passes: a
//! pass finds the cheapest path under some prices, and the statistics of
//! that path are the prices of the next.
//!
//! Prices made this way confirm themselves. A path of literals leaves the
//! copy tables empty and so copies dear, and a path of short copies leaves
//! literals dear; whichever a segment starts from it can stay in, and hand
//! on to the next. So every segment starts from several prices, refines the
//! best of their paths, and keeps the one its own tables code smallest.
//!
//! The passes of one round need nothing of each other, and the next
//! segment's matches nothing of any path, so they run side by side.

use super::{
    LEN_TABLES, LOW_BITS, LiteralTables, MAX_RUN, MIN_COPY_LEN, OFFSET_TABLES, RUN_TABLES,
    Sequence, SequenceCounts, code_sequences, huffman, length_bucket, literal_context,
    literal_positions, split_distance, tans,
};
use crate::bittree::ALPHABET;
use crate::lz::{BinaryTreeMatchFinder, Distance, Reach, RepCache, RepSlot, suffix_common_len};
use crate::map_ordered;
use std::num::NonZeroUsize;
use std::sync::Mutex;

/// Bytes priced by one set of statistics.
const SEGMENT_LEN: usize = 256 * 1024;

/// Starts whose paths are refined by a second pass, the cheapest ones. Not
/// the cheapest alone, because the prices that start best need not be the
/// ones that settle best (`research/JOURNAL.md` S2-A224).
const REFINED_STARTS: usize = 2;

/// Candidates the match finder visits a position.
const MAX_TREE_DEPTH: usize = 96;

/// A match this long is taken without pricing the positions it covers, and
/// the match finder compares no further.
const NICE_LEN: usize = 384;

/// Up to this length a match is priced at every length it could be cut to;
/// past it only whole and cut short of [`SHORT_CUT`].
const EVERY_CUT: usize = 128;
const SHORT_CUT: usize = 20;

/// A price in units of `1 / BIT` bits. Integers, because a segment's sum is
/// millions of bits and an `f32` of that size no longer holds a fraction.
type Price = u32;
const BIT: Price = 256;

/// The dearest symbol, in bits: one a table holds next to no count for.
const DEAREST_BITS: f64 = 16.0;
// A position kept costs at most the literals up to it, each under 32 bits:
// its byte, and a run one longer, whose symbol may change and whose raw bits
// grow by one at most.
const _: () = assert!(
    UNSEEN_LITERAL_BITS + 16 + 1 < 32 && SEGMENT_LEN as u64 * 32 * (BIT as u64) <= 1 << 31,
    "no path through a segment overflows its price"
);

/// The price of a byte its literal table holds no code for, in bits: past
/// the longest code, because using it costs the table a code too.
const UNSEEN_LITERAL_BITS: Price = huffman::MAX_CODE_BITS + 3;

/// What an offset, run or length symbol counts beyond its occurrences, so
/// one the last pass never used still has a price.
const SYMBOL_PAD: f64 = 0.3;

/// The flat prices of a sequence's symbols that every segment starts from,
/// beside the prices of the segment before: dear enough that data with
/// nothing to copy stays literals, and cheap enough that short copies which
/// only pay together are found.
const FLAT_STARTS: [Price; 2] = [BIT * 45 / 8, CHEAP_START];

/// The cheap flat start, the only one of [`parse_once`].
const CHEAP_START: Price = BIT * 2;

type SymbolPrices = [Price; tans::SYMBOLS];

fn symbol_prices(counts: &tans::Counts) -> SymbolPrices {
    let total: f64 = counts.iter().map(|&n| f64::from(n) + SYMBOL_PAD).sum();
    counts.map(|n| {
        let bits = crate::surprisal((f64::from(n) + SYMBOL_PAD) / total).min(DEAREST_BITS);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "0 to DEAREST_BITS bits"
        )]
        let price = (bits * f64::from(BIT)).round() as Price;
        price
    })
}

fn literal_prices(lengths: &huffman::Lengths) -> [Price; ALPHABET] {
    lengths.map(|len| match len {
        0 => UNSEEN_LITERAL_BITS * BIT,
        len => u32::from(len) * BIT,
    })
}

/// What every occurrence in `counts` costs together.
fn total(counts: &[tans::Counts], prices: &[SymbolPrices]) -> u64 {
    let counts = counts.iter().flatten();
    counts
        .zip(prices.iter().flatten())
        .map(|(&count, &price)| u64::from(count) * u64::from(price))
        .sum()
}

/// What each choice costs.
#[derive(Clone)]
struct Prices {
    lag: usize,
    of_context: [u8; ALPHABET],
    literals: Vec<[Price; ALPHABET]>,
    runs: [SymbolPrices; RUN_TABLES],
    offsets: [SymbolPrices; OFFSET_TABLES],
    lens: [SymbolPrices; LEN_TABLES],
    lows: SymbolPrices,
}

/// Under each length table, what a copy of each length up to [`EVERY_CUT`]
/// costs past its offset: its length, and the empty run after it.
type CopyPrices = [[Price; EVERY_CUT + 1]; LEN_TABLES];

impl Prices {
    /// The prices `sequences` from `at` on, then `trailing` literals, set
    /// for themselves, given the slots before; and what they cost at them,
    /// the literal tables included.
    fn of_path(
        data: &[u8],
        at: usize,
        sequences: &[Sequence],
        trailing: usize,
        reps: RepCache,
    ) -> (Self, u64) {
        let (coded, _) = code_sequences(sequences, reps);
        let counts = SequenceCounts::new(&coded);
        let positions = literal_positions(at, sequences, trailing);
        let (lag, of_context, literals, literal_bits) =
            match LiteralTables::shortest(data, &positions) {
                Some(tables) => (
                    tables.lag,
                    tables.of_context,
                    tables.lengths.iter().map(literal_prices).collect(),
                    tables.stream_bits,
                ),
                None => (
                    1,
                    [0; ALPHABET],
                    vec![[UNSEEN_LITERAL_BITS * BIT; ALPHABET]],
                    0,
                ),
            };
        let prices = Self {
            lag,
            of_context,
            literals,
            runs: counts.runs.each_ref().map(symbol_prices),
            offsets: counts.offsets.each_ref().map(symbol_prices),
            lens: counts.lens.each_ref().map(symbol_prices),
            lows: symbol_prices(&counts.lows),
        };
        let raw_bits: u64 = coded
            .iter()
            .flat_map(|sequence| [sequence.run, sequence.offset, sequence.len])
            .map(|bucket| u64::from(bucket.extra_bits))
            .sum();
        let cost = (literal_bits + raw_bits) * u64::from(BIT)
            + total(&counts.runs, &prices.runs)
            + total(&counts.offsets, &prices.offsets)
            + total(&counts.lens, &prices.lens)
            + total(&[counts.lows], &[prices.lows]);
        (prices, cost)
    }

    /// These literal prices, with every symbol of a sequence at `price`.
    fn with_flat_sequences(&self, price: Price) -> Self {
        Self {
            runs: [[price; tans::SYMBOLS]; RUN_TABLES],
            offsets: [[price; tans::SYMBOLS]; OFFSET_TABLES],
            lens: [[price; tans::SYMBOLS]; LEN_TABLES],
            lows: [LOW_BITS * BIT; tans::SYMBOLS],
            ..self.clone()
        }
    }

    /// The literal `data[at]`.
    fn literal(&self, data: &[u8], at: usize) -> Price {
        let table = self.of_context[literal_context(data, at, self.lag)];
        self.literals[usize::from(table)][usize::from(data[at])]
    }

    /// A run of `literals`, one past [`MAX_RUN`] as the longest a sequence
    /// holds.
    fn run(&self, previous_len: u32, literals: usize) -> Price {
        let run = u32::try_from(literals.min(MAX_RUN)).expect("at most MAX_RUN");
        let bucket = length_bucket(run);
        self.runs[super::run_context(previous_len)][usize::from(bucket.symbol)]
            + bucket.extra_bits * BIT
    }

    /// A copy's length under length table `table`, and the empty run after
    /// it.
    fn len(&self, table: usize, len: u32) -> Price {
        let bucket = length_bucket(len - MIN_COPY_LEN);
        self.lens[table][usize::from(bucket.symbol)] + bucket.extra_bits * BIT + self.run(len, 0)
    }

    fn copies(&self) -> CopyPrices {
        std::array::from_fn(|table| {
            std::array::from_fn(|len| {
                let len = u32::try_from(len).expect("at most EVERY_CUT");
                self.len(table, len.max(MIN_COPY_LEN))
            })
        })
    }

    /// A distance no slot holds, under offset table `table`.
    fn distance(&self, table: usize, distance: Distance) -> Price {
        let (bucket, low) = split_distance(distance);
        self.offsets[table][usize::from(bucket.symbol)]
            + bucket.extra_bits * BIT
            + low.map_or(0, |low| self.lows[usize::from(low)])
    }
}

/// The cheapest way found to reach a position.
#[derive(Clone, Copy)]
struct Node {
    /// Literals since the last copy.
    run: usize,
    /// The last copy's length, zero where there was none; its distance is
    /// the first slot of `reps`.
    last_len: u32,
    last_was_slot: bool,
    reps: RepCache,
}

impl Node {
    /// Before any byte.
    fn start() -> Self {
        Self {
            run: 0,
            last_len: 0,
            last_was_slot: false,
            reps: RepCache::initial(),
        }
    }
}

/// Every match of a segment: those at its position `i` are
/// `found[first[i]..first[i + 1]]`, each longer than the one before.
struct Matches {
    found: Vec<(u32, Distance)>,
    first: Vec<usize>,
}

impl Matches {
    fn find(finder: &mut BinaryTreeMatchFinder<'_>, start: usize, end: usize) -> Self {
        let mut found = Vec::new();
        let mut first = Vec::new();
        for i in start..end {
            first.push(found.len());
            finder.insert_and_visit(i, MAX_TREE_DEPTH, NICE_LEN, true, |len, distance| {
                let len = u32::try_from(len).expect("at most NICE_LEN");
                found.push((len, distance));
            });
        }
        first.push(found.len());
        Self { found, first }
    }
}

/// The copies one distance offers at a position.
struct Copies {
    distance: Distance,
    slot: Option<RepSlot>,
    /// The shortest and the longest length to price.
    from: usize,
    to: usize,
}

/// A path through a segment.
struct Path {
    /// The first one's run includes the literals before the segment.
    sequences: Vec<Sequence>,
    /// Where the path ends.
    last: Node,
    /// The prices it sets for itself, and its cost at them.
    prices: Prices,
    cost: u64,
}

/// One segment of `data`, and what its passes share: nothing here depends on
/// the path before it.
struct Segment<'a> {
    data: &'a [u8],
    start: usize,
    end: usize,
    matches: Matches,
    /// The prices the segment sets for itself as literals alone.
    literals: Prices,
}

impl<'a> Segment<'a> {
    /// The segment of `data` at `start`, none at its end. `finder` holds
    /// every position before `start`.
    fn find(data: &'a [u8], start: usize, finder: &mut BinaryTreeMatchFinder<'_>) -> Option<Self> {
        let end = data.len().min(start + SEGMENT_LEN);
        (start < end).then(|| Self {
            data,
            start,
            end,
            matches: Matches::find(finder, start, end),
            // No sequence, so the slots before it price nothing.
            literals: Prices::of_path(data, start, &[], end - start, RepCache::initial()).0,
        })
    }

    /// The cheapest path under `prices`, the path before it ending in
    /// `first`.
    fn pass(&self, first: Node, prices: &Prices) -> Path {
        let mut pass = Pass::new(self, first);
        pass.run(prices);
        pass.path()
    }
}

/// One dynamic program over a segment.
struct Pass<'a> {
    segment: &'a Segment<'a>,
    /// Where the path before the segment ends.
    first: Node,
    /// One a position, and one past the last; and what each costs from the
    /// segment's start, the run since its last copy included. Two vectors,
    /// because most steps read the price of where they lead and stop there.
    nodes: Vec<Node>,
    costs: Vec<Price>,
}

impl<'a> Pass<'a> {
    fn new(segment: &'a Segment<'a>, first: Node) -> Self {
        let positions = segment.end - segment.start + 1;
        Self {
            segment,
            first,
            nodes: vec![first; positions],
            costs: vec![Price::MAX; positions],
        }
    }

    /// Finds the cheapest way to every position under `prices`.
    fn run(&mut self, prices: &Prices) {
        let &Segment {
            data, start, end, ..
        } = self.segment;
        let len = end - start;
        self.costs[0] = prices.run(self.first.last_len, self.first.run);
        let copy_prices = prices.copies();
        let mut i = 0;
        while i < len {
            // Reached: every step below relaxes the position it moves to.
            let (node, cost) = (self.nodes[i], self.costs[i]);
            let run = |literals| prices.run(node.last_len, literals);
            let literal = prices.literal(data, start + i);
            let after = cost + literal + run(node.run + 1) - run(node.run);
            if after < self.costs[i + 1] {
                self.costs[i + 1] = after;
                self.nodes[i + 1] = Node {
                    run: node.run + 1,
                    ..node
                };
            }
            let longest = self.copies(i, prices, &copy_prices);
            i += if longest >= NICE_LEN { longest } else { 1 };
        }
    }

    /// The path [`Self::run`] found to the segment's end.
    fn path(&self) -> Path {
        let &Self { segment, first, .. } = self;
        let sequences = self.sequences();
        let last = self.nodes[segment.end - segment.start];
        // The literals before the segment are not its own to price.
        let mut own = sequences.clone();
        let mut trailing = last.run;
        match own.first_mut() {
            Some(sequence) => sequence.literals -= first.run,
            None => trailing -= first.run,
        }
        let (prices, cost) =
            Prices::of_path(segment.data, segment.start, &own, trailing, first.reps);
        Path {
            sequences,
            last,
            prices,
            cost,
        }
    }

    /// Prices every copy from position `i` and returns the longest one's
    /// length.
    fn copies(&mut self, i: usize, prices: &Prices, copy_prices: &CopyPrices) -> usize {
        let node = self.nodes[i];
        let &Segment {
            data,
            start,
            end,
            ref matches,
            ..
        } = self.segment;
        let at = start + i;
        let room = end - at;
        let common = |distance: Distance, known: usize| {
            at.checked_sub(distance.get() as usize)
                .map_or(0, |from| suffix_common_len(data, from, at, known, room))
        };
        let mut longest = 0;
        for (index, slot) in RepSlot::ALL.into_iter().enumerate() {
            let distance = node.reps.get(slot);
            // The encoder names a distance by the first slot that holds it.
            if RepSlot::ALL[..index]
                .iter()
                .any(|&nearer| node.reps.get(nearer) == distance)
            {
                continue;
            }
            let to = common(distance, 0);
            // Most slots offer nothing, and `relax` prices an offset before
            // it finds no length to price.
            if to < MIN_COPY_LEN as usize {
                continue;
            }
            let copies = Copies {
                distance,
                slot: Some(slot),
                from: MIN_COPY_LEN as usize,
                to,
            };
            self.relax(i, &copies, prices, copy_prices);
            longest = longest.max(to);
        }
        let mut shorter = MIN_COPY_LEN as usize;
        for &(len, distance) in &matches.found[matches.first[i]..matches.first[i + 1]] {
            let len = len as usize;
            let to = if len == NICE_LEN {
                common(distance, len.min(room))
            } else {
                len.min(room)
            };
            if to <= shorter {
                continue;
            }
            if RepSlot::ALL
                .iter()
                .all(|&slot| node.reps.get(slot) != distance)
            {
                let copies = Copies {
                    distance,
                    slot: None,
                    from: shorter + 1,
                    to,
                };
                self.relax(i, &copies, prices, copy_prices);
            }
            longest = longest.max(to);
            shorter = to;
        }
        longest
    }

    /// Prices `copies` from position `i`.
    fn relax(&mut self, i: usize, copies: &Copies, prices: &Prices, copy_prices: &CopyPrices) {
        let &Copies {
            distance,
            slot,
            from,
            to,
        } = copies;
        let node = self.nodes[i];
        let offset_table = super::offset_context(u32::from(node.run > 0), node.last_was_slot);
        let mut reps = node.reps;
        let offset = if let Some(slot) = slot {
            reps.promote(slot);
            prices.offsets[offset_table][slot.index()]
        } else {
            reps.push_front(distance);
            prices.distance(offset_table, distance)
        };
        let before = self.costs[i] + offset;
        let after = Node {
            run: 0,
            last_len: 0,
            last_was_slot: slot.is_some(),
            reps,
        };
        let len_table = super::len_context(slot.is_some(), distance.get());
        let cuts = if to > EVERY_CUT {
            let last_len = u32::try_from(to).expect("at most SEGMENT_LEN");
            let cost = before + prices.len(len_table, last_len);
            if cost < self.costs[i + to] {
                self.costs[i + to] = cost;
                self.nodes[i + to] = Node { last_len, ..after };
            }
            from..SHORT_CUT
        } else {
            from..to + 1
        };
        if cuts.is_empty() {
            return;
        }
        // Slices of one length, because the zip of a skipping iterator
        // checks for its end at every length (`research/JOURNAL.md` S2-A226).
        let reached = i + cuts.start..i + cuts.end;
        let prices = &copy_prices[len_table][cuts.clone()];
        let costs = &mut self.costs[reached.clone()];
        let nodes = &mut self.nodes[reached];
        for (past, ((price, cost), node)) in prices.iter().zip(costs).zip(nodes).enumerate() {
            if before + price < *cost {
                *cost = before + price;
                let last_len = u32::try_from(cuts.start + past).expect("at most EVERY_CUT");
                *node = Node { last_len, ..after };
            }
        }
    }

    /// The sequences on the path to the segment's end.
    fn sequences(&self) -> Vec<Sequence> {
        let mut sequences = Vec::new();
        let mut i = self.nodes.len() - 1;
        // A run that reaches the segment's start has no copy before it here.
        while self.nodes[i].run < i {
            i -= self.nodes[i].run;
            let copy = self.nodes[i];
            i -= copy.last_len as usize;
            sequences.push(Sequence {
                literals: self.nodes[i].run,
                len: copy.last_len,
                distance: copy.reps.get(RepSlot::First),
            });
        }
        sequences.reverse();
        sequences
    }
}

/// What a worker of [`parse`] runs.
enum Job<'a> {
    /// Finding the segment after this one.
    Next,
    /// A pass under these prices.
    Pass(&'a Prices),
}

/// `data` as sequences; the literals after the last copy are left out. Up
/// to `workers` jobs run at once, which moves no choice; each pass holds 36
/// bytes a position of its segment.
pub(super) fn parse(data: &[u8], workers: NonZeroUsize) -> Vec<Sequence> {
    let mut finder = BinaryTreeMatchFinder::new(data, Reach::Far.window());
    let mut found = Segment::find(data, 0, &mut finder);
    let finder = Mutex::new(finder);
    let mut first = Node::start();
    let mut parsed = Vec::new();
    let mut before: Option<Prices> = None;
    while let Some(segment) = found {
        let next = Mutex::new(None);
        let run = |jobs: &[Job<'_>]| -> Vec<Path> {
            let paths = map_ordered(jobs, workers, |job| match job {
                Job::Next => {
                    let mut finder = finder.lock().expect("one job a segment locks it");
                    *next.lock().expect("one job a segment locks it") =
                        Segment::find(data, segment.end, &mut finder);
                    None
                }
                Job::Pass(prices) => Some(segment.pass(first, prices)),
            });
            paths.into_iter().flatten().collect()
        };
        let starts: Vec<Prices> = before
            .into_iter()
            .chain(FLAT_STARTS.map(|price| segment.literals.with_flat_sequences(price)))
            .collect();
        // The longest job first, so that no worker starts it last.
        let jobs: Vec<Job<'_>> = std::iter::once(Job::Next)
            .chain(starts.iter().map(Job::Pass))
            .collect();
        let mut paths = run(&jobs);
        paths.sort_by_key(|path| path.cost);
        paths.truncate(REFINED_STARTS);
        let jobs: Vec<Job<'_>> = paths.iter().map(|path| Job::Pass(&path.prices)).collect();
        let refined = run(&jobs);
        let mut best = paths
            .into_iter()
            .chain(refined)
            .min_by_key(|path| path.cost)
            .expect("there are flat starts");
        first = best.last;
        before = Some(best.prices);
        parsed.append(&mut best.sequences);
        found = next.into_inner().expect("no job panicked");
    }
    parsed
}

/// `data`, one segment at most, under one pass from the cheap flat start,
/// where [`parse`] runs four: enough to rank filters on a sample
/// (`super::screen`), not to write a frame.
pub(super) fn parse_once(data: &[u8]) -> Vec<Sequence> {
    assert!(data.len() <= SEGMENT_LEN, "a sample is one segment");
    let mut finder = BinaryTreeMatchFinder::new(data, Reach::Far.window());
    Segment::find(data, 0, &mut finder).map_or_else(Vec::new, |segment| {
        let prices = segment.literals.with_flat_sequences(CHEAP_START);
        segment.pass(Node::start(), &prices).sequences
    })
}

#[cfg(test)]
mod tests;
