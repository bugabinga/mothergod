//! Formats a held-out-final report (`research/corpus/POLICY.md`'s
//! Silesia/Canterbury tier): per-file bits/byte for `mothergod::compress`
//! plus the pinned reference compressors (gzip, zstd -19, xz -9e), and the
//! same numbers aggregated across the whole corpus.
//!
//! Deliberately free of the corpus-fetch/process-spawning I/O
//! (`crate::corpus`, `crate::reference`) so it builds and tests under the
//! default feature set, unlike the two modules it composes; the
//! `finals_report` binary (behind the `corpus-fetch` feature,
//! `research/JOURNAL.md` remaining S2-D1 scope: "a gzip/zstd/xz reference
//! column and real Silesia/Canterbury numbers") is the only caller that
//! brings all three together.

use crate::baseline::bits_per_byte;
use crate::graph::escape_markdown_cell;
use crate::regret;
use std::fmt::Write as _;

/// One held-out-final file's original size plus every compressor's
/// compressed size, all measured on the exact same bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct FileMeasurement {
    /// File name inside its corpus, e.g. `"alice29.txt"`.
    pub name: String,
    /// Original (uncompressed) byte length.
    pub original_len: usize,
    /// `mothergod::compress(data).len()`.
    pub mothergod_len: usize,
    /// Compressed length under `gzip -9`.
    pub gzip_len: usize,
    /// Compressed length under `zstd -19`.
    pub zstd_len: usize,
    /// Compressed length under `xz -9e`.
    pub xz_len: usize,
    /// Wall-clock seconds `mothergod::compress(data)` took in its own
    /// process with nothing else running (`measure_all` times one file at
    /// a time), the quickest of [`crate::reference::DEFAULT_PASSES`]
    /// timings. SPEED scorecard input (ROADMAP.md).
    pub encode_secs: f64,
    /// Wall-clock seconds `mothergod::decompress` took on the bytes
    /// `mothergod::compress` produced, the quickest of
    /// [`crate::reference::DEFAULT_PASSES`] timings. Below-floor decode
    /// (ROADMAP.md: `>=1 MB/s`) is a finding this report surfaces, not a
    /// check it enforces; the speed gate (`crate::speed`) holds the
    /// hermetic cases.
    pub decode_secs: f64,
    /// Peak resident set, KiB, of the larger of the compress and decompress
    /// processes, read by `/usr/bin/time -f %M` as the competitors' is.
    pub peak_rss_kib: u64,
}

/// Reference-compressor version strings, named in the report so a reader
/// knows exactly which build produced its numbers
/// (`research/corpus/POLICY.md`: "Reference compressors: zstd -19 and
/// xz -9e at pinned versions" — this crate doesn't pin the installed
/// binary itself, only the flags, so the report names the version that
/// actually ran instead).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versions {
    /// `gzip --version`'s first line.
    pub gzip: String,
    /// `zstd --version`'s first line.
    pub zstd: String,
    /// `xz --version`'s first line.
    pub xz: String,
    /// Each of [`crate::field::picked_levels`] as `(label, version)`: the
    /// row's label, `bzip2 -9`, and its tool's version line. A
    /// frontier row, not a ratio column.
    pub picked_levels: Vec<(String, String)>,
}

/// The report-header facts that aren't the corpus or the measurements
/// themselves, grouped so [`format_report`] takes one argument for "what
/// conditions produced this report" instead of three loose strings
/// (`clippy::too_many_arguments`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provenance<'a> {
    /// Reference-compressor version strings.
    pub versions: &'a Versions,
    /// `crate::reference::machine_info()`'s description of the hardware
    /// the encode/decode MB/s columns were measured on (issue #432): a
    /// throughput number is only comparable to another number from the
    /// same line, never to one from the internet, so the report says which
    /// machine it is.
    pub machine: &'a str,
}

/// One compressor's bits/byte across all of `measurements`, aggregated as
/// total compressed bytes over total original bytes — not an average of
/// per-file ratios, which would over-weight small files relative to their
/// share of the corpus (CLAUDE.md rule 4: an honest whole-corpus number
/// alongside the named per-file ones, not a second, differently-weighted
/// metric wearing the same label).
fn aggregate_bpb(
    measurements: &[FileMeasurement],
    compressed_len: impl Fn(&FileMeasurement) -> usize,
) -> f64 {
    let total_original: usize = measurements.iter().map(|m| m.original_len).sum();
    let total_compressed: usize = measurements.iter().map(compressed_len).sum();
    bits_per_byte(total_compressed, total_original)
}

/// Decimal MB/s (`10^6` bytes, matching this crate's existing "5.3 MB"
/// file-size convention), `bytes` over `secs`. `0.0` for a non-positive
/// `secs` rather than an infinity a markdown table can't render sensibly;
/// real measurements never hit that path since every measured
/// compress/decompress call takes strictly positive wall-clock time.
#[allow(
    clippy::cast_precision_loss,
    reason = "byte counts here stay far below 2^53"
)]
pub(crate) fn mb_per_sec(bytes: usize, secs: f64) -> f64 {
    if secs <= 0.0 {
        0.0
    } else {
        bytes as f64 / 1_000_000.0 / secs
    }
}

/// Aggregate MB/s across `measurements`: total original bytes over total
/// wall-clock seconds, the same byte-weighted-not-averaged shape
/// [`aggregate_bpb`] uses and for the same reason (CLAUDE.md rule 4).
fn aggregate_mb_per_sec(
    measurements: &[FileMeasurement],
    secs: impl Fn(&FileMeasurement) -> f64,
) -> f64 {
    let total_original: usize = measurements.iter().map(|m| m.original_len).sum();
    let total_secs: f64 = measurements.iter().map(secs).sum();
    mb_per_sec(total_original, total_secs)
}

/// Renders `measurements` (any order; sorted internally by file name) as a
/// markdown report: an "as of"/provenance header naming the corpus and the
/// reference-compressor versions, a per-file table, and an aggregate row.
///
/// `corpus_name` and `corpus_provenance` are free text, not escaped for
/// markdown table syntax — they belong in prose, not a table cell, and
/// callers pass fixed strings, not attacker-controlled input. `generator_bin`
/// names the `bench` binary that produced this report (e.g.
/// `"finals_report"`), so the header's regeneration command matches
/// whichever caller actually ran — one `format_report` shared across every
/// held-out-final corpus, per corpus its own binary and command line.
/// `provenance` carries the report-conditions facts ([`Provenance`]).
#[must_use]
pub fn format_report(
    corpus_name: &str,
    corpus_provenance: &str,
    generated_at: &str,
    measurements: &[FileMeasurement],
    generator_bin: &str,
    provenance: &Provenance<'_>,
) -> String {
    let Provenance { versions, machine } = provenance;
    let mut ordered: Vec<&FileMeasurement> = measurements.iter().collect();
    ordered.sort_by(|a, b| a.name.cmp(&b.name));

    let picked_levels = versions
        .picked_levels
        .iter()
        .map(|(label, version)| format!("`{version}` ({label})"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut out = String::new();
    writeln!(
        out,
        "<!-- Generated by `cargo run -p mothergod-bench --release --features \
         corpus-fetch --bin {generator_bin}`. Do not hand-edit; re-run the \
         generator instead. -->\n"
    )
    .expect("writing to a String never fails");
    writeln!(out, "# {corpus_name} held-out-final snapshot\n")
        .expect("writing to a String never fails");
    writeln!(
        out,
        "As of {generated_at}. Corpus: {corpus_provenance} \
         (`research/corpus/POLICY.md`'s held-out finals, fetched and \
         pin-verified by `bench::corpus`, never committed). Reference \
         compressors, versions as actually run: `{}` (gzip -9), `{}` \
         (zstd -19), `{}` (xz -9e), and the frontier's other tools \
         {picked_levels}; \
         `research/corpus/POLICY.md` pins the flags, not the installed \
         binary, so this line is the version record CLAUDE.md rule 4 asks \
         for. `regret` is mothergod's \
         bits/byte minus the stronger (lower) of zstd/xz on the same \
         file, positive meaning mothergod does worse \
         (`research/corpus/POLICY.md`, \"Growing the corpus\").\n\n\
         The `mothergod encode MB/s`/`mothergod decode MB/s` columns are \
         indicative of this one machine only, not a cross-machine claim: \
         {machine}. Each file was timed in {passes} passes over the corpus \
         and keeps each process's quickest time (issue #2329).\n",
        versions.gzip,
        versions.zstd,
        versions.xz,
        passes = crate::reference::DEFAULT_PASSES,
    )
    .expect("writing to a String never fails");

    writeln!(
        out,
        "| file | bytes | mothergod b/B | gzip -9 b/B | zstd -19 b/B | xz -9e b/B | regret | \
         mothergod encode MB/s | mothergod decode MB/s |"
    )
    .expect("writing to a String never fails");
    writeln!(out, "|---|---|---|---|---|---|---|---|---|")
        .expect("writing to a String never fails");
    for m in &ordered {
        let mg = bits_per_byte(m.mothergod_len, m.original_len);
        let gz = bits_per_byte(m.gzip_len, m.original_len);
        let zs = bits_per_byte(m.zstd_len, m.original_len);
        let xz = bits_per_byte(m.xz_len, m.original_len);
        let encode_mbps = mb_per_sec(m.original_len, m.encode_secs);
        let decode_mbps = mb_per_sec(m.original_len, m.decode_secs);
        writeln!(
            out,
            "| `{}` | {} | {mg:.6} | {gz:.6} | {zs:.6} | {xz:.6} | {:+.6} | {encode_mbps:.3} | \
             {decode_mbps:.3} |",
            escape_markdown_cell(&m.name),
            m.original_len,
            regret(mg, zs, xz),
        )
        .expect("writing to a String never fails");
    }

    let total_original: usize = ordered.iter().map(|m| m.original_len).sum();
    let aggregate_mothergod = aggregate_bpb(measurements, |m| m.mothergod_len);
    let aggregate_gzip = aggregate_bpb(measurements, |m| m.gzip_len);
    let aggregate_zstd = aggregate_bpb(measurements, |m| m.zstd_len);
    let aggregate_xz = aggregate_bpb(measurements, |m| m.xz_len);
    let aggregate_encode_mbps = aggregate_mb_per_sec(measurements, |m| m.encode_secs);
    let aggregate_decode_mbps = aggregate_mb_per_sec(measurements, |m| m.decode_secs);
    writeln!(
        out,
        "| **aggregate ({} files)** | {total_original} | **{aggregate_mothergod:.6}** | \
         **{aggregate_gzip:.6}** | **{aggregate_zstd:.6}** | **{aggregate_xz:.6}** | **{:+.6}** | \
         **{aggregate_encode_mbps:.3}** | **{aggregate_decode_mbps:.3}** |",
        ordered.len(),
        regret(aggregate_mothergod, aggregate_zstd, aggregate_xz),
    )
    .expect("writing to a String never fails");

    out
}

#[cfg(test)]
mod tests {
    use super::{FileMeasurement, Provenance, Versions, format_report};

    fn sample_measurements() -> Vec<FileMeasurement> {
        vec![
            FileMeasurement {
                name: "zeta.txt".to_string(),
                original_len: 1000,
                mothergod_len: 400,
                gzip_len: 500,
                zstd_len: 450,
                xz_len: 420,
                encode_secs: 0.001,
                decode_secs: 0.0005,
                peak_rss_kib: 1024,
            },
            FileMeasurement {
                name: "alpha.txt".to_string(),
                original_len: 2000,
                mothergod_len: 900,
                gzip_len: 1000,
                zstd_len: 950,
                xz_len: 920,
                encode_secs: 0.002,
                decode_secs: 0.001,
                peak_rss_kib: 2048,
            },
        ]
    }

    fn sample_versions() -> &'static Versions {
        static VERSIONS: std::sync::OnceLock<Versions> = std::sync::OnceLock::new();
        VERSIONS.get_or_init(|| Versions {
            gzip: "gzip 1.12".to_string(),
            zstd: "*** Zstandard CLI (64-bit) v1.5.7 ***".to_string(),
            xz: "xz (XZ Utils) 5.4.5".to_string(),
            picked_levels: [
                (
                    "bzip2 -9",
                    "bzip2, a block-sorting file compressor.  Version 1.0.8, 13-Jul-2019.",
                ),
                ("brotli -q 11", "brotli 1.2.0"),
                ("bzip3 -b 16", "bzip3 1.5.3"),
                (
                    "kanzi -l 8 -j 4",
                    "Kanzi 2.6.0 (89e968c3e6fb) (c) Frederic Langlet",
                ),
            ]
            .map(|(label, version)| (label.to_string(), version.to_string()))
            .into(),
        })
    }

    fn sample_provenance() -> Provenance<'static> {
        Provenance {
            versions: sample_versions(),
            machine: "test machine, 1 logical core(s)",
        }
    }

    #[test]
    fn format_report_sorts_files_by_name() {
        let report = format_report(
            "Canterbury",
            "corpus.canterbury.ac.nz",
            "2026-08-25T00:00:00Z",
            &sample_measurements(),
            "finals_report",
            &sample_provenance(),
        );
        assert!(
            report.find("alpha.txt").unwrap() < report.find("zeta.txt").unwrap(),
            "expected alpha.txt before zeta.txt: {report}"
        );
    }

    #[test]
    fn format_report_names_the_corpus_and_versions() {
        let report = format_report(
            "Canterbury",
            "corpus.canterbury.ac.nz",
            "2026-08-25T00:00:00Z",
            &sample_measurements(),
            "finals_report",
            &sample_provenance(),
        );
        assert!(report.contains("Canterbury"));
        assert!(report.contains("corpus.canterbury.ac.nz"));
        assert!(report.contains("gzip 1.12"));
        assert!(report.contains("v1.5.7"));
        assert!(report.contains("5.4.5"));
        assert!(report.contains("Version 1.0.8, 13-Jul-2019.` (bzip2 -9)"));
        assert!(report.contains(
            "`brotli 1.2.0` (brotli -q 11), `bzip3 1.5.3` (bzip3 -b 16), \
             `Kanzi 2.6.0 (89e968c3e6fb) (c) Frederic Langlet` (kanzi -l 8 -j 4); "
        ));
    }

    #[test]
    fn format_report_names_the_machine_the_throughput_columns_ran_on() {
        let report = format_report(
            "Canterbury",
            "corpus.canterbury.ac.nz",
            "2026-08-25T00:00:00Z",
            &sample_measurements(),
            "finals_report",
            &sample_provenance(),
        );
        assert!(
            report.contains("test machine, 1 logical core(s)"),
            "expected the machine description next to the MB/s columns: {report}"
        );
        let passes = crate::reference::DEFAULT_PASSES;
        assert!(
            report.contains(&format!("timed in {passes} passes over the corpus")),
            "expected the per-file pass count next to the MB/s columns: {report}"
        );
    }

    #[test]
    fn format_report_names_its_generator_binary() {
        let report = format_report(
            "Silesia",
            "sun.aei.polsl.pl",
            "2026-08-25T00:00:00Z",
            &sample_measurements(),
            "silesia_report",
            &sample_provenance(),
        );
        assert!(
            report.contains("--bin silesia_report`"),
            "expected the regeneration command to name silesia_report: {report}"
        );
    }

    #[test]
    fn format_report_aggregate_is_total_bytes_not_average_of_ratios() {
        // alpha: 900/2000 = 3.6 b/B; zeta: 400/1000 = 3.2 b/B. A naive
        // average of the two ratios would read 3.4; the correct aggregate
        // (1300 compressed / 3000 original * 8) is 3.466667.
        let report = format_report(
            "Canterbury",
            "corpus.canterbury.ac.nz",
            "2026-08-25T00:00:00Z",
            &sample_measurements(),
            "finals_report",
            &sample_provenance(),
        );
        assert!(
            report.contains("3.466667"),
            "expected the byte-weighted aggregate, got: {report}"
        );
        assert!(
            !report.contains("**3.400000**"),
            "aggregate must not be a naive average of per-file ratios: {report}"
        );
    }

    #[test]
    fn format_report_aggregate_row_names_the_file_count() {
        let report = format_report(
            "Canterbury",
            "corpus.canterbury.ac.nz",
            "2026-08-25T00:00:00Z",
            &sample_measurements(),
            "finals_report",
            &sample_provenance(),
        );
        assert!(report.contains("aggregate (2 files)"));
    }

    #[test]
    fn format_report_handles_no_measurements() {
        let report = format_report(
            "Canterbury",
            "corpus.canterbury.ac.nz",
            "2026-08-25T00:00:00Z",
            &[],
            "finals_report",
            &sample_provenance(),
        );
        assert!(report.contains("aggregate (0 files)"));
        // 0/0 bytes: `bits_per_byte` returns 0.0 for a zero original length.
        assert!(report.contains("**0.000000**"));
    }

    #[test]
    fn format_report_escapes_a_pipe_in_a_file_name() {
        let measurements = vec![FileMeasurement {
            name: "weird|name.txt".to_string(),
            original_len: 10,
            mothergod_len: 5,
            gzip_len: 6,
            zstd_len: 6,
            xz_len: 6,
            encode_secs: 0.001,
            decode_secs: 0.0005,
            peak_rss_kib: 1024,
        }];
        let report = format_report(
            "Canterbury",
            "corpus.canterbury.ac.nz",
            "2026-08-25T00:00:00Z",
            &measurements,
            "finals_report",
            &sample_provenance(),
        );
        assert!(report.contains(r"weird\|name.txt"));
    }
}
