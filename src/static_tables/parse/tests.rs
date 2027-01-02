use super::super::{
    covered, decode,
    tests::{encode, noise},
};
use super::*;
use crate::test_support::{Xorshift32, nz, record_text};

/// [`super::parse`] on the calling thread alone.
fn parse(data: &[u8]) -> Vec<Sequence> {
    super::parse(data, NonZeroUsize::MIN)
}

/// Independent bytes, each of four values equally likely: two bits a byte
/// and nothing to copy, though short repeats are everywhere.
fn two_bit_noise(len: usize) -> Vec<u8> {
    Xorshift32::new(0x2B17)
        .take(len)
        .map(|state| b"acgt"[(state >> 13) as usize % 4])
        .collect()
}

/// Records of a noise byte and a key, three bytes of sixteen values each,
/// that changes every 32 records. A key costs 12 bits as literals, under a
/// copy of three symbols no table expects, and next to nothing as a copy
/// every record makes: the unwind table S2-A224 met the trap in, reduced.
fn keyed_records(len: usize) -> Vec<u8> {
    let keys = noise(len / 4 * 3, 0x4E7);
    noise(len / 4, 0x7E1)
        .into_iter()
        .enumerate()
        .flat_map(|(record, byte)| {
            let key = &keys[record / 32 * 3..];
            [byte, key[0] % 16, key[1] % 16, key[2] % 16]
        })
        .collect()
}

/// A first pass whose prices favour copies keeps taking them: S2-A224's
/// trap, where iid data costs a sixth more than its literals alone.
#[test]
fn data_with_nothing_to_copy_stays_literals() {
    let data = two_bit_noise(60_000);
    let copied: u32 = parse(&data).iter().map(|sequence| sequence.len).sum();
    assert!(copied < 600, "{copied} bytes copied");
    let coded = encode(&data).len();
    assert!(coded * 100 < data.len() / 4 * 102, "{coded} bytes");
}

/// The same trap from the other side, and carried across segments: prices
/// learnt on literals must not keep a segment from copying.
#[test]
fn copies_that_only_pay_together_are_found_after_literals_too() {
    let records = keyed_records(SEGMENT_LEN);
    let mut data = two_bit_noise(SEGMENT_LEN);
    data.extend_from_slice(&records);
    let first = encode(&data[..SEGMENT_LEN]).len();
    let both = encode(&data).len();
    let alone = encode(&records).len();
    // A record's noise takes 8 bits whatever the parse. A dear start alone
    // settles at 12 bits a record, all of them at 20.
    assert!(alone * 8 * 2 < SEGMENT_LEN / 4 * 23, "{alone} bytes alone");
    assert!(
        both < first + alone + alone / 20,
        "{both} bytes, where the halves take {first} and {alone}"
    );
}

/// The dear start has a ceiling too: 12 bytes of two bits each, copied from
/// up to 1,000 back, cost half as copies what they do as literals. A start
/// that prices them out leaves only the cheap one, which settles for worse.
#[test]
fn copies_worth_half_their_literals_are_found() {
    const RECORDS: usize = 1_000;
    let fresh = two_bit_noise(RECORDS * 16);
    let mut data = Vec::with_capacity(RECORDS * 28);
    for (bytes, state) in fresh.chunks(16).zip(Xorshift32::new(0xD1C7)) {
        data.extend_from_slice(bytes);
        let back = (1 + state as usize % 1_000).min(data.len());
        for _ in 0..12 {
            data.push(data[data.len() - back]);
        }
    }
    // A record is 32 bits of fresh bytes and 10 of offset, or 56 as literals.
    let coded = encode(&data).len();
    assert!(coded * 8 < RECORDS * 49, "{coded} bytes");
}

/// The shortest copy a slot makes is priced, not skipped as no copy: records
/// of two noise bytes and a two-byte key that changes every 32 records.
#[test]
fn two_byte_copies_from_a_slot_are_taken() {
    const RECORDS: usize = 8_000;
    let keys = noise(RECORDS / 32 * 2, 0x2B7E);
    let data: Vec<u8> = noise(RECORDS * 2, 0x2C0B)
        .chunks(2)
        .enumerate()
        .flat_map(|(record, bytes)| {
            let key = &keys[record / 32 * 2..];
            [bytes[0], bytes[1], key[0], key[1]]
        })
        .collect();
    let taken = parse(&data)
        .iter()
        .filter(|sequence| sequence.len == 2 && sequence.distance.get() == 4)
        .count();
    assert!(taken > RECORDS * 9 / 10, "{taken} of {RECORDS} keys copied");
}

/// The program prices a path step by step and the encoder codes it whole. A
/// field priced under another table than it is coded under would round-trip
/// and cost size alone, so this sums the path again from its coded form.
#[test]
fn a_path_costs_what_its_coded_form_does() {
    let mut data = record_text(400);
    data.extend(noise(900, 0xC057));
    data.extend(vec![0; 700]);
    data.extend_from_within(100..3_000);
    data.extend(two_bit_noise(500));
    let mut finder = BinaryTreeMatchFinder::new(&data, Reach::Far.window());
    let segment = Segment::find(&data, 0, &mut finder).unwrap();
    let start = segment.literals.with_flat_sequences(FLAT_STARTS[1]);
    let prices = segment.pass(Node::start(), &start).prices;

    let mut pass = Pass::new(&segment, Node::start());
    pass.run(&prices);
    let path = pass.path();
    let reps = RepCache::initial();
    let trailing = path.last.run;
    assert_eq!(covered(&path.sequences) + trailing, data.len());
    let (coded, _) = code_sequences(&path.sequences, reps);
    let mut cost = 0;
    for sequence in &coded {
        cost += prices.runs[sequence.run_table][usize::from(sequence.run.symbol)]
            + prices.offsets[sequence.offset_table][usize::from(sequence.offset.symbol)]
            + prices.lens[sequence.len_table][usize::from(sequence.len.symbol)]
            + sequence.low.map_or(0, |low| prices.lows[usize::from(low)]);
        for bucket in [sequence.run, sequence.offset, sequence.len] {
            cost += bucket.extra_bits * BIT;
        }
    }
    for at in literal_positions(0, &path.sequences, trailing) {
        cost += prices.literal(&data, at);
    }
    // The run still open at the end is priced like one a copy closes.
    cost += prices.run(path.last.last_len, trailing);
    assert_eq!(pass.costs[data.len()], cost);

    // The path holds every kind of choice the sum has to get right.
    assert!(coded.iter().any(|sequence| sequence.low.is_some()));
    assert!(coded.iter().any(|sequence| sequence.offset.symbol < 3));
    let longest = path.sequences.iter().map(|sequence| sequence.len).max();
    assert!(longest.is_some_and(|len| len as usize > NICE_LEN));
}

/// Workers move no choice: the segments differ in kind, so each hands the
/// next other prices, slots and matches that reach back into it, and the
/// last is a short one.
#[test]
fn any_number_of_workers_parses_alike() {
    let mut data = keyed_records(SEGMENT_LEN);
    data.extend(two_bit_noise(SEGMENT_LEN));
    data.extend_from_within(SEGMENT_LEN / 2..SEGMENT_LEN + 30_000);
    let alone = parse(&data);
    assert!(alone.len() > 1_000, "{} sequences", alone.len());
    for workers in [2, 3, 9] {
        assert!(super::parse(&data, nz(workers)) == alone, "{workers}");
    }
}

/// A run, and a match, that cross from one segment into the next.
#[test]
fn a_run_and_a_match_cross_a_segment_seam() {
    let mut data = noise(SEGMENT_LEN + 10_000, 0x5EA);
    data.extend_from_within(5_000..5_000 + SEGMENT_LEN);
    data.extend(noise(300, 0x1A57));
    let mut at = 0;
    // The sequences that write the repeat, and the literals among them.
    let (mut copies, mut literals) = (0, 0);
    for sequence in parse(&data) {
        at += sequence.literals + sequence.len as usize;
        if sequence.distance.get() as usize == SEGMENT_LEN + 5_000 {
            copies += sequence.len as usize;
            literals += sequence.literals;
        }
    }
    assert!(at <= data.len());
    assert!(copies > SEGMENT_LEN - 20, "{copies} bytes copied");
    // The run before the repeat crossed a seam, and the repeat itself does.
    assert!(literals > 0);
    let len = u32::try_from(data.len()).unwrap();
    assert_eq!(decode(&encode(&data), len, len), Ok(data));
}

/// A segment that is one long copy has no literal to price a table by.
#[test]
fn a_segment_without_literals_parses() {
    let data = vec![9; 2 * SEGMENT_LEN + 1_000];
    let sequences = parse(&data);
    assert_eq!(covered(&sequences), data.len());
    let literals: usize = sequences.iter().map(|sequence| sequence.literals).sum();
    assert!(literals < 10, "{literals} literals");
}
