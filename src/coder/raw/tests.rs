use super::*;
use crate::test_support::Xorshift32;

/// `count` fields, each a width in `0..=MAX_BITS` and a value with bits set
/// above that width too, which [`BitWriter::write`] must drop.
fn fields(seed: u32, count: usize) -> Vec<(u32, u32)> {
    let mut rng = Xorshift32::new(seed);
    let mut draw = move || rng.next().expect("endless");
    (0..count)
        .map(|_| (draw(), draw() % (MAX_BITS + 1)))
        .collect()
}

fn write(fields: &[(u32, u32)]) -> Vec<u8> {
    let mut writer = BitWriter::new();
    for &(value, bits) in fields {
        writer.write(value, bits);
    }
    writer.finish()
}

/// The low `bits` bits of `value`, what a field reads back as.
fn low(value: u32, bits: u32) -> u32 {
    u32::try_from(u64::from(value) & ((1u64 << bits) - 1)).expect("masked to at most 32 bits")
}

#[test]
fn fields_of_every_width_round_trip() {
    let fields = fields(0x7A11_B175, 20_000);
    let stream = write(&fields);
    let total: u32 = fields.iter().map(|&(_, bits)| bits).sum();
    assert_eq!(
        stream.len(),
        total.div_ceil(8) as usize,
        "no byte past the last bit"
    );
    let mut reader = BitReader::new(&stream);
    for (i, &(value, bits)) in fields.iter().enumerate() {
        assert_eq!(
            reader.read(bits),
            low(value, bits),
            "field {i}, {bits} bits"
        );
    }
}

/// The layout is the format's (`docs/format/SPEC.md`): most significant bit
/// first, fields back to back across byte boundaries, the last byte padded
/// with zero bits.
#[test]
fn fields_pack_most_significant_bit_first_and_pad_with_zeros() {
    let stream = write(&[(0b101, 3), (0xFFFF_FFFF, 0), (0b1_1001_0110, 9), (1, 1)]);
    assert_eq!(stream, [0b1011_1001, 0b0110_1000]);
}

#[test]
fn no_bit_written_is_no_byte() {
    assert_eq!(write(&[]), Vec::<u8>::new());
    assert_eq!(write(&[(u32::MAX, 0); 3]), Vec::<u8>::new());
}

/// Past the end every bit is zero, a read straddling the end keeps the
/// bits that are there, and nothing panics however far a hostile frame
/// reads.
#[test]
fn reads_past_the_end_are_zero_bits() {
    let mut reader = BitReader::new(&[0b1010_1010, 0xFF]);
    assert_eq!(reader.read(12), 0b1010_1010_1111);
    assert_eq!(reader.read(8), 0b1111_0000);
    for _ in 0..1_000 {
        assert_eq!(reader.read(MAX_BITS), 0);
    }
    assert_eq!(BitReader::new(&[]).read(MAX_BITS), 0);
}

/// Every stream length from 0 to 9 bytes, read from every bit a first read
/// of up to [`MAX_BITS`] reaches, takes both the 8-byte load and the
/// zero-padded tail of [`window`], and reads what a
/// bit-at-a-time reader would.
#[test]
fn every_offset_reads_what_a_bit_at_a_time_reader_would() {
    let data: Vec<u8> = Xorshift32::new(0x0B17_5EED)
        .take(9)
        .map(|state| state.to_le_bytes()[0])
        .collect();
    let bit = |data: &[u8], at: usize| {
        data.get(at / 8)
            .map_or(0, |&byte| u32::from(byte >> (7 - at % 8)) & 1)
    };
    for len in 0..=data.len() {
        let data = &data[..len];
        for start in 0..=MAX_BITS {
            for bits in [0, 1, 7, 8, 9, 23, MAX_BITS] {
                let mut reader = BitReader::new(data);
                let _ = reader.read(start);
                let want =
                    (0..bits as usize).fold(0, |acc, k| (acc << 1) | bit(data, start as usize + k));
                assert_eq!(
                    reader.read(bits),
                    want,
                    "len {len}, at {start}, {bits} bits"
                );
            }
        }
    }
}

/// Field widths up to what one refill covers, over streams of every length
/// to 20 bytes: the buffered reader agrees with [`BitReader`] inside the
/// stream and past its end, and says where the end was.
#[test]
fn a_buffered_reader_reads_what_a_bit_reader_does() {
    let data: Vec<u8> = Xorshift32::new(0xB0FF)
        .take(20)
        .map(|state| state.to_le_bytes()[0])
        .collect();
    for len in 0..=data.len() {
        let data = &data[..len];
        let mut widths = Xorshift32::new(0x1D7);
        let mut plain = BitReader::new(data);
        let mut buffered = BufferedReader::new(data);
        let mut read = 0;
        assert_eq!(buffered.is_spent(), len == 0);
        while read < 8 * data.len() + 200 {
            buffered.refill();
            let mut budget = REFILL_BITS;
            loop {
                let bits = widths.next().unwrap() % (MAX_BITS + 1);
                if bits > budget {
                    break;
                }
                budget -= bits;
                let want = plain.read(bits) as usize;
                assert_eq!(buffered.peek(bits), want, "len {len}, at {read}");
                assert_eq!(buffered.take(bits), want);
                read += bits as usize;
                assert_eq!(buffered.is_spent(), read.div_ceil(8) == len);
            }
        }
    }
}

#[test]
fn bit_len_counts_every_bit_written() {
    let mut writer = BitWriter::new();
    let mut want = 0;
    for bits in [0, 3, 5, 1, 32, 7] {
        writer.write(0, bits);
        want += u64::from(bits);
        assert_eq!(writer.bit_len(), want);
    }
}
