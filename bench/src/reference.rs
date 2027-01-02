//! Shells out to the pinned reference compressors
//! (`research/corpus/POLICY.md`: "Reference compressors: zstd -19 and
//! xz -9e at pinned versions") plus gzip, measuring compressed size on the
//! same bytes [`crate::finals`] measures `mothergod::compress` on. Only
//! meaningful alongside a held-out-final fetch (`crate::corpus`, gated
//! behind `corpus-fetch`), but this module itself has no such dependency
//! and compiles in CLAUDE.md's required checks like any other.

use crate::field::{
    Competitor, FieldPoint, LEVELS, Tool, competitors, level_label, measure, measure_mothergod,
    picked_levels,
};
use crate::finals::{FileMeasurement, Versions};
use crate::frontier::{Machine, Row, format_level_section, format_section, rows_to_retime};
use mothergod::Level;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicU64, Ordering};

/// Writes `data` to a fresh file under `std::env::temp_dir()`, unique per
/// call (an atomic counter, not a hash of `data`) so concurrent
/// measurements on identical bytes never collide.
pub(crate) fn write_temp_file(data: &[u8], label: &str) -> io::Result<PathBuf> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("mothergod-bench-reference-{label}-{n}"));
    std::fs::write(&path, data)?;
    Ok(path)
}

/// Runs `cmd args <input_path>`, returning what it wrote to stdout.
///
/// Reads the input from a file argument rather than piping it over stdin:
/// gzip/zstd/xz all accept a filename plus `-c` to keep the compressed
/// form on stdout, and a file argument sidesteps the stdin/stdout pipe
/// deadlock a multi-megabyte write risks under `Command::output()`, which
/// captures stdout only after the child exits and never hands back a
/// stdin handle to write into concurrently.
fn run_to_stdout(cmd: &str, args: &[&str], input_path: &Path) -> io::Result<Vec<u8>> {
    let output = Command::new(cmd).args(args).arg(input_path).output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "{cmd} {args:?} {} exited with {}: {}",
            input_path.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(output.stdout)
}

/// Compressed byte length of `data` under `cmd` invoked with `args` (e.g.
/// `("gzip", &["-9", "-c"])`), via a temp file so the same bytes never
/// need to round-trip through this process's own stdin pipe. The temp
/// file is removed before returning, on both the success and error path.
///
/// # Errors
///
/// Returns an error if the temp file can't be written, `cmd` isn't on
/// `PATH`, or `cmd` exits non-zero.
pub fn compressed_len(cmd: &str, args: &[&str], data: &[u8]) -> io::Result<usize> {
    let path = write_temp_file(data, cmd)?;
    let result = run_to_stdout(cmd, args, &path);
    let _ = std::fs::remove_file(&path);
    Ok(result?.len())
}

/// `date -u`'s current UTC timestamp, `YYYY-MM-DDTHH:MM:SSZ`, the same
/// shape `site-status/src/bin/generate.rs` stamps `site/status-data.json`
/// with. Shelling out rather than a `SystemTime`-to-calendar conversion:
/// this crate's `corpus-fetch` feature already carries five dependencies:
/// pulling in a datetime crate just for one timestamp isn't worth a sixth.
/// Shared by every held-out-final report binary (`finals_report`,
/// `silesia_report`) rather than each defining its own copy.
///
/// # Errors
///
/// Returns an error if `date` isn't on `PATH`, exits non-zero, or its
/// output isn't valid UTF-8.
pub fn generated_at() -> io::Result<String> {
    let output = Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%SZ"])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "date -u exited with {}",
            output.status
        )));
    }
    String::from_utf8(output.stdout)
        .map(|s| s.trim().to_string())
        .map_err(|err| io::Error::other(format!("date produced non-UTF-8 output: {err}")))
}

/// Best-effort description of the machine [`measure_all`] ran on: CPU
/// model, logical core count, whether the process looks like it ran on a
/// CI runner, and the timing shape, including the threads one mothergod
/// decode may use (issue #2271), because a decode MB/s is a multi-core rate
/// for a file of two or more frames since #2270 and #2288. Named in the
/// report next to the throughput columns (issue #432): an MB/s number
/// without its hardware is the same defect CLAUDE.md rule 4 already
/// forbids for a bits/byte number without its corpus, so a reader compares
/// mothergod runs to each other, never to a number from an unnamed
/// machine.
///
/// `CI` is the convention every major CI system exports (GitHub Actions,
/// GitLab, Travis, `CircleCI`); its absence just means "not detected as CI",
/// not "definitely a developer machine".
#[must_use]
pub fn machine_info() -> String {
    let cpu = cpu_model().unwrap_or_else(|| "unknown CPU".to_string());
    let cores = std::thread::available_parallelism().map_or(0, std::num::NonZeroUsize::get);
    let runner = if std::env::var_os("CI").is_some() {
        "CI runner"
    } else {
        "non-CI machine"
    };
    let threads = decode_threads(cores);
    format!(
        "{cpu}, {cores} logical core(s), {runner}, mothergod timed one file at a time, \
         its decode on up to {threads} thread(s), one per 16 MiB frame \
         (`mothergod::MAX_CONCURRENT_DECODES`), no other measurement running \
         (`reference::measure_all`)"
    )
}

/// The most threads one mothergod decode runs on, given the machine's
/// logical `cores`: one per frame up to [`mothergod::MAX_CONCURRENT_DECODES`]
/// and at most one per core. An unknown count (`0`) is one, as the library
/// decodes serially when it cannot read the cores.
fn decode_threads(cores: usize) -> usize {
    mothergod::MAX_CONCURRENT_DECODES.min(cores.max(1))
}

/// `/proc/cpuinfo`'s `model name` field. `None` if unreadable or absent
/// (e.g. a non-x86 kernel that doesn't populate the field), in which case
/// [`machine_info`] falls back to a plain "unknown CPU" rather than
/// failing the whole report over a cosmetic field.
#[cfg(target_os = "linux")]
#[must_use]
pub fn cpu_model() -> Option<String> {
    let text = std::fs::read_to_string("/proc/cpuinfo").ok()?;
    text.lines()
        .find(|line| line.starts_with("model name"))
        .and_then(|line| line.split_once(':'))
        .map(|(_, value)| value.trim().to_string())
}

/// `sysctl -n machdep.cpu.brand_string`, macOS's equivalent of Linux's
/// `/proc/cpuinfo` model name.
#[cfg(target_os = "macos")]
#[must_use]
pub fn cpu_model() -> Option<String> {
    let output = Command::new("sysctl")
        .args(["-n", "machdep.cpu.brand_string"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    (!text.is_empty()).then_some(text)
}

/// Every other target: `PROCESSOR_IDENTIFIER` (set by Windows) if present,
/// else `None`.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[must_use]
pub fn cpu_model() -> Option<String> {
    std::env::var("PROCESSOR_IDENTIFIER").ok()
}

/// First non-blank line of `cmd --version`'s output, trimmed: stdout's, or
/// stderr's when stdout is empty or a bzip2 stream. Names which build
/// produced a reference number: `research/corpus/POLICY.md` pins the flags
/// (`zstd -19`, `xz -9e`), not the installed binary version, so a report
/// quoting these numbers carries this line as its honesty record (CLAUDE.md
/// rule 4).
///
/// # Errors
///
/// Returns an error if `cmd` isn't on `PATH` or produced no output on
/// either stream.
pub fn tool_version(cmd: &str) -> io::Result<String> {
    version_under(cmd, "--version")
}

/// [`tool_version`] under the flag `cmd` prints its version for.
fn version_under(cmd: &str, flag: &str) -> io::Result<String> {
    let output = Command::new(cmd).arg(flag).output()?;
    version_line(&output.stdout, &output.stderr)
        .ok_or_else(|| io::Error::other(format!("{cmd} {flag} produced no output")))
}

/// [`tool_version`]'s stream choice, apart from the process so a test
/// reaches every arm on any host. Some bzip2 1.0.8 builds print the version to stderr and then compress
/// the empty stdin to stdout, so stdout starting with `BZh` (the stream
/// magic) is data, never a version (#2348).
fn version_line(stdout: &[u8], stderr: &[u8]) -> Option<String> {
    let text = if stdout.is_empty() || stdout.starts_with(b"BZh") {
        String::from_utf8_lossy(stderr)
    } else {
        String::from_utf8_lossy(stdout)
    };
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(str::to_string)
}

/// [`tool_version`] of every tool a finals report names in its header: the
/// three pinned reference compressors and [`picked_levels`]'s tools.
///
/// # Errors
///
/// Returns every failed probe in one message if any fails.
pub fn versions() -> Result<Versions, String> {
    let mut failures = Vec::new();
    let mut probe = |tool: Tool| {
        version_under(tool.command(), tool.version_flag()).unwrap_or_else(|err| {
            failures.push(format!("{}: {err}", tool.command()));
            String::new()
        })
    };
    let [gzip, zstd, xz] = [Tool::Gzip, Tool::Zstd, Tool::Xz].map(&mut probe);
    let picked_levels = picked_levels()
        .into_iter()
        .map(|competitor| (competitor.label(), probe(competitor.tool)))
        .collect();
    if failures.is_empty() {
        Ok(Versions {
            gzip,
            zstd,
            xz,
            picked_levels,
        })
    } else {
        Err(format!(
            "failed to read a compressor's version: {}",
            failures.join("; ")
        ))
    }
}

/// gzip's pinned arguments: level 9 as POLICY.md pins it, `-n` so the
/// header stores neither the input's file name nor its mtime, else the
/// temp file's name length moves the compressed length by a byte per
/// character (#1326). Zstd and xz store neither.
const GZIP_ARGS: [&str; 3] = ["-9", "-n", "-c"];

/// Compressed lengths of `data` under the three pinned reference
/// compressors, `(gzip, zstd, xz)`. Untimed, so it may share the machine.
///
/// # Errors
///
/// Returns an error naming `name` if any reference compressor fails on it.
fn reference_lens(name: &str, data: &[u8]) -> Result<(usize, usize, usize), String> {
    let gzip_len = compressed_len("gzip", &GZIP_ARGS, data)
        .map_err(|err| format!("gzip failed on {name}: {err}"))?;
    let zstd_len = compressed_len("zstd", &["-19", "-c"], data)
        .map_err(|err| format!("zstd failed on {name}: {err}"))?;
    let xz_len = compressed_len("xz", &["-9e", "-c"], data)
        .map_err(|err| format!("xz failed on {name}: {err}"))?;
    Ok((gzip_len, zstd_len, xz_len))
}

/// Measures every `(name, data)` pair against `mothergod::compress` and the
/// three pinned reference compressors, all on the exact same bytes.
///
/// `mothergod_program` is the binary [`measure_mothergod`] re-runs in child
/// mode: the caller's own `std::env::current_exe()`, which must call
/// `run_child_if_requested` first in `main`. A child process, not a call,
/// so the encode's peak resident set is read by the instrument the
/// competitors' is (issue #1340) from the one encode the timing already
/// pays for.
///
/// Two phases, because the report publishes `mothergod`'s wall-clock as a
/// rate (issue #1321). First, `mothergod` is timed on one file after
/// another with nothing else running: timed under a thread per file on 4
/// cores, `dickens` read 0.022 MB/s against 0.104 alone (S2-A121), each
/// file carrying a different share of oversubscription and memory
/// contention. That phase runs [`DEFAULT_PASSES`] times over the corpus,
/// keeping each process's quickest time ([`FieldPoint::faster`]).
/// Second, the reference compressors, whose times nobody
/// publishes, run one thread per file and join before returning, spreading
/// their size runs over every core. `finals_report` and `silesia_report`
/// both call this so the measurement loop exists in exactly one place.
///
/// The first phase is serial by design: its wall clock is the corpus size
/// over `mothergod::compress`'s encode rate, the aggregate row of the
/// published report, plus the decodes. A duration written here goes stale
/// with every speed change (S2-A121, S2-A122 measured 0.10 MB/s).
///
/// # Errors
///
/// Returns the first per-file error encountered, by input order, if the
/// round trip fails or any reference compressor fails on any file.
pub fn measure_all(
    files: &[(String, Vec<u8>)],
    mothergod_program: &Path,
) -> Result<Vec<FileMeasurement>, String> {
    let time_pass = |pass: usize| {
        files
            .iter()
            .map(|(name, data)| {
                println!(
                    "measuring {name} ({} bytes), pass {pass} of {DEFAULT_PASSES}...",
                    data.len()
                );
                measure_mothergod(mothergod_program, Level::Best, data)
                    .map_err(|err| format!("mothergod failed on {name}: {err}"))
            })
            .collect::<Result<Vec<_>, _>>()
    };
    let passes = (1..=DEFAULT_PASSES)
        .map(time_pass)
        .collect::<Result<Vec<_>, _>>()?;
    let timed = quickest_per_file(passes);
    let references: Vec<Result<(usize, usize, usize), String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = files
            .iter()
            .map(|(name, data)| scope.spawn(move || reference_lens(name, data)))
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| Err("measurement thread panicked".to_string()))
            })
            .collect()
    });
    files
        .iter()
        .zip(timed)
        .zip(references)
        .map(|(((name, data), timed), reference)| {
            let (gzip_len, zstd_len, xz_len) = reference?;
            Ok(FileMeasurement {
                name: name.clone(),
                original_len: data.len(),
                mothergod_len: timed.compressed_len,
                gzip_len,
                zstd_len,
                xz_len,
                encode_secs: timed.encode_secs,
                decode_secs: timed.decode_secs,
                peak_rss_kib: timed.encode_peak_rss_kib.max(timed.decode_peak_rss_kib),
            })
        })
        .collect()
}

/// How many passes over the corpus [`measure_all`] times the default level
/// in, each file keeping each process's quickest time (issue #2329): one
/// timing per file published Canterbury's decode at 7.690 MB/s against
/// 31.211 the pass before, its last three files caught by one runner
/// stall. Whole passes rather than back-to-back repeats, so the repeats of
/// one file sit a corpus apart: one stall of seconds covers every
/// back-to-back repeat of a 4 KB file. Three, not more, because each pass
/// repeats the default's whole serial phase; the [`APART`] level, the
/// longest row of a pass, and the other levels keep one timing, as
/// `level_row` does.
pub const DEFAULT_PASSES: usize = 3;

/// The passes [`measure_all`] timed, merged into one point per file with
/// [`FieldPoint::faster`]. Every pass holds the same files in the same
/// order, `measure_all`'s input order; empty for no passes.
///
/// # Panics
///
/// If two passes differ in length, a caller bug that would otherwise pair
/// one file's timing with another's.
fn quickest_per_file(passes: Vec<Vec<FieldPoint>>) -> Vec<FieldPoint> {
    passes
        .into_iter()
        .reduce(|best, again| {
            assert_eq!(best.len(), again.len(), "every pass times every file");
            best.into_iter()
                .zip(again)
                .map(|(best, again)| best.faster(again))
                .collect()
        })
        .unwrap_or_default()
}

/// The level a finals report times apart from the default, in its own
/// section, so that one report pass can split in two jobs (issue #1926):
/// the pass's longest row, about 190 of a 261-minute pass.
pub const APART: Level = Level::Extreme;

/// Which part of a finals report one run of a report binary measures and
/// writes (issue #1926), read off its command line by [`Part::from_args`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// No argument: the whole report, the [`APART`] section included and
    /// timed on the one machine, against the one competitor matrix.
    Whole,
    /// `--except-apart`: the report without the [`APART`] section, which a
    /// [`Part::Apart`] run on another runner of the same pass supplies.
    ExceptApart,
    /// `--apart-only`: the [`APART`] section alone, with the competitor
    /// matrix it is read against and its own machine line, for appending to
    /// a [`Part::ExceptApart`] report.
    Apart,
}

impl Part {
    /// The part `args`, a report binary's arguments after its name, select.
    ///
    /// # Errors
    ///
    /// Returns a usage line for anything but no argument or one of the two
    /// flags.
    pub fn from_args(args: &[String]) -> Result<Self, String> {
        match args {
            [] => Ok(Part::Whole),
            [flag] if flag == "--except-apart" => Ok(Part::ExceptApart),
            [flag] if flag == "--apart-only" => Ok(Part::Apart),
            _ => Err(format!(
                "unexpected arguments {args:?}; usage: [--except-apart | --apart-only], \
                 no flag for the whole report"
            )),
        }
    }
}

/// Where a [`Part::Apart`] run writes the section for `report`, a finals
/// report's file name such as `silesia.md`: beside the cargo output, not
/// under `docs/`, because it is part of a report and never published alone.
/// The pass appends it to the [`Part::ExceptApart`] run's `docs/benchmarks/`
/// file of the same name.
#[must_use]
pub fn apart_section_path(root: &Path, report: &str) -> PathBuf {
    root.join("target/bench-report").join(report)
}

/// A report binary's whole [`Part::Apart`] run: measures [`apart_section`]
/// on `files`, writes it to [`apart_section_path`] and names the path, or
/// prints the error and fails.
pub fn write_apart_section(
    root: &Path,
    report: &str,
    files: &[(String, Vec<u8>)],
    mothergod_program: &Path,
) -> ExitCode {
    let path = apart_section_path(root, report);
    let written = apart_section(files, mothergod_program).and_then(|section| {
        path.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, section))
            .map_err(|err| format!("failed to write {}: {err}", path.display()))
    });
    match written {
        Ok(()) => {
            println!("wrote the apart section to {}", path.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

/// `level`'s row over `files`, each file timed in a child of
/// `mothergod_program` as [`measure_all`] times the default (issue #1708).
fn level_row(
    files: &[(String, Vec<u8>)],
    mothergod_program: &Path,
    level: Level,
) -> Result<Row, String> {
    let label = level_label(level);
    println!("measuring {label} on {} file(s)...", files.len());
    let points = files
        .iter()
        .map(|(name, data)| {
            measure_mothergod(mothergod_program, level, data)
                .map(|point| (data.len(), point))
                .map_err(|err| format!("{label} failed on {name}: {err}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Row::aggregate(&label, &points))
}

/// `competitor` on each of `files`, `(original bytes, its point)`, after a
/// progress line saying `what` is running.
fn field_points(
    competitor: &Competitor,
    files: &[(String, Vec<u8>)],
    what: &str,
) -> Result<Vec<(usize, FieldPoint)>, String> {
    let label = competitor.label();
    println!("{what} {label} on {} file(s)...", files.len());
    files
        .iter()
        .map(|(name, data)| {
            measure(competitor, data)
                .map(|point| (data.len(), point))
                .map_err(|err| format!("{label} failed on {name}: {err}"))
        })
        .collect()
}

/// A row for every one of [`competitors`] over `files`, each row
/// [`rows_to_retime`] names timed once more and kept at each process's quicker
/// time (issue #2069): one timing per process published 5.1 MB/s for an
/// `xz -5` decode its neighbours ran at 55 to 68. One extra timing per
/// named row, not best-of-N on every row, because this matrix is serial
/// and already the longest part of a pass ([`frontier_section`]).
fn field_rows(files: &[(String, Vec<u8>)]) -> Result<Vec<Row>, String> {
    let competitors = competitors();
    let mut points = competitors
        .iter()
        .map(|competitor| field_points(competitor, files, "measuring"))
        .collect::<Result<Vec<_>, _>>()?;
    let rows = |points: &[Vec<(usize, FieldPoint)>]| -> Vec<(Tool, Row)> {
        competitors
            .iter()
            .zip(points)
            .map(|(competitor, points)| {
                (competitor.tool, Row::aggregate(&competitor.label(), points))
            })
            .collect()
    };
    for i in rows_to_retime(&rows(&points)) {
        let again = field_points(&competitors[i], files, "re-timing")?;
        for ((_, first), (_, second)) in points[i].iter_mut().zip(again) {
            *first = first.faster(second);
        }
    }
    Ok(rows(&points).into_iter().map(|(_, row)| row).collect())
}

/// The frontier sections of a finals report (issue #1340): every one of
/// [`competitors`] measured on `files`, one process at a time, beside the
/// mothergod row `measurements` already holds and a row for each other
/// level but [`APART`], timed in a child of `mothergod_program` as
/// [`measure_all`] times the default (issue #1708). With `apart` set, the
/// [`APART`] section follows, its level timed here and read against the
/// same competitor rows, so the whole report costs one matrix.
///
/// Serial by design, the rule [`measure_all`] states for mothergod: a
/// wall-clock taken beside another measurement is not a rate. It is the
/// longest part of a report run, one `field::measure` per level per file,
/// and prints a line per level because nothing else shows it alive.
///
/// # Errors
///
/// Returns an error naming the level and file if any `field::measure` or
/// `field::measure_mothergod` fails.
pub fn frontier_section(
    files: &[(String, Vec<u8>)],
    measurements: &[FileMeasurement],
    mothergod_program: &Path,
    apart: bool,
) -> Result<String, String> {
    let others = LEVELS
        .into_iter()
        .filter(|&level| level != Level::Best && level != APART)
        .map(|level| level_row(files, mothergod_program, level))
        .collect::<Result<Vec<_>, String>>()?;
    let field = field_rows(files)?;
    let mut section = format_section(&Row::mothergod(measurements), &others, &field);
    if apart {
        let row = level_row(files, mothergod_program, APART)?;
        section.push_str(&format_level_section(&row, &field, Machine::NamedAbove));
    }
    Ok(section)
}

/// The [`APART`] section alone (issue #1926): the level and every one of
/// [`competitors`] timed on `files` on this machine, which the section
/// names with [`machine_info`], because the report it is appended to was
/// timed on another runner.
///
/// # Errors
///
/// As [`frontier_section`].
pub fn apart_section(
    files: &[(String, Vec<u8>)],
    mothergod_program: &Path,
) -> Result<String, String> {
    let row = level_row(files, mothergod_program, APART)?;
    let field = field_rows(files)?;
    Ok(format_level_section(
        &row,
        &field,
        Machine::Own(&machine_info()),
    ))
}

#[cfg(test)]
mod tests {
    use super::{
        GZIP_ARGS, Part, compressed_len, decode_threads, generated_at, machine_info,
        quickest_per_file, run_to_stdout, tool_version, version_line, versions,
    };
    use crate::field::FieldPoint;

    /// One file's point in one pass: `secs` is (encode, decode), `rss_kib`
    /// is (encode, decode).
    fn point(secs: (f64, f64), rss_kib: (u64, u64)) -> FieldPoint {
        FieldPoint {
            compressed_len: 700,
            encode_secs: secs.0,
            decode_secs: secs.1,
            encode_peak_rss_kib: rss_kib.0,
            decode_peak_rss_kib: rss_kib.1,
        }
    }

    // Each kept value sits in a different pass, so keeping the first pass,
    // the last, or merging only two of the three fails an assert.
    #[test]
    fn quickest_per_file_keeps_each_file_quickest_times_across_every_pass() {
        let passes = vec![
            vec![point((0.9, 0.1), (100, 50)), point((0.4, 0.8), (10, 20))],
            vec![point((0.2, 0.4), (300, 40)), point((0.6, 0.7), (30, 10))],
            vec![point((0.5, 0.3), (200, 60)), point((0.3, 0.9), (20, 15))],
        ];
        assert_eq!(
            quickest_per_file(passes),
            vec![point((0.2, 0.1), (300, 60)), point((0.3, 0.7), (30, 20))]
        );
    }

    #[test]
    fn quickest_per_file_of_no_passes_is_no_files() {
        assert_eq!(quickest_per_file(Vec::new()), Vec::new());
    }

    #[test]
    fn part_reads_no_flag_as_whole_and_each_flag_alone() {
        let args = |list: &[&str]| list.iter().map(|&a| a.to_string()).collect::<Vec<_>>();
        assert_eq!(Part::from_args(&args(&[])), Ok(Part::Whole));
        assert_eq!(
            Part::from_args(&args(&["--except-apart"])),
            Ok(Part::ExceptApart)
        );
        assert_eq!(Part::from_args(&args(&["--apart-only"])), Ok(Part::Apart));
        for bad in [
            &["--apart"][..],
            &["--except-apart", "--apart-only"],
            &["--apart-only", "--apart-only"],
            &["silesia"],
        ] {
            assert!(Part::from_args(&args(bad)).is_err(), "{bad:?}");
        }
    }

    /// Repeated enough (200x) that every reference compressor's fixed
    /// container overhead (gzip's ~18-byte header/trailer, xz's larger
    /// container) is dwarfed by the savings, unlike a single short
    /// sentence, which a real compressor can legitimately grow.
    fn fixture() -> Vec<u8> {
        "hello, mothergod reference-compressor fixture. "
            .repeat(200)
            .into_bytes()
    }

    // Android's on-device Bionic shell (`.github/scripts/android-runner`,
    // monster's Android lane) has no gzip/zstd/xz on PATH: it's not a
    // distro, it's the emulator's toolbox, and nothing installs reference
    // compressors onto it. `#[ignore]` rather than `#[cfg]`: the test still
    // compiles and type-checks there, only the run is skipped (issue #618).
    #[test]
    #[cfg_attr(
        target_os = "android",
        ignore = "no gzip on Android's on-device shell (issue #618)"
    )]
    fn compressed_len_shrinks_a_repetitive_fixture_under_gzip() {
        let fixture = fixture();
        let len = compressed_len("gzip", &["-9", "-c"], &fixture).expect("gzip must be on PATH");
        assert!(
            len > 0 && len < fixture.len(),
            "expected 0 < len < {}, got {len}",
            fixture.len()
        );
    }

    #[test]
    #[cfg_attr(
        target_os = "android",
        ignore = "no zstd on Android's on-device shell (issue #618)"
    )]
    fn compressed_len_shrinks_a_repetitive_fixture_under_zstd() {
        let fixture = fixture();
        let len = compressed_len("zstd", &["-19", "-c"], &fixture).expect("zstd must be on PATH");
        assert!(
            len > 0 && len < fixture.len(),
            "expected 0 < len < {}, got {len}",
            fixture.len()
        );
    }

    #[test]
    #[cfg_attr(
        target_os = "android",
        ignore = "no xz on Android's on-device shell (issue #618)"
    )]
    fn compressed_len_shrinks_a_repetitive_fixture_under_xz() {
        let fixture = fixture();
        let len = compressed_len("xz", &["-9e", "-c"], &fixture).expect("xz must be on PATH");
        assert!(
            len > 0 && len < fixture.len(),
            "expected 0 < len < {}, got {len}",
            fixture.len()
        );
    }

    #[test]
    #[cfg_attr(
        target_os = "android",
        ignore = "no gzip on Android's on-device shell (issue #618)"
    )]
    fn pinned_gzip_length_does_not_depend_on_the_input_file_name() {
        let fixture = fixture();
        let dir = std::env::temp_dir();
        let short = dir.join("mgd-gz-a");
        let long = dir.join("mgd-gz-name-of-another-length-entirely");
        std::fs::write(&short, &fixture).expect("write short-named input");
        std::fs::write(&long, &fixture).expect("write long-named input");
        let by_short = run_to_stdout("gzip", &GZIP_ARGS, &short);
        let by_long = run_to_stdout("gzip", &GZIP_ARGS, &long);
        let _ = std::fs::remove_file(&short);
        let _ = std::fs::remove_file(&long);
        assert_eq!(
            by_short.expect("gzip on short name").len(),
            by_long.expect("gzip on long name").len()
        );
    }

    #[test]
    fn compressed_len_rejects_an_unknown_command() {
        assert!(compressed_len("mothergod-does-not-exist-as-a-binary", &[], &fixture()).is_err());
    }

    #[test]
    #[cfg_attr(
        target_os = "android",
        ignore = "no gzip on Android's on-device shell (issue #618)"
    )]
    fn compressed_len_handles_empty_input() {
        // gzip/zstd/xz all still emit a (nonzero-length) container/header
        // for zero bytes of input; the point of this test is that an empty
        // temp file doesn't error out, not any particular byte count.
        let len = compressed_len("gzip", &["-9", "-c"], b"").expect("gzip must be on PATH");
        assert!(len > 0, "expected gzip to emit at least a header, got 0");
    }

    #[test]
    #[cfg_attr(
        target_os = "android",
        ignore = "no gzip/zstd/xz on Android's on-device shell (issue #618)"
    )]
    fn tool_version_reads_a_nonempty_line_for_every_reference_compressor() {
        for cmd in ["gzip", "zstd", "xz"] {
            let version = tool_version(cmd).unwrap_or_else(|err| panic!("{cmd}: {err}"));
            assert!(
                !version.is_empty(),
                "{cmd} --version returned an empty line"
            );
        }
    }

    // The single-level tools are on the Linux CI lanes, not FreeBSD's base
    // system or the macOS and Windows lanes', as `field`'s measure test
    // states.
    #[test]
    #[cfg_attr(not(target_os = "linux"), ignore = "needs every field tool on PATH")]
    fn versions_names_every_tool_the_report_header_records() {
        let versions = versions().unwrap_or_else(|err| panic!("{err}"));
        let labels: Vec<&str> = versions
            .picked_levels
            .iter()
            .map(|(l, _)| l.as_str())
            .collect();
        assert_eq!(
            labels,
            [
                "bzip2 -9",
                "brotli -q 11",
                "bzip3 -b 16",
                "kanzi -l 8 -j 4",
                "kanzi -l 9 -j 4",
            ]
        );
        for (label, line) in &versions.picked_levels {
            let tool = label
                .split_whitespace()
                .next()
                .expect("a label names its tool");
            assert!(line.to_lowercase().contains(tool), "{tool}: {line:?}");
        }
    }

    // Each stream arm fails alone: dropping the `BZh` check returns the
    // compressed bytes as the version, dropping the empty check returns
    // nothing, and preferring stderr always breaks the stdout case.
    #[test]
    fn version_line_reads_stderr_when_stdout_is_empty_or_a_bzip2_stream() {
        let bzip2 = b"bzip2, a block-sorting file compressor.  Version 1.0.8, 13-Jul-2019.\n";
        let want = Some("bzip2, a block-sorting file compressor.  Version 1.0.8, 13-Jul-2019.");
        let empty_stream = b"BZh9\x17\x72\x45\x38\x50\x90\x00\x00\x00\x00";
        assert_eq!(version_line(empty_stream, bzip2).as_deref(), want);
        assert_eq!(version_line(b"", bzip2).as_deref(), want);
        assert_eq!(
            version_line(b"  xz (XZ Utils) 5.4.5\nliblzma 5.4.5\n", b"ignored\n").as_deref(),
            Some("xz (XZ Utils) 5.4.5")
        );
        assert_eq!(
            version_line(b"\nKanzi 2.6.0\n\nUsage: kanzi\n", b"").as_deref(),
            Some("Kanzi 2.6.0"),
            "a blank first line is skipped"
        );
        assert_eq!(version_line(b"", b""), None);
        assert_eq!(version_line(empty_stream, b"  \n"), None);
    }

    #[test]
    fn tool_version_rejects_an_unknown_command() {
        assert!(tool_version("mothergod-does-not-exist-as-a-binary").is_err());
    }

    #[test]
    fn generated_at_produces_an_iso8601_utc_timestamp() {
        let stamp = generated_at().expect("date must be on PATH");
        assert_eq!(
            stamp.len(),
            20,
            "expected YYYY-MM-DDTHH:MM:SSZ, got {stamp:?}"
        );
        assert!(
            stamp.ends_with('Z'),
            "expected a Z-suffixed UTC stamp, got {stamp:?}"
        );
        assert_eq!(
            stamp.matches('-').count(),
            2,
            "expected two date separators, got {stamp:?}"
        );
    }

    #[test]
    fn machine_info_names_a_core_count_and_the_measurement_shape() {
        let info = machine_info();
        assert!(
            info.contains("logical core"),
            "expected a logical core count, got {info:?}"
        );
        assert!(
            info.contains("one file at a time"),
            "expected the timing shape named, got {info:?}"
        );
        // The apart section prints this line beside single timings, so the
        // default's pass count belongs to the default's own text (#2330).
        assert!(
            !info.contains("passes"),
            "expected no pass count on the shared machine line, got {info:?}"
        );
        let threads = decode_threads(
            std::thread::available_parallelism().map_or(0, std::num::NonZeroUsize::get),
        );
        assert!(
            info.contains(&format!("its decode on up to {threads} thread(s)")),
            "expected the decode threads named, got {info:?}"
        );
    }

    #[test]
    fn decode_threads_is_the_cores_up_to_the_crates_limit_and_never_zero() {
        let limit = mothergod::MAX_CONCURRENT_DECODES;
        assert_eq!(
            decode_threads(0),
            1,
            "an unknown core count decodes serially"
        );
        assert_eq!(decode_threads(1), 1);
        assert_eq!(decode_threads(2), 2.min(limit));
        assert_eq!(decode_threads(limit), limit);
        assert_eq!(
            decode_threads(limit + 1),
            limit,
            "more cores than the limit add no thread"
        );
    }
}
