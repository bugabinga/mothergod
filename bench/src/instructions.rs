//! Decode cost in instructions, the unit of the speed gate since #1184's
//! step 2: no calibration kernel, so no per-CPU spread to spend.
//!
//! `baseline_gate -- speed` and `check` run the binary's own `decode-once`
//! mode under `valgrind --tool=callgrind`, collecting only inside
//! `mothergod::decompress`, and read callgrind's `Collected` total from
//! stderr. The total, not a per-object sum, is the figure: it carries no
//! parse of callgrind's file, and its only run-to-run variation is libc's,
//! which [`PINNED_TUNABLES`] pins (JOURNAL S2-A196: 1.5e-6 across three
//! runs, equal to 560 instructions across an EPYC 7763 and a 9V74).
//!
//! This module holds the arguments, the arithmetic and the line format;
//! the binary owns the process, and [`crate::speed`] the gate's constants.

use std::ffi::OsString;
use std::path::Path;

/// The function callgrind collects inside, by its demangled name. It is
/// the crate's one decode entry, so a frame's cost is every instruction
/// from the header to the last output byte and nothing the harness spends
/// compressing the cases.
pub const COLLECT_FUNCTION: &str = "mothergod::decompress";

/// The value of `GLIBC_TUNABLES` the run sets: `memcpy` and friends pick
/// their variant by CPU feature, so a model with AVX-512 and one without
/// would otherwise differ in libc alone (1.6% of the total). Pinned, libc
/// is 0.6% of the total and the same on every model read so far.
pub const PINNED_TUNABLES: &str = "glibc.cpu.hwcaps=-AVX2_Usable,-ERMS,-FSRM,-AVX512F_Usable";

/// Text before the count in callgrind's final stderr line, which valgrind
/// prefixes with `==<pid>== `.
const COLLECTED_PREFIX: &str = "Collected :";

/// The arguments of the `valgrind` that runs `binary`'s `decode-once` mode
/// and writes its profile to `out_file`.
#[must_use]
pub fn valgrind_args(out_file: &Path, binary: &Path) -> Vec<OsString> {
    let mut callgrind_out = OsString::from("--callgrind-out-file=");
    callgrind_out.push(out_file);
    vec![
        "--tool=callgrind".into(),
        format!("--toggle-collect={COLLECT_FUNCTION}").into(),
        callgrind_out,
        binary.into(),
        "decode-once".into(),
    ]
}

/// The instructions callgrind collected, from the first `Collected :` line
/// of its stderr, or `None` when it holds none or a count that is not a
/// whole number. A run that collected nothing is `Some(0)`; the caller
/// decides that is no reading.
#[must_use]
pub fn parse_collected(stderr: &str) -> Option<u64> {
    stderr.lines().find_map(|line| {
        let (_, rest) = line.split_once(COLLECTED_PREFIX)?;
        rest.split_whitespace().next()?.parse().ok()
    })
}

/// `total` instructions per decoded byte, the decode cost the speed gate
/// compares with `speed::BASELINE_DECODE_COST`.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    reason = "a total under 2^53 instructions is a decode of years"
)]
pub fn per_byte(total: u64, bytes: usize) -> f64 {
    total as f64 / bytes as f64
}

/// Text before the cost in an [`instructions_line`].
const LINE_PREFIX: &str = "bench speed gate: decode cost ";

/// The line `baseline_gate -- speed` and `check` print: [`per_byte`] of
/// `total` over `bytes` to two places, then both counts, so a reader can
/// redo the division.
#[must_use]
pub fn instructions_line(total: u64, bytes: usize) -> String {
    format!(
        "{LINE_PREFIX}{:.2} instructions/byte, {total} over {bytes} bytes",
        per_byte(total, bytes)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What callgrind prints on stderr for a run that collected, abridged.
    const STDERR: &str = "\
==4242== Callgrind, a call-graph generating cache profiler
==4242== Command: target/release/baseline_gate decode-once
==4242==
==4242== Events    : Ir
==4242== Collected : 1441737320
==4242==
==4242== I   refs:      1,441,737,320
";

    #[test]
    fn the_collected_total_is_read_past_valgrinds_pid_prefix() {
        assert_eq!(parse_collected(STDERR), Some(1_441_737_320));
    }

    #[test]
    fn a_stderr_without_a_whole_collected_count_is_no_reading() {
        assert_eq!(parse_collected(""), None);
        assert_eq!(parse_collected("==1== Events    : Ir\n"), None);
        assert_eq!(parse_collected("==1== Collected : \n"), None);
        assert_eq!(parse_collected("==1== Collected : 1.5e9\n"), None);
        assert_eq!(parse_collected("==1== Collected : -3\n"), None);
    }

    #[test]
    fn the_run_collects_inside_decompress_alone_and_names_its_mode() {
        let args = valgrind_args(Path::new("/tmp/cg.out"), Path::new("/bin/gate"));
        let args: Vec<_> = args.iter().map(|arg| arg.to_string_lossy()).collect();
        assert_eq!(
            args,
            [
                "--tool=callgrind",
                "--toggle-collect=mothergod::decompress",
                "--callgrind-out-file=/tmp/cg.out",
                "/bin/gate",
                "decode-once",
            ]
        );
    }

    #[test]
    fn the_line_states_the_division_it_made() {
        assert_eq!(
            instructions_line(1_000_000, 400),
            "bench speed gate: decode cost 2500.00 instructions/byte, \
             1000000 over 400 bytes"
        );
    }
}
