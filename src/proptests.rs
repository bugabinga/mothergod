use super::*;
use proptest::prelude::*;

/// Pure noise (drives `compress` to `Method::Stored`, the incompressible
/// control) mixed with a short pattern repeated many times (drives it to
/// `Method::Lz`) and words drawn from a small vocabulary (drives
/// `Level::Extreme` to `Method::Cm`), so the sweep exercises every frame
/// shape rather than
/// only whichever one uniform random bytes happen to produce
/// (`test-craft`'s "generate the distribution the codec targets").
fn data() -> impl Strategy<Value = Vec<u8>> {
    const WORDS: [&[u8]; 8] = [
        b"the ", b"of ", b"frame ", b"model ", b"and ", b"a ", b"stream ", b"to ",
    ];
    prop_oneof![
        proptest::collection::vec(any::<u8>(), 0..512),
        (proptest::collection::vec(any::<u8>(), 1..32), 1usize..16)
            .prop_map(|(pattern, reps)| pattern.repeat(reps)),
        proptest::collection::vec(0..WORDS.len(), 1..200).prop_map(|words| words
            .iter()
            .flat_map(|&word| WORDS[word])
            .copied()
            .collect()),
    ]
}

proptest! {
    // `compress` runs the full optimal-parse LZ encoder, far heavier
    // per case than the filter round-trips this property's siblings in
    // `filters.rs` sweep at proptest's default 256 cases; a quarter of
    // that keeps this property's slice of the required gate under 10s
    // (measured locally) while still sweeping both frame shapes above.
    // `ProptestConfig::with_cases` would pin the literal regardless of
    // `PROPTEST_CASES`, which a local heavier run sets (no workflow
    // does, so every CI leg runs `ProptestConfig::default()`'s case
    // count for the `filters.rs` siblings and 64 here). Read the env var
    // ourselves instead so the fast-profile default stays 64 but a
    // local override wins.
    #![proptest_config(ProptestConfig {
        cases: std::env::var("PROPTEST_CASES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(64),
        ..ProptestConfig::default()
    })]

    /// `decompress`, `decompress_bounded` (at `codec::MAX_DECODED_LEN`),
    /// and `decompress_to_writer` must agree on every frame `compress`
    /// can produce (#452). `decompress` is `decompress_bounded` at that
    /// same bound, so the only genuine differential leg here is
    /// `decompress_to_writer`; `decompress_bounded`'s own distinguishing
    /// behavior, a tighter caller-supplied `max_len`, is covered by
    /// `decompress_bounded_rejects_a_stored_frame_over_its_own_tighter_bound`
    /// and its `Lz` sibling, not by this property.
    #[test]
    fn decode_apis_agree(input in data()) {
        apis_agree(&compress(&input), &input)?;
    }

    /// The same agreement on what [`Level::Extreme`] writes, where the
    /// vocabulary above comes out as `Method::Cm` frames, plus
    /// [`read::Decoder`], which decodes a `Cm` frame through its own
    /// dispatch.
    #[test]
    fn decode_apis_agree_at_extreme(input in data()) {
        let frame = compress_level(&input, Level::Extreme);
        apis_agree(&frame, &input)?;
        // One byte past the input: a reader whose position never advances
        // yields the same bytes forever, which an unbounded `read_to_end`
        // turns into a hang that grows its Vec until the process dies.
        let mut read = Vec::new();
        let bound = input.len() as u64 + 1;
        std::io::Read::read_to_end(
            &mut std::io::Read::take(read::Decoder::new(frame.as_slice()), bound),
            &mut read,
        )
        .unwrap();
        prop_assert_eq!(read, input);
    }

    /// `decompress_bounded` decodes a batch's frames on several threads
    /// (#2266) and must return what a serial loop over the same frames
    /// does, output and first error alike, whatever the frames and the
    /// bound: a tight `max_len` refuses a frame in the middle of a batch.
    #[test]
    fn concurrent_decode_is_the_serial_decode(
        picks in proptest::collection::vec(0..POOL_LEN, 0..=9),
        max_len in prop_oneof![
            Just(codec::MAX_DECODED_LEN),
            0..=6 * POOL_TEXT_LEN,
        ],
    ) {
        let stream: Vec<u8> = picks.iter().flat_map(|&pick| pool()[pick].iter().copied()).collect();
        prop_assert_eq!(
            decompress_bounded(&stream, max_len),
            serial_decompress_bounded(&stream, max_len)
        );
    }

    /// `decompress_to_writer` decodes the frames after a batch's first on
    /// other threads (#2271) and must write what a serial loop over the same
    /// frames writes, partial output and first error alike: the pool's
    /// corrupt frame fails after its tokens streamed, so a frame decoded
    /// ahead that failed must still leave the serial loop's bytes.
    #[test]
    fn concurrent_write_is_the_serial_write(
        picks in proptest::collection::vec(0..POOL_LEN, 0..=9),
        max_len in prop_oneof![
            Just(u32::MAX),
            0..=6 * POOL_TEXT_LEN,
        ],
    ) {
        let stream: Vec<u8> = picks.iter().flat_map(|&pick| pool()[pick].iter().copied()).collect();
        let (mut concurrent, mut serial) = (Vec::new(), Vec::new());
        let concurrent_err = decompress_to_writer(&stream, max_len, &mut concurrent).err();
        let serial_err = serial_decompress_to_writer(&stream, max_len, &mut serial).err();
        prop_assert_eq!(
            concurrent_err.as_ref().map(test_support::as_codec_error),
            serial_err.as_ref().map(test_support::as_codec_error)
        );
        prop_assert_eq!(concurrent, serial);
    }
}

/// `decompress_to_writer` as the serial frame loop it was before batches
/// decoded ahead (#2271), the oracle its output and its first error must
/// equal.
fn serial_decompress_to_writer(
    input: &[u8],
    max_len: u32,
    writer: &mut Vec<u8>,
) -> Result<(), WriteError> {
    use std::io::Write as _;

    let mut budget = Budget::new(max_len, false);
    let mut writer = TryBufWriter::try_new(writer).map_err(Error::from)?;
    for frame in Frames::new(input) {
        let frame = frame?;
        budget.admit(frame.method, frame.output_len)?;
        match frame.method {
            Method::Stored => writer.write_all(stored_data(frame.payload))?,
            Method::Lz => {
                codec::decode_to_writer(frame.payload, codec::MAX_DECODED_LEN, &mut writer)?;
            }
            Method::Cm | Method::StaticTables => writer.write_all(&frame.decode()?)?,
        }
    }
    writer.flush()?;
    Ok(())
}

/// `decompress_bounded` as the serial frame loop it was before batches
/// decoded concurrently (#2266), the oracle its output and its first error
/// must equal.
fn serial_decompress_bounded(input: &[u8], max_len: u32) -> Result<Vec<u8>, Error> {
    let mut budget = Budget::new(max_len, true);
    let mut output: Option<Vec<u8>> = None;
    for frame in Frames::new(input) {
        let frame = frame?;
        budget.admit(frame.method, frame.output_len)?;
        let data = frame.decode()?;
        match &mut output {
            None => output = Some(data),
            Some(output) => output.extend_from_slice(&data),
        }
    }
    output.ok_or(Error::Truncated)
}

/// Bytes of text each coded frame of [`pool`] decodes to: past
/// [`CONCURRENT_MIN_OUTPUT`], so two such frames in a batch decode on two
/// threads.
const POOL_TEXT_LEN: u32 = 96 * 1024;

/// How many frames [`pool`] holds.
const POOL_LEN: usize = 6;

/// Frames to build streams from, in order: two coded frames of different
/// text, a coded frame whose check value holds but whose decode fails, a
/// coded frame whose check value fails, a `Stored` frame, and the first
/// half of a coded frame.
fn pool() -> &'static [Vec<u8>; POOL_LEN] {
    static POOL: std::sync::LazyLock<[Vec<u8>; POOL_LEN]> = std::sync::LazyLock::new(|| {
        let coded = |seed: u32| {
            let lines = test_support::Xorshift32::new(seed)
                .flat_map(|word| format!("line {} of the pool\n", word % 64).into_bytes());
            let text: Vec<u8> = lines.take(POOL_TEXT_LEN as usize).collect();
            let frame = compress_level(&text, Level::Fastest);
            let split: Vec<_> = Frames::new(&frame).map(Result::unwrap).collect();
            assert!(
                split.len() == 1 && split[0].method == Method::Lz && split[0].worth_a_thread(),
                "a pool frame is one coded frame worth a thread"
            );
            assert_eq!(decompress(&frame), Ok(text));
            frame
        };
        let (first, second) = (coded(1), coded(2));
        // One byte more declared than the tokens produce, the check value
        // recomputed over it, so only the decode can refuse the frame.
        let mut payload = first[HEADER_LEN..first.len() - CHECK_LEN].to_vec();
        let declared = codec::SELECTOR_LEN..codec::SELECTOR_LEN + size_of::<u32>();
        let len = u32::from_le_bytes(payload[declared.clone()].try_into().unwrap());
        payload[declared].copy_from_slice(&(len + 1).to_le_bytes());
        let corrupt = build_frame(Method::Lz, &[&payload]);
        assert!(matches!(
            decompress(&corrupt),
            Err(err) if err != Error::BadChecksum
        ));
        let mut damaged = second.clone();
        *damaged.last_mut().unwrap() ^= 1;
        let half = first[..first.len() / 2].to_vec();
        [first, second, corrupt, damaged, compress(b"hi"), half]
    });
    &POOL
}

#[test]
fn a_corrupt_frame_before_a_damaged_one_fails_the_stream_with_its_own_error() {
    let [first, second, corrupt, damaged, stored, _] = pool();
    let stream = [first, corrupt, second, damaged]
        .map(Vec::as_slice)
        .concat();
    assert_eq!(decompress(&stream), decompress(corrupt));
    let parts = [first, second, first, second, stored, first];
    let stream = parts.map(Vec::as_slice).concat();
    let plain: Vec<u8> = parts
        .iter()
        .flat_map(|part| decompress(part).unwrap())
        .collect();
    assert_eq!(decompress(&stream), Ok(plain));
}

fn apis_agree(frame: &[u8], input: &[u8]) -> Result<(), TestCaseError> {
    let via_decompress = decompress(frame).unwrap();
    prop_assert_eq!(&via_decompress, input);
    prop_assert_eq!(
        decompress_bounded(frame, codec::MAX_DECODED_LEN),
        Ok(via_decompress.clone())
    );
    let mut out = Vec::new();
    decompress_to_writer(frame, codec::MAX_DECODED_LEN, &mut out).unwrap();
    prop_assert_eq!(out, via_decompress);
    Ok(())
}
