//! The field around the pinned ratio rungs (issue #1340): every level of
//! `gzip`, `zstd` and `xz`, plus the picked levels of `bzip2`, `brotli`,
//! `bzip3` and `kanzi` ([`picked_levels`], issues #2274 and #2396), each
//! measured as one process at a time for compressed size, encode and decode
//! wall-clock, and peak resident set.
//!
//! [`crate::reference`] keeps the three rungs `research/corpus/POLICY.md`
//! pins (`gzip -9`, `zstd -19`, `xz -9e`) as sizes only. This module is the
//! primitive under the full matrix: [`competitors`] lists the levels and
//! [`measure`] times one of them on one input. [`measure_mothergod`] times
//! mothergod the same way, by re-running the report binary itself in the
//! child mode [`run_child_if_requested`] serves, so the codec is measured by
//! the instrument the competitors are and its peak resident set exists at
//! all. Callers run it serially, the way `reference::measure_all` does
//! (#1321): a wall-clock taken beside another measurement is not a rate.
//!
//! Peak RSS comes from GNU `time` (`/usr/bin/time -f %M`, KiB), so
//! [`measure`] needs Linux and reports an error elsewhere rather than a
//! number from a different instrument.

use crate::reference::write_temp_file;
use mothergod::Level;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

/// GNU `time`'s absolute path. Not looked up on `PATH`: the shell keyword
/// `time` is a different instrument with no `-f`.
const GNU_TIME: &str = "/usr/bin/time";

/// The jobs both kanzi processes run on: JOURNAL S2-A228's four, typed
/// because the default is half the machine's cores.
const KANZI_JOBS: &str = "4";

/// A reference compressor family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// `gzip`, levels 1 to 9.
    Gzip,
    /// `zstd`, levels 1 to 19 and `--ultra` 20 to 22.
    Zstd,
    /// `xz`, levels 0 to 9 and `9e`.
    Xz,
    /// `bzip2`, level 9 alone.
    Bzip2,
    /// `brotli`, quality 11 alone, default window.
    Brotli,
    /// `bzip3`, its default 16 MiB block alone, typed so a changed default
    /// cannot move the row; one thread, its default.
    Bzip3,
    /// `kanzi`, levels 8 and 9 alone, its context-mixing ones, on four
    /// jobs both ways. No Ubuntu archive packages it:
    /// `.github/scripts/install-kanzi` builds the pinned commit.
    Kanzi,
}

impl Tool {
    /// The executable name looked up on `PATH`.
    #[must_use]
    pub fn command(self) -> &'static str {
        match self {
            Tool::Gzip => "gzip",
            Tool::Zstd => "zstd",
            Tool::Xz => "xz",
            Tool::Bzip2 => "bzip2",
            Tool::Brotli => "brotli",
            Tool::Bzip3 => "bzip3",
            Tool::Kanzi => "kanzi",
        }
    }

    /// The flag whose output names the build. Kanzi has no `--version` and
    /// heads its help with the line instead.
    pub(crate) fn version_flag(self) -> &'static str {
        match self {
            Tool::Kanzi => "--help",
            _ => "--version",
        }
    }

    /// The arguments that decompress stdin to stdout. Kanzi reads `-c` as
    /// compress, so it refuses `-d -c`; it writes to stdout unasked. That
    /// reading is also why [`measure`] can pass `-c` to every tool's encode.
    fn decode_args(self) -> Vec<String> {
        match self {
            Tool::Kanzi => vec!["-d", "-j", KANZI_JOBS],
            _ => vec!["-d", "-c"],
        }
        .into_iter()
        .map(String::from)
        .collect()
    }
}

/// One tool at one level: a row of the frontier table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Competitor {
    /// The family.
    pub tool: Tool,
    /// The level option as a user types it after the command: `"-1"`,
    /// `"-22"`, `"-9e"`, `"-q 11"`.
    pub option: String,
    /// Arguments selecting the level, before `-c`: `--ultra` where the
    /// level needs it, then `option` split on whitespace.
    args: Vec<String>,
}

impl Competitor {
    fn new(tool: Tool, option: &str, ultra: bool) -> Self {
        let ultra = ultra.then(|| "--ultra".to_string());
        let args = ultra
            .into_iter()
            .chain(option.split_whitespace().map(str::to_string))
            .collect();
        Competitor {
            tool,
            option: option.to_string(),
            args,
        }
    }

    /// The tool and level as one label, `"zstd -19"`.
    #[must_use]
    pub fn label(&self) -> String {
        format!("{} {}", self.tool.command(), self.option)
    }
}

/// The field's rows from tools that enter at picked levels, not all of
/// them: `bzip2 -9`, `brotli -q 11` and `bzip3 -b 16`, the one level each
/// that JOURNAL S2-A203 read on a frontier of a final (issue #2274), and
/// `kanzi` at `-l 8` and `-l 9`, the light context-mixing class S2-A228
/// read beside `-4` (issue #2396). Their other levels would each cost the
/// pass a row on every file.
#[must_use]
pub fn picked_levels() -> [Competitor; 5] {
    let kanzi = |level: u8| {
        let option = format!("-l {level} -j {KANZI_JOBS}");
        Competitor::new(Tool::Kanzi, &option, false)
    };
    [
        Competitor::new(Tool::Bzip2, "-9", false),
        Competitor::new(Tool::Brotli, "-q 11", false),
        Competitor::new(Tool::Bzip3, "-b 16", false),
        kanzi(8),
        kanzi(9),
    ]
}

/// The field, in tool then ascending level order: every level of gzip (1
/// to 9), zstd (1 to 22, `--ultra` from 20) and xz (0 to 9, then 9e), then
/// [`picked_levels`].
#[must_use]
pub fn competitors() -> Vec<Competitor> {
    let gzip = (1..=9).map(|n| Competitor::new(Tool::Gzip, &format!("-{n}"), false));
    let zstd = (1..=22).map(|n| Competitor::new(Tool::Zstd, &format!("-{n}"), n >= 20));
    let xz = (0..=9)
        .map(|n| format!("-{n}"))
        .chain(["-9e".to_string()])
        .map(|option| Competitor::new(Tool::Xz, &option, false));
    gzip.chain(zstd).chain(xz).chain(picked_levels()).collect()
}

/// What [`measure`] reads off one competitor on one input.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldPoint {
    /// Compressed bytes.
    pub compressed_len: usize,
    /// Wall-clock seconds of the compress process, spawn to stdout drained.
    pub encode_secs: f64,
    /// Wall-clock seconds of the decompress process.
    pub decode_secs: f64,
    /// Peak resident set of the compress process, KiB.
    pub encode_peak_rss_kib: u64,
    /// Peak resident set of the decompress process, KiB.
    pub decode_peak_rss_kib: u64,
}

impl FieldPoint {
    /// Two timings of one competitor on one input as one: each process's
    /// quicker wall-clock, because a stall on a shared runner only ever adds
    /// time (issue #2069), and each process's larger resident set, so a
    /// peak stays the largest of any process run. The size is `self`'s:
    /// one binary at one level writes the same bytes for the same input.
    #[must_use]
    pub fn faster(self, other: FieldPoint) -> FieldPoint {
        FieldPoint {
            compressed_len: self.compressed_len,
            encode_secs: self.encode_secs.min(other.encode_secs),
            decode_secs: self.decode_secs.min(other.decode_secs),
            encode_peak_rss_kib: self.encode_peak_rss_kib.max(other.encode_peak_rss_kib),
            decode_peak_rss_kib: self.decode_peak_rss_kib.max(other.decode_peak_rss_kib),
        }
    }
}

/// A temp file removed on drop, so an error path leaves nothing behind.
struct TempFile(PathBuf);

impl TempFile {
    fn new(data: &[u8], label: &str) -> io::Result<Self> {
        write_temp_file(data, label).map(TempFile)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// One process run: its stdout, wall-clock and peak resident set.
struct Run {
    stdout: Vec<u8>,
    secs: f64,
    peak_rss_kib: u64,
}

/// The peak resident set `time -f %M` wrote: its last non-empty line, since
/// a failing child makes `time` write a status line first.
fn parse_peak_rss_kib(report: &str) -> Option<u64> {
    report
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())?
        .parse()
        .ok()
}

/// Runs `program args` with `input` as stdin under GNU `time`, stdout
/// captured.
///
/// Stdin is the file itself, not a pipe: no write deadlock against the
/// captured stdout, and the tool sees no file name, so gzip embeds none
/// into its header (#1326).
fn run_timed(program: &Path, args: &[String], input: &Path) -> io::Result<Run> {
    let cmd = program.display();
    let report = TempFile::new(b"", "time")?;
    let start = Instant::now();
    let output = Command::new(GNU_TIME)
        .args(["-f", "%M", "-o"])
        .arg(report.path())
        .arg(program)
        .args(args)
        .stdin(File::open(input)?)
        .output()?;
    let secs = start.elapsed().as_secs_f64();
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "{cmd} {args:?} exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let peak_rss_kib = parse_peak_rss_kib(&std::fs::read_to_string(report.path())?)
        .ok_or_else(|| io::Error::other(format!("{GNU_TIME} wrote no peak RSS for {cmd}")))?;
    Ok(Run {
        stdout: output.stdout,
        secs,
        peak_rss_kib,
    })
}

/// Compresses `data` with `program encode_args`, decompresses it with
/// `program decode_args`, checks the round trip, and returns both
/// processes' size, time and peak resident set.
fn measure_processes(
    label: &str,
    program: &Path,
    encode_args: &[String],
    decode_args: &[String],
    data: &[u8],
) -> io::Result<FieldPoint> {
    let input = TempFile::new(data, "input")?;
    let encode = run_timed(program, encode_args, input.path())?;
    let compressed = TempFile::new(&encode.stdout, "compressed")?;
    let decode = run_timed(program, decode_args, compressed.path())?;
    if decode.stdout != data {
        return Err(io::Error::other(format!(
            "{label} round-trip mismatch: decompress(compress(x)) != x"
        )));
    }
    Ok(FieldPoint {
        compressed_len: encode.stdout.len(),
        encode_secs: encode.secs,
        decode_secs: decode.secs,
        encode_peak_rss_kib: encode.peak_rss_kib,
        decode_peak_rss_kib: decode.peak_rss_kib,
    })
}

/// Compresses `data` under `competitor`, decompresses it, checks the round
/// trip, and returns both processes' size, time and peak resident set.
///
/// # Errors
///
/// Returns an error if GNU `time` or the tool is missing, either process
/// exits non-zero, or the decoded bytes differ from `data`.
pub fn measure(competitor: &Competitor, data: &[u8]) -> io::Result<FieldPoint> {
    let mut encode_args = competitor.args.clone();
    encode_args.push("-c".to_string());
    measure_processes(
        &competitor.label(),
        Path::new(competitor.tool.command()),
        &encode_args,
        &competitor.tool.decode_args(),
        data,
    )
}

/// The first argument that puts a report binary in child mode.
const CHILD_FLAG: &str = "--child";

/// Every encoder level the reports measure, quickest first, one row each
/// (ROADMAP M5, issue #1340). [`Level::Extreme`] is the dearest row of a
/// report run by a wide margin; its encode and decode rates against `-3`'s
/// are the frontier sections of the published reports.
pub const LEVELS: [Level; 4] = [Level::Fastest, Level::Fast, Level::Best, Level::Extreme];

/// The digit the CLI selects `level` by.
#[must_use]
pub fn level_digit(level: Level) -> char {
    match level {
        Level::Fastest => '1',
        Level::Fast => '2',
        Level::Best => '3',
        Level::Extreme => '4',
    }
}

/// The level the CLI's digit selects when `text` is that one digit, `None`
/// for any other text: the inverse of [`level_label`]'s digit, over
/// [`LEVELS`]. Text, not a `char`, because every caller reads an argument
/// or a file field, where `22` must not read as `2`.
#[must_use]
pub fn level_of_digit(text: &str) -> Option<Level> {
    let mut chars = text.chars();
    let digit = chars.next().filter(|_| chars.next().is_none())?;
    LEVELS
        .into_iter()
        .find(|&level| level_digit(level) == digit)
}

/// How a report names `level`: `mothergod -3`, as a user types it.
#[must_use]
pub fn level_label(level: Level) -> String {
    format!("mothergod -{}", level_digit(level))
}

/// What a mothergod child process does to its stdin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    /// `mothergod::compress_level` at the level.
    Compress(Level),
    /// `mothergod::decompress`.
    Decompress,
}

impl Direction {
    /// The arguments after [`CHILD_FLAG`] that select it: `compress 3`, or
    /// `decompress`.
    fn child_args(self) -> Vec<String> {
        let mut args = vec![CHILD_FLAG.to_string()];
        match self {
            Direction::Compress(level) => {
                args.extend(["compress".to_string(), level_digit(level).to_string()]);
            }
            Direction::Decompress => args.push("decompress".to_string()),
        }
        args
    }

    /// The direction `args`, the child's whole command line after the
    /// program, select.
    fn parse(args: &[String]) -> Result<Direction, String> {
        match args {
            [flag, mode, digit] if flag == CHILD_FLAG && mode == "compress" => LEVELS
                .into_iter()
                .find(|&level| *digit == level_digit(level).to_string())
                .map(Direction::Compress)
                .ok_or_else(|| format!("unknown child level {digit:?}")),
            [flag, mode] if flag == CHILD_FLAG && mode == "decompress" => Ok(Direction::Decompress),
            _ => Err(format!("unknown child command line {args:?}")),
        }
    }

    fn apply(self, input: &[u8]) -> Result<Vec<u8>, String> {
        match self {
            Direction::Compress(level) => Ok(mothergod::compress_level(input, level)),
            Direction::Decompress => mothergod::decompress(input).map_err(|err| err.to_string()),
        }
    }
}

/// Serves the child mode [`measure_mothergod`] spawns: when the process was
/// started as `<exe> --child compress <digit>` or `<exe> --child
/// decompress`, runs mothergod over stdin to stdout and returns the exit
/// code the binary must end with. Returns `None` for any other command line
/// that does not start with the flag.
///
/// Every binary that passes its own path to [`measure_mothergod`] calls this
/// first in `main`: a binary that does not would run its whole report again
/// in the child.
#[must_use]
pub fn run_child_if_requested() -> Option<ExitCode> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some(CHILD_FLAG) {
        return None;
    }
    let result = Direction::parse(&args).and_then(|direction| {
        let mut input = Vec::new();
        io::stdin()
            .lock()
            .read_to_end(&mut input)
            .map_err(|err| err.to_string())?;
        let output = direction.apply(&input)?;
        io::stdout()
            .lock()
            .write_all(&output)
            .map_err(|err| err.to_string())
    });
    Some(match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    })
}

/// Compresses `data` at `level` in a child of `program`, decompresses it in
/// another, and returns what [`measure`] returns for a
/// competitor, so mothergod's row and the field's share one instrument.
///
/// `program` is a binary that calls [`run_child_if_requested`] first in
/// `main`: a report binary's own path in production, `bench_child` in tests.
///
/// # Errors
///
/// Returns an error if GNU `time` or `program` is missing, either process
/// exits non-zero, or the decoded bytes differ from `data`.
pub fn measure_mothergod(program: &Path, level: Level, data: &[u8]) -> io::Result<FieldPoint> {
    measure_processes(
        &level_label(level),
        program,
        &Direction::Compress(level).child_args(),
        &Direction::Decompress.child_args(),
        data,
    )
}

#[cfg(test)]
mod tests {
    use super::{
        FieldPoint, LEVELS, Tool, competitors, level_digit, level_of_digit, measure,
        parse_peak_rss_kib,
    };

    #[test]
    fn level_of_digit_inverts_level_digit_and_refuses_any_other_character() {
        for level in LEVELS {
            assert_eq!(level_of_digit(&level_digit(level).to_string()), Some(level));
        }
        for digit in ["0", "5", "9", "x", "-", "", "22", "3 ", "-3"] {
            assert_eq!(level_of_digit(digit), None, "{digit:?}");
        }
    }

    #[test]
    fn competitors_lists_every_level_of_three_tools_and_the_picked_levels() {
        let labels: Vec<String> = competitors().iter().map(super::Competitor::label).collect();
        assert_eq!(labels.len(), 9 + 22 + 11 + 1 + 1 + 1 + 2);
        for expected in [
            "gzip -1",
            "gzip -9",
            "zstd -1",
            "zstd -22",
            "xz -0",
            "xz -9e",
            "bzip2 -9",
            "brotli -q 11",
            "bzip3 -b 16",
            "kanzi -l 8 -j 4",
            "kanzi -l 9 -j 4",
        ] {
            assert!(labels.iter().any(|l| l == expected), "missing {expected}");
        }
        let unique: std::collections::HashSet<_> = labels.iter().collect();
        assert_eq!(unique.len(), labels.len(), "a level is listed twice");
    }

    #[test]
    fn only_zstd_levels_from_20_pass_ultra() {
        for c in competitors() {
            let ultra = c.args.iter().any(|a| a == "--ultra");
            let level = c
                .option
                .strip_prefix('-')
                .and_then(|n| n.parse::<u32>().ok());
            let expected = c.tool == Tool::Zstd && level.is_some_and(|n| n >= 20);
            assert_eq!(ultra, expected, "{}", c.label());
        }
    }

    #[test]
    fn a_multi_word_option_is_one_argument_per_word() {
        let brotli = competitors()
            .into_iter()
            .find(|c| c.tool == Tool::Brotli)
            .expect("brotli is in the field");
        assert_eq!(brotli.args, ["-q", "11"]);
        assert_eq!(brotli.label(), "brotli -q 11");
    }

    #[test]
    fn peak_rss_is_the_last_line_of_the_time_report() {
        assert_eq!(parse_peak_rss_kib("1234\n"), Some(1234));
        assert_eq!(
            parse_peak_rss_kib("Command exited with non-zero status 2\n987\n"),
            Some(987)
        );
        assert_eq!(parse_peak_rss_kib(""), None);
        assert_eq!(parse_peak_rss_kib("not a number\n"), None);
    }

    #[test]
    fn faster_keeps_each_process_quicker_time_and_larger_peak() {
        let first = FieldPoint {
            compressed_len: 900,
            encode_secs: 0.6,
            decode_secs: 0.01,
            encode_peak_rss_kib: 2048,
            decode_peak_rss_kib: 512,
        };
        let second = FieldPoint {
            compressed_len: 900,
            encode_secs: 0.05,
            decode_secs: 0.02,
            encode_peak_rss_kib: 1024,
            decode_peak_rss_kib: 768,
        };
        let expected = FieldPoint {
            compressed_len: 900,
            encode_secs: 0.05,
            decode_secs: 0.01,
            encode_peak_rss_kib: 2048,
            decode_peak_rss_kib: 768,
        };
        assert_eq!(first.faster(second), expected);
        assert_eq!(second.faster(first), expected);
    }

    // GNU time and the field's tools are on the Linux CI lanes, bzip3 and
    // kanzi from `.github/actions/field-tools` and the rest the image's; not
    // on Android's toolbox (#618) or the macOS and Windows lanes.
    #[test]
    #[cfg_attr(
        not(target_os = "linux"),
        ignore = "needs /usr/bin/time -f and every field tool on PATH"
    )]
    fn measure_round_trips_a_level_of_every_tool() {
        let data = "hello, mothergod field fixture. ".repeat(500).into_bytes();
        let all = competitors();
        for label in [
            "gzip -1",
            "zstd -3",
            "zstd -20",
            "xz -0",
            "bzip2 -9",
            "brotli -q 11",
            "bzip3 -b 16",
            "kanzi -l 8 -j 4",
        ] {
            let competitor = all.iter().find(|c| c.label() == label).expect(label);
            let point = measure(competitor, &data).unwrap_or_else(|err| panic!("{label}: {err}"));
            assert!(
                point.compressed_len > 0 && point.compressed_len < data.len(),
                "{label}: {} bytes",
                point.compressed_len
            );
            assert!(
                point.encode_secs > 0.0 && point.decode_secs > 0.0,
                "{label}"
            );
            assert!(
                point.encode_peak_rss_kib > 0 && point.decode_peak_rss_kib > 0,
                "{label}"
            );
        }
    }
}
