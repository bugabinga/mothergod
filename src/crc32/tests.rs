use super::*;

/// The definition, a bit at a time and with no table: what [`crc32`] equals
/// however many bytes it takes at once.
fn by_division(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |crc, _| {
            let remainder = if crc % 2 == 1 { POLYNOMIAL } else { 0 };
            (crc >> 1) ^ remainder
        })
    })
}

#[test]
fn matches_the_published_check_values() {
    // The CRC catalogue's check value for CRC-32/ISO-HDLC, the empty
    // message (the initial and final XOR cancel), and one byte.
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(b""), 0);
    assert_eq!(crc32(b"a"), 0xE8B7_BE43);
}

#[test]
fn equals_bitwise_division_at_every_length_around_a_step() {
    let message: Vec<u8> = (0..64u8).map(|i| i.wrapping_mul(151)).collect();
    for len in 0..=message.len() {
        let bytes = &message[..len];
        assert_eq!(crc32(bytes), by_division(bytes), "{len} bytes");
    }
}

#[test]
fn equals_bitwise_division_for_every_byte_at_every_place_of_a_step() {
    for place in 0..2 * STEP {
        for byte in 0..=u8::MAX {
            let mut message = [0; 2 * STEP];
            message[place] = byte;
            assert_eq!(
                crc32(&message),
                by_division(&message),
                "byte {byte} at {place}"
            );
        }
    }
}

#[test]
fn every_single_bit_flip_changes_the_value() {
    let message: Vec<u8> = (0..64u8).map(|i| i.wrapping_mul(37)).collect();
    let want = crc32(&message);
    for bit in 0..message.len() * 8 {
        let mut flipped = message.clone();
        flipped[bit / 8] ^= 1 << (bit % 8);
        assert_ne!(crc32(&flipped), want, "flip of bit {bit}");
    }
}
