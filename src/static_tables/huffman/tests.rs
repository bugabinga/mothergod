use super::*;

/// Counts for the bytes from 0 up.
fn counts_of(counts: &[u32]) -> Counts {
    let mut all = [0; ALPHABET];
    all[..counts.len()].copy_from_slice(counts);
    all
}

/// Shapes a literal table meets: a lone byte, two, a flat alphabet, a long
/// tail past the length limit, and lengths that come in runs.
fn shapes() -> Vec<Counts> {
    let mut steep = vec![1, 1];
    for k in 2..30 {
        steep.push(steep[k - 1] + steep[k - 2]);
    }
    let mut sparse = [0; ALPHABET];
    for (byte, count) in [(0, 9), (3, 1), (7, 1), (24, 80), (60, 3), (255, 2)] {
        sparse[byte] = count;
    }
    vec![
        counts_of(&[7]),
        counts_of(&[7, 1]),
        [5; ALPHABET],
        counts_of(&steep),
        sparse,
        std::array::from_fn(|byte| if byte < 200 { 1 } else { 90 }),
    ]
}

fn written(lengths: &Lengths) -> Vec<u8> {
    let mut out = BitWriter::new();
    write_lengths(&mut out, lengths);
    out.finish()
}

#[test]
fn code_lengths_are_the_textbook_ones() {
    let lengths = code_lengths(&counts_of(&[1, 1, 2, 4]));
    assert_eq!(lengths[..5], [3, 3, 2, 1, 0]);
    assert_eq!(code_lengths(&[5; ALPHABET]), [8; ALPHABET]);
    assert_eq!(code_lengths(&[0; ALPHABET]), [0; ALPHABET]);
}

/// A tail that wants 12 bits and more: the two rarest of thirteen bytes,
/// each twice the last, would sit at 12. The cheapest code inside 11 bits
/// lifts them by lengthening the next one up from 10 bits to 11.
#[test]
fn a_tail_past_the_limit_is_shortened_at_the_least_cost() {
    let counts = counts_of(&[1, 1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048]);
    let lengths = code_lengths(&counts);
    assert_eq!(lengths[..13], [11, 11, 11, 11, 9, 8, 7, 6, 5, 4, 3, 2, 1]);
}

#[test]
fn every_code_decodes_by_its_table() {
    for counts in shapes() {
        let lengths = code_lengths(&counts);
        let mut table = [u16::MAX; TABLE_LEN];
        fill_table(&lengths, &mut table).unwrap();
        let mut bits = 0;
        for (byte, code) in codes(&lengths).iter().enumerate() {
            if counts[byte] == 0 {
                continue;
            }
            let free = MAX_CODE_BITS - code.len;
            let first = (code.bits << free) as usize;
            for entry in &table[first..first + (1 << free)] {
                assert_eq!(usize::from(entry & 0xFF), byte);
                assert_eq!(u32::from(entry >> 8), code.len);
            }
            bits += u64::from(counts[byte]) * u64::from(code.len);
        }
        assert_eq!(coded_bits(&counts, &lengths), bits);
    }
}

#[test]
fn lengths_read_back_to_the_last_bit() {
    for counts in shapes() {
        let lengths = code_lengths(&counts);
        let stream = written(&lengths);
        let mut bits = BufferedReader::new(&stream);
        assert_eq!(read_lengths(&mut bits), Ok(lengths));
        assert!(bits.is_spent());
    }
}

/// The run symbols earn their place: 250 zeros and two lengths fit 4 bytes.
#[test]
fn runs_of_lengths_are_short() {
    let mut lengths = [0; ALPHABET];
    lengths[0] = 1;
    lengths[251] = 1;
    // Length 1, 250 zeros as 19 and 231, length 1, 4 zeros as 3 and 1.
    assert_eq!(written(&lengths), [0x1E, 0xE7, 0x1C, 0x10]);
    assert_eq!(written(&[8; ALPHABET]).len(), 33);
}

#[test]
fn an_incomplete_or_overfull_code_is_corrupt() {
    for lengths in [&[][..], &[2], &[1, 2], &[2, 2, 2], &[1, 1, 1], &[1, 1, 11]] {
        let mut all = [0; ALPHABET];
        all[..lengths.len()].copy_from_slice(lengths);
        let mut table = [0; TABLE_LEN];
        assert_eq!(
            fill_table(&all, &mut table),
            Err(Error::Corrupt),
            "{lengths:?}"
        );
    }
}

#[test]
fn a_malformed_length_list_is_corrupt() {
    let repeat_first = [0xD0];
    let no_meaning = [0xF0];
    // 274 zeros, more than there are bytes.
    let past_the_end = [0xEF, 0xF0];
    for stream in [&repeat_first[..], &no_meaning, &past_the_end] {
        let mut bits = BufferedReader::new(stream);
        assert_eq!(read_lengths(&mut bits), Err(Error::Corrupt), "{stream:x?}");
    }
}
