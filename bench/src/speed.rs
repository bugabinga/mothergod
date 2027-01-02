//! CI speed gate over mothergod's single-thread decode cost on the
//! [`crate::baseline`] cases (issue #907: ROADMAP's SPEED floor was a
//! sentence nothing enforced), and the decode timers other tools share.
//!
//! The gate counts instructions, not time (issue #1184): `baseline_gate`
//! runs the cases' decode under callgrind ([`crate::instructions`]) and
//! divides the instructions `mothergod::decompress` executed by the bytes
//! it decoded. That count is one number on every CPU model the CI pool
//! hands out (JOURNAL S2-A196: equal to 560 instructions on an EPYC 7763
//! and a 9V74), where the time kernels it replaces spread up to 33.6%
//! within one model (S2-R36). It is not time: a change that trades
//! instructions for cache misses reads as a win here, so the finals pass
//! stays the decode rate of record.
//!
//! The committed number is [`BASELINE_DECODE_COST`]; [`slowdown`] reports a
//! measurement more than [`MAX_SLOWDOWN`] above it. The check is a ratchet on
//! the hermetic gate cases, not a direct test of a rate on Silesia: no
//! hermetic case reproduces Silesia's mix, so what the gate holds is that no
//! accepted slice makes decode cost more by more than the margin without
//! updating the constant and saying why.

use crate::baseline::Case;
use mothergod::Level;
use std::hint::black_box;
use std::time::Instant;

/// Runs per timed decode; the minimum is kept, because interference only
/// ever adds time.
pub(crate) const REPEATS: u32 = 5;

/// Decode cost of the committed codec, instructions per decoded byte:
/// `baseline_gate -- speed` at format version 31, whose default level writes
/// the cases that set it as `StaticTables` frames (ADR-0095), rustc 1.101.0,
/// valgrind 3.26.0, Ubuntu 26.04 (glibc 2.43), 90,250,636 instructions over
/// 550,000 bytes; version 30 read 459.05 a byte. Update it in the PR of
/// an accepted slowdown, and say why in the PR body, the way
/// `bench/baseline.json` moves for an accepted ratio trade.
pub const BASELINE_DECODE_COST: f64 = 164.09;

/// Fraction a measured decode cost may exceed [`BASELINE_DECODE_COST`]
/// before [`slowdown`] reports it. What moves the count without a change
/// to the decoder, each measured on the gate cases:
///
/// - run to run: 1.5e-6 under the pinned tunables (JOURNAL S2-A196);
/// - the runner's glibc: libc is 0.6% of the count pinned, so no glibc
///   moves it by more than that share, and 24.04 against 26.04 reads
///   8.8e-5 apart;
/// - the compiler: the toolchain is `stable`, so a release moves the
///   count on main with no PR. At `14ba879`, 1.97.0 to 1.98.0 moved it
///   by 0.00%, 1.98.0 to 1.99.0 by -0.82%, 1.99.0 to 1.100.1 by -1.06%,
///   1.100.1 to 1.101.0 by -0.07%.
///
/// 0.03 holds the largest single-release move read and libc's whole share
/// with room for a codegen regression past either, so a toolchain release
/// alone does not redden main, and a decoder change that costs 3% more
/// instructions does.
pub const MAX_SLOWDOWN: f64 = 0.03;

/// Wall time of one `decode` call, best of `REPEATS`. The last output is
/// compared with `expected` outside the timer, so no time is reported for
/// a decode that does not round-trip.
///
/// # Panics
///
/// Panics if the output differs from `expected`.
pub fn best_decode_seconds(mut decode: impl FnMut() -> Vec<u8>, expected: &[u8]) -> f64 {
    let mut best = f64::MAX;
    let mut decoded = Vec::new();
    for _ in 0..REPEATS {
        let start = Instant::now();
        decoded = black_box(decode());
        best = best.min(start.elapsed().as_secs_f64());
    }
    assert!(decoded == expected, "a timed decode must round-trip");
    best
}

/// Decode time summed over `cases`, each compressed once at `level` outside
/// the timer and timed by [`best_decode_seconds`], plus the total original
/// bytes. The level picks the frames and so the decoder timed: at
/// [`Level::Extreme`] a case whose `Method::Cm` frame is the smaller times
/// that path's walk.
///
/// # Panics
///
/// Panics if a case's own compressed form fails to decode to the case,
/// which would be a round-trip bug the `ratio` gate's tests catch first.
#[must_use]
pub fn decode_seconds(cases: &[Case], level: Level) -> (f64, usize) {
    let mut seconds = 0.0;
    let mut bytes = 0;
    for case in cases {
        let compressed = mothergod::compress_level(&case.data, level);
        seconds += best_decode_seconds(
            || {
                mothergod::decompress(black_box(&compressed))
                    .expect("a case's own compressed form decodes")
            },
            &case.data,
        );
        bytes += case.data.len();
    }
    (seconds, bytes)
}

/// Decodes every case once, each compressed first and round-tripped: the
/// child `baseline_gate -- speed` runs under callgrind, which counts
/// instructions and so needs no repeat to find a minimum.
///
/// Invariant the count relies on: every gate case is one frame, and a
/// stream of one frame decodes on the calling thread (`decompress`'s
/// batch starts no thread below two frames worth one). Callgrind collects
/// per thread inside `mothergod::decompress`, so a case of two such
/// frames would decode on threads it never counts.
///
/// # Panics
///
/// Panics if a case's own compressed form fails to decode to the case.
pub fn decode_once(cases: &[Case]) {
    for case in cases {
        let compressed = mothergod::compress(&case.data);
        let decoded = mothergod::decompress(black_box(&compressed))
            .expect("a case's own compressed form decodes");
        assert!(decoded == case.data, "a decode must round-trip");
    }
}

/// A cost past [`BASELINE_DECODE_COST`]'s margin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slowdown {
    /// The committed cost, [`BASELINE_DECODE_COST`].
    pub baseline: f64,
    /// The measured cost.
    pub measured: f64,
}

impl Slowdown {
    /// How far above the baseline the measurement sits, as a fraction.
    #[must_use]
    pub fn fraction(&self) -> f64 {
        self.measured / self.baseline - 1.0
    }
}

/// `Some` when `measured` exceeds `baseline` by more than `max_slowdown`
/// (a fraction). Faster than the baseline never reports.
#[must_use]
pub fn slowdown(baseline: f64, measured: f64, max_slowdown: f64) -> Option<Slowdown> {
    (measured > baseline * (1.0 + max_slowdown)).then_some(Slowdown { baseline, measured })
}

/// The median of `sorted`, ascending: the middle value of an odd count,
/// the mean of the two middle values of an even one.
///
/// # Panics
///
/// Panics if `sorted` is empty.
pub(crate) fn median_of_sorted(sorted: &[f64]) -> f64 {
    let len = sorted.len();
    if len % 2 == 1 {
        sorted[len / 2]
    } else {
        f64::midpoint(sorted[len / 2 - 1], sorted[len / 2])
    }
}

/// The spread of `sorted`, ascending and above zero: largest over smallest
/// less one.
///
/// # Panics
///
/// Panics if `sorted` is empty.
pub(crate) fn spread_of_sorted(sorted: &[f64]) -> f64 {
    sorted[sorted.len() - 1] / sorted[0] - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slowdown_reports_only_past_the_margin() {
        assert_eq!(
            slowdown(100.0, 125.0, 0.25),
            None,
            "the margin is inclusive"
        );
        assert_eq!(slowdown(100.0, 90.0, 0.25), None, "faster never reports");
        let reported = slowdown(100.0, 130.0, 0.25).expect("30% is past a 25% margin");
        assert!((reported.fraction() - 0.30).abs() < 1e-9);
    }

    #[test]
    fn decode_seconds_counts_every_case_byte() {
        let cases = [Case {
            name: "zeros",
            data: vec![0; 1000],
        }];
        for level in crate::field::LEVELS {
            let (seconds, bytes) = decode_seconds(&cases, level);
            assert_eq!(bytes, 1000, "{level:?}");
            assert!(seconds > 0.0, "{level:?}");
        }
    }

    #[test]
    #[should_panic(expected = "a timed decode must round-trip")]
    fn a_decode_that_does_not_round_trip_reports_no_time() {
        let _ = best_decode_seconds(|| vec![1, 2, 3], &[1, 2, 4]);
    }

    #[test]
    fn the_median_takes_the_middle_of_an_odd_count_and_averages_an_even_one() {
        assert_eq!(median_of_sorted(&[1.0, 2.0, 3.0]), 2.0);
        // The pair #1186 names: the lower middle value, 132.17, was the
        // wrong median.
        let even = median_of_sorted(&[130.39, 132.17, 132.39, 132.95]);
        assert!((even - 132.28).abs() < 1e-9, "{even}");
        assert!((spread_of_sorted(&[100.0, 125.0]) - 0.25).abs() < 1e-12);
    }

    #[test]
    fn the_margin_passes_a_toolchain_release_and_catches_a_decoder_slowdown() {
        // The largest single-release move MAX_SLOWDOWN's doc reads, as a
        // slowdown, with libc's whole share on top of it.
        let toolchain_and_libc = BASELINE_DECODE_COST * (1.0 + 0.0106 + 0.006);
        assert_eq!(
            slowdown(BASELINE_DECODE_COST, toolchain_and_libc, MAX_SLOWDOWN),
            None
        );
        assert!(
            slowdown(
                BASELINE_DECODE_COST,
                BASELINE_DECODE_COST * 1.031,
                MAX_SLOWDOWN
            )
            .is_some()
        );
    }
}
