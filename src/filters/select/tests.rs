use super::*;

/// Small-step lookup for an xorshift-free LCG-driven random walk:
/// wrapping-u8 equivalents of -2..=2, indexed by `seed % 5`. Table
/// form sidesteps signed/unsigned cast lints entirely, instead of
/// converting a signed step through `as`.
const WALK_STEPS: [u8; 5] = [0u8.wrapping_sub(2), 0u8.wrapping_sub(1), 0, 1, 2];

/// Advances `seed` (an LCG state) and returns the next
/// [`WALK_STEPS`] entry it selects.
fn next_step(seed: &mut u32) -> u8 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let index = usize::try_from((*seed >> 24) % 5).unwrap_or(0);
    WALK_STEPS[index]
}

const TWO: NonZeroUsize = NonZeroUsize::new(2).unwrap();

#[test]
fn entropy_counts_each_pair_once_per_first_byte() {
    // Pairs (0,0), (0,1), (1,1): byte 0 leads two pairs, byte 1 one, so
    // 1 + 1 + 0 bits over 3 transitions.
    let got = Order1::new().entropy(&[0, 0, 1, 1], NonZeroUsize::MIN);
    assert!((got - 2.0 / 3.0).abs() < 1e-12, "{got}");
}

#[test]
fn entropy_per_column_sees_what_one_column_does_not() {
    // Column 0 is constant and column 1 alternates: each column is
    // predictable on its own, the interleaved stream is not.
    let rows = [7, 0, 7, 1].repeat(100);
    let mut order1 = Order1::new();
    assert!(order1.entropy(&rows, NonZeroUsize::MIN) > 0.4);
    assert!(order1.entropy(&rows, TWO).abs() < 1e-12);
}

#[test]
fn entropy_scratch_is_all_zero_after_every_call() {
    let mut seed = 7u32;
    let noise: Vec<u8> = (0..4096).map(|_| next_step(&mut seed)).collect();
    let mut order1 = Order1::new();
    let first = order1.entropy(&noise, TWO);
    assert!(order1.pairs.iter().all(|&c| c == 0));
    assert!(order1.firsts.iter().all(|&c| c == 0));
    // A reused scratch scores exactly as a fresh one does.
    assert_eq!(order1.entropy(&noise, TWO).to_bits(), first.to_bits());
}

#[test]
fn entropy_matches_the_direct_pair_formula() {
    // The oracle prices each pair as `-count * log2(count / firsts)`, the
    // form the cached count prices replaced: the two agree to rounding.
    let mut seed = 11u32;
    let noise: Vec<u8> = (0..4096).map(|_| next_step(&mut seed)).collect();
    let mut pairs = std::collections::BTreeMap::<(u8, u8), u32>::new();
    let mut firsts = [0u32; 256];
    for w in noise.windows(2) {
        *pairs.entry((w[0], w[1])).or_default() += 1;
        firsts[usize::from(w[0])] += 1;
    }
    let bits: f64 = pairs
        .iter()
        .map(|(&(a, _), &n)| {
            let (n, total) = (f64::from(n), f64::from(firsts[usize::from(a)]));
            n * crate::surprisal(n / total)
        })
        .sum();
    let want = bits / 4095.0;
    let got = Order1::new().entropy(&noise, NonZeroUsize::MIN);
    assert!((got - want).abs() < 1e-9, "{got} vs {want}");
}

#[test]
fn entropy_prices_only_the_counts_it_meets() {
    // 20 bytes make 19 transitions, so no count passes 19 and the price
    // table stops there, not at the 16384 a probe can reach.
    let mut order1 = Order1::new();
    order1.entropy(&[3u8; 20], NonZeroUsize::MIN);
    assert_eq!(order1.surprisals.len(), 20);
}

#[test]
fn pick_always_includes_identity() {
    for data in [&b""[..], b"x", b"abababababababab", &[0u8; 5000]] {
        assert!(
            pick(data).contains(&Candidate::Identity),
            "no identity candidate for {data:?}"
        );
    }
}

#[test]
fn pick_selects_delta_for_columnar_drift() {
    // 4 independent small random walks, one per column, interleaved
    // row-major: consecutive same-column values (stride 4) differ
    // by a small step, but consecutive raw bytes belong to
    // unrelated walks and look noisy.
    let mut seeds = [0x1234_5678u32, 0x9abc_def0, 0x0f0f_f0f0, 0x1357_9bdf];
    let mut walk = [64u8, 96, 160, 200];
    let rows = 2000usize;
    let mut data = Vec::with_capacity(rows * 4);
    for _ in 0..rows {
        for col in 0..4 {
            walk[col] = walk[col].wrapping_add(next_step(&mut seeds[col]));
            data.push(walk[col]);
        }
    }
    let candidates = pick(&data);
    assert_eq!(
        candidates[0],
        Candidate::Delta(NonZeroUsize::new(4).unwrap())
    );
}

#[test]
fn pick_shortlists_bcj_for_opcode_dense_data() {
    let mut data = vec![0x90u8; 1000];
    for chunk in data.chunks_mut(20) {
        chunk[0] = 0xE8;
    }
    assert!(pick(&data).contains(&Candidate::Bcj));
}

#[test]
fn pick_does_not_shortlist_bcj_for_sparse_opcodes() {
    let data = vec![0x90u8; 100_000];
    assert!(!pick(&data).contains(&Candidate::Bcj));
}

#[test]
fn pick_skips_transpose_below_minimum_length() {
    let mut data = vec![0u8; MIN_TRANSPOSE_LEN - 1];
    for (i, b) in data.iter_mut().enumerate() {
        *b = u8::from(i % 4 == 0) * 200;
    }
    assert!(
        !pick(&data)
            .iter()
            .any(|c| matches!(c, Candidate::Transpose(_)))
    );
}

#[test]
fn pick_shortlists_transpose_for_column_structured_data() {
    // 8 independent small random walks, one per column, interleaved
    // row-major: the value at a given position stays close to the
    // same column's previous-row value, but jumps arbitrarily
    // relative to its raw immediate predecessor (a different
    // column's unrelated walk).
    let columns = 8usize;
    let mut seeds: Vec<u32> = (0..columns)
        .map(|c| {
            let c = u32::try_from(c).unwrap_or(0);
            0x9e37_79b9u32.wrapping_mul(c + 1)
        })
        .collect();
    let mut walk = vec![128u8; columns];
    let rows = 2000usize;
    let mut data = vec![0u8; columns * rows];
    for row in 0..rows {
        for col in 0..columns {
            walk[col] = walk[col].wrapping_add(next_step(&mut seeds[col]));
            data[row * columns + col] = walk[col];
        }
    }
    let candidates = pick(&data);
    assert!(
        candidates
            .iter()
            .any(|c| matches!(c, Candidate::Transpose(_))),
        "no transpose candidate; got {candidates:?}"
    );
}

#[test]
fn header_bytes_round_trip_every_candidate_kind() {
    for candidate in [
        Candidate::Identity,
        Candidate::Delta(NonZeroUsize::new(1).unwrap()),
        Candidate::Delta(NonZeroUsize::new(96).unwrap()),
        Candidate::Bcj,
        Candidate::Transpose(NonZeroUsize::new(2).unwrap()),
        Candidate::Transpose(NonZeroUsize::new(96).unwrap()),
        Candidate::Base64,
        Candidate::Reverse,
        Candidate::ReverseDelta(NonZeroUsize::new(1).unwrap()),
        Candidate::ReverseDelta(NonZeroUsize::new(96).unwrap()),
    ] {
        let bytes = candidate.to_header_bytes();
        assert_eq!(
            Candidate::from_header_bytes(bytes),
            Some(candidate),
            "round trip failed for {candidate:?} via {bytes:?}"
        );
    }
}

#[test]
fn header_bytes_reject_unknown_kind() {
    assert_eq!(Candidate::from_header_bytes([7, 0]), None);
    assert_eq!(Candidate::from_header_bytes([255, 255]), None);
}

#[test]
fn header_bytes_reject_zero_param_for_parameterized_kinds() {
    assert_eq!(Candidate::from_header_bytes([1, 0]), None);
    assert_eq!(Candidate::from_header_bytes([3, 0]), None);
    assert_eq!(Candidate::from_header_bytes([6, 0]), None);
}

#[test]
fn header_bytes_reject_nonzero_param_for_parameterless_kinds() {
    assert_eq!(Candidate::from_header_bytes([0, 1]), None);
    assert_eq!(Candidate::from_header_bytes([2, 1]), None);
    assert_eq!(Candidate::from_header_bytes([4, 1]), None);
    assert_eq!(Candidate::from_header_bytes([5, 1]), None);
}

#[test]
fn header_bytes_pin_each_kind_byte() {
    // The wire values `docs/format/SPEC.md` names: a kind renumbered
    // here is a format change.
    let one = NonZeroUsize::MIN;
    assert_eq!(Candidate::Identity.to_header_bytes(), [0, 0]);
    assert_eq!(Candidate::Delta(one).to_header_bytes(), [1, 1]);
    assert_eq!(Candidate::Bcj.to_header_bytes(), [2, 0]);
    assert_eq!(Candidate::Transpose(one).to_header_bytes(), [3, 1]);
    assert_eq!(Candidate::Base64.to_header_bytes(), [4, 0]);
    assert_eq!(Candidate::Reverse.to_header_bytes(), [5, 0]);
    assert_eq!(Candidate::ReverseDelta(one).to_header_bytes(), [6, 1]);
}

#[test]
fn output_len_is_the_filtered_length_except_for_base64() {
    for candidate in [
        Candidate::Identity,
        Candidate::Delta(NonZeroUsize::MIN),
        Candidate::Bcj,
        Candidate::Transpose(NonZeroUsize::MIN),
        Candidate::Reverse,
        Candidate::ReverseDelta(NonZeroUsize::MIN),
    ] {
        assert_eq!(candidate.output_len(1234), 1234, "{candidate:?}");
    }
    // Three filtered bytes re-wrap to four, a partial group to a padded one.
    for (filtered, output) in [(0, 0), (1, 4), (2, 4), (3, 4), (4, 8), (300, 400)] {
        assert_eq!(Candidate::Base64.output_len(filtered), output, "{filtered}");
    }
    // Past `u32::MAX`, which is why it answers `u64`.
    assert_eq!(Candidate::Base64.output_len(u32::MAX), 5_726_623_060);
}

#[test]
fn pick_shortlists_base64_exactly_for_canonical_base64() {
    let wrapped = b"aGVsbG8gd29ybGQ=".as_slice();
    assert!(pick(wrapped).contains(&Candidate::Base64));
    assert!(pick(wrapped).contains(&Candidate::Identity));
    assert!(!pick(b"not base64 data!").contains(&Candidate::Base64));
    // One byte short of a whole group.
    assert!(!pick(&wrapped[..wrapped.len() - 1]).contains(&Candidate::Base64));
    assert!(!pick(&[]).contains(&Candidate::Base64));
}

#[test]
fn pick_shortlists_reverse_for_every_input() {
    // No entropy proxy sees its gain (JOURNAL S2-A119), so only the trial
    // encode decides, on empty input and one byte included.
    for data in [&[][..], b"x", b"not base64 data!", &[0u8; 5000]] {
        assert!(
            pick(data).contains(&Candidate::Reverse),
            "{} bytes",
            data.len()
        );
    }
}

#[test]
fn pick_shortlists_reverse_delta_at_the_stride_the_reversed_tail_ranks_first() {
    // 4 interleaved random walks, as in pick_selects_delta_for_columnar_drift.
    let mut seeds = [0x1234_5678u32, 0x9abc_def0, 0x0f0f_f0f0, 0x1357_9bdf];
    let mut walk = [64u8, 96, 160, 200];
    let mut data = Vec::new();
    for _ in 0..2000 {
        for col in 0..4 {
            walk[col] = walk[col].wrapping_add(next_step(&mut seeds[col]));
            data.push(walk[col]);
        }
    }
    assert!(pick(&data).contains(&Candidate::ReverseDelta(NonZeroUsize::new(4).unwrap())));
}

#[test]
fn pick_skips_reverse_delta_where_no_stride_beats_identity() {
    // Identity ties every stride on constant bytes and ranks first, as it
    // does on an empty or one-byte input.
    for data in [&[][..], b"x", &[0u8; 5000]] {
        assert!(
            !pick(data)
                .iter()
                .any(|c| matches!(c, Candidate::ReverseDelta(_))),
            "{} bytes",
            data.len()
        );
    }
}
