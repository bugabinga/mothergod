use super::*;
use crate::test_support::Xorshift32;

/// Counts for the symbols from 0 up.
fn counts_of(counts: &[u32]) -> Counts {
    let mut all = [0; SYMBOLS];
    all[..counts.len()].copy_from_slice(counts);
    all
}

/// Shapes a sequence table meets: one symbol, an even split, a rounding
/// that falls short of the states, one that overshoots them, and a full
/// alphabet under one giant.
fn shapes() -> Vec<Counts> {
    let mut giant = [1; SYMBOLS];
    giant[20] = 1_000_000;
    vec![
        counts_of(&[3]),
        counts_of(&[1, 1]),
        counts_of(&[1, 1, 1]),
        counts_of(&[10, 7, 0, 0, 30, 1, 1, 1, 2, 500]),
        giant,
    ]
}

fn table_of(shares: &Shares) -> Table {
    let mut table = [Entry::ABSENT; STATES];
    fill_table(shares, |symbol| (u32::from(symbol), 0), &mut table);
    table
}

#[test]
fn shares_sum_to_the_states_and_leave_no_symbol_out() {
    for counts in shapes() {
        let shares = shares(&counts);
        assert_eq!(
            shares.iter().map(|&s| usize::from(s)).sum::<usize>(),
            STATES
        );
        for (share, count) in shares.iter().zip(counts) {
            assert_eq!(*share > 0, count > 0);
        }
    }
    assert_eq!(shares(&[0; SYMBOLS]), [0; SYMBOLS]);
}

/// Wherever rounding leaves a state over or short, no single move of a state
/// from one symbol to another saves a ten-thousandth of the bits: the
/// integer comparison is an approximation, loosest at a share of one.
#[test]
fn no_single_move_improves_the_shares() {
    let cost = |counts: &Counts, shares: &Shares| -> f64 {
        counts
            .iter()
            .zip(shares)
            .filter(|&(&count, _)| count > 0)
            .map(|(&count, &share)| f64::from(count) * crate::surprisal(f64::from(share) / 512.0))
            .sum()
    };
    let mut noise = Xorshift32::new(0x7A25);
    for _ in 0..40 {
        // Counts of every size, so shares from one state to half of them.
        let counts = counts_of(&std::array::from_fn::<u32, 12, _>(|symbol| {
            1 + ((noise.next().unwrap() % 4000) >> symbol)
        }));
        let best = shares(&counts);
        let bits = cost(&counts, &best);
        for from in 0..12 {
            for to in 0..12 {
                let mut moved = best;
                if from == to || moved[from] == 1 {
                    continue;
                }
                moved[from] -= 1;
                moved[to] += 1;
                assert!(cost(&counts, &moved) > bits * (1.0 - 1e-4));
            }
        }
    }
}

/// Encoder and decoder share the scatter, so a round trip cannot see it
/// move: state `k * 323 mod 512` holds the `k`th share.
#[test]
fn states_are_scattered_by_the_step_of_the_format() {
    let mut shares = [0; SYMBOLS];
    shares[..4].copy_from_slice(&[509, 1, 1, 1]);
    let symbols = spread(&shares);
    assert_eq!([symbols[55], symbols[378], symbols[189]], [1, 2, 3]);
}

#[test]
fn a_stream_decodes_to_its_symbols_and_ends_at_state_zero() {
    for counts in shapes() {
        let shares = shares(&counts);
        let encoder = Encoder::new(&shares);
        let used: Vec<u8> = (0u8..)
            .zip(counts)
            .filter(|&(_, count)| count > 0)
            .map(|(symbol, _)| symbol)
            .collect();
        let symbols: Vec<u8> = Xorshift32::new(0x5EED)
            .take(500)
            .map(|state| used[state as usize % used.len()])
            .collect();

        let mut state = 0;
        let fields: Vec<_> = symbols
            .iter()
            .rev()
            .map(|&symbol| encoder.step(&mut state, symbol))
            .collect();
        let mut out = BitWriter::new();
        for &(value, bits) in fields.iter().rev() {
            out.write(value, bits);
        }
        let stream = out.finish();

        let table = table_of(&shares);
        let mut bits = BufferedReader::new(&stream);
        for &symbol in &symbols {
            let entry = table[state];
            assert_eq!(entry.base, u32::from(symbol));
            bits.refill();
            state = entry.advance(&mut bits);
        }
        assert_eq!(state, 0);
        assert!(bits.is_spent());
    }
}

/// A hostile stream picks every bit `advance` reads, so the largest next
/// state is the one all ones give.
#[test]
fn no_bits_lead_past_the_last_state() {
    for counts in shapes() {
        for entry in table_of(&shares(&counts)) {
            let ones = [0xFF; 8];
            let mut bits = BufferedReader::new(&ones);
            bits.refill();
            assert!(entry.advance(&mut bits) < STATES);
        }
    }
}

#[test]
fn shares_read_back_to_the_last_bit() {
    for counts in shapes().into_iter().chain([[0; SYMBOLS]]) {
        let shares = shares(&counts);
        let mut out = BitWriter::new();
        write_shares(&mut out, &shares);
        let stream = out.finish();
        let mut bits = BufferedReader::new(&stream);
        assert_eq!(read_shares(&mut bits, SYMBOLS), Ok(shares));
        assert!(bits.is_spent());
    }
}

#[test]
fn shares_that_miss_the_states_or_the_alphabet_are_corrupt() {
    let read = |shares: &[u16], symbols| {
        let mut all = [0; SYMBOLS];
        all[..shares.len()].copy_from_slice(shares);
        let mut out = BitWriter::new();
        write_shares(&mut out, &all);
        read_shares(&mut BufferedReader::new(&out.finish()), symbols).map(|_| ())
    };
    assert_eq!(read(&[256, 256], 2), Ok(()));
    assert_eq!(read(&[256, 255], 2), Err(Error::Corrupt));
    assert_eq!(read(&[256, 257], 2), Err(Error::Corrupt));
    assert_eq!(read(&[1000], 2), Err(Error::Corrupt));
    assert_eq!(read(&[256, 0, 256], 2), Err(Error::Corrupt));
    // 63 listed, past the widest alphabet.
    assert_eq!(
        read_shares(&mut BufferedReader::new(&[0xFC]), SYMBOLS),
        Err(Error::Corrupt)
    );
}
