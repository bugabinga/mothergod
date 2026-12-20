//! CI entry point for [`mothergod_bench::baseline`]: measures mothergod's
//! bits/byte on the fixed regression-gate cases and either checks them
//! against the committed `bench/baseline.json` (exit non-zero on a
//! regression past `baseline::TOLERANCE_BITS`) or rewrites that file with
//! today's measurements, holding any case that grew at its old value. Wired
//! into `.github/workflows/ci.yml` as the required `ratio` check.
//!
//! `check` also fails when a case compresses to different bytes than the
//! digest `bench/baseline.json` commits (issue #1182), whatever the size:
//! a refactor's "output unchanged" is this check's result, and an output
//! change is declared by regenerating the baseline in the same PR, the
//! rule `tests/golden.rs` sets for an encoder-only change. The held-out
//! finals reports are not checked here: their one writer is the publish PR
//! cut from the pass on main (ADR-0076, issue #1437).
//!
//! `check` also gates decode speed (issue #907): [`mothergod_bench::speed`]
//! measures the cost in calibration steps per decoded byte and fails past
//! `BASELINE_DECODE_COST`'s margin, with the CPU printed beside the number.
//!
//! `measure` and `delta <file>` are the research loop's arithmetic
//! (issue #1169): `measure` prints the gate cases' bits/byte in
//! `bench/baseline.json`'s own format, so a champion measured in the
//! session is a file; `delta <file>` prints every case's move against such
//! a file and the mean, and exits 0 whatever the sign, because it
//! reports and `check` gates. Neither touches `bench/baseline.json`, and
//! neither reads a reach case (issue #1434), which `check` and `write`
//! add and whose length would break the mean's denominator. Both read a
//! [`Probe`]: by default [`mothergod_bench::baseline::cases`] through
//! `compress`; `--level <1-4>` compresses at the CLI's level of that digit,
//! `--len <bytes>` generates every case at that length, so a reach past
//! `lz::WIDE_WINDOW` is measurable, and `--sealed` reads the two sealed
//! cases instead, the keeper's one read (`research/README.md`). A `delta`
//! is meaningful only against a file `measure` wrote with the same
//! options, so `measure` records them in the file and `delta` refuses a
//! file whose record differs (issue #1894), before it measures anything.
//!
//! `spread` is the table #1184 validates on (issue #1186): it reads CI log
//! text on stdin and prints per-CPU runs, min, median, max and range of the
//! cost lines `speed` prints, so a claim about the pool's spread cites a
//! command a reviewer reruns. The line format is owned by
//! [`mothergod_bench::speed::cost_line`], which the parser sits beside.
//!
//! `pair <base binary>` is a decode speed claim's one line (issue #1978):
//! it alternates the base build's `decode-seconds` with its own build's,
//! as child processes, and prints each pair and the
//! [`mothergod_bench::pair::PairReport`] (see [`PAIR_USAGE`]).
//!
//! `instructions` is #1184's step 2, read but not yet gating: it runs this
//! build's `decode-once` under `valgrind --tool=callgrind` and prints the
//! instructions `mothergod::decompress` spent per decoded byte on the gate
//! cases, a figure that is one number on every CPU model
//! ([`mothergod_bench::instructions`]). It needs `valgrind` installed.
//!
//! Usage: `cargo run -p mothergod-bench --release --bin baseline_gate --
//! check` (the default) or `... -- write` (after a codec change, to
//! record the shrunk and new cases; a grown case is held at its old value,
//! so an accepted loosening is a hand edit of the JSON) or `... -- speed` (print the
//! decode cost, to commit as `BASELINE_DECODE_COST` after an accepted
//! slowdown) or `... -- measure` or `... -- delta <file>` or
//! `... -- spread [--fp] < logs` (see [`SPREAD_USAGE`]) or
//! `... -- pair <base binary> [--pairs <n>]` or `... -- instructions`.
//! `measure` and
//! `delta <file>` take the [`parse_probe`] options after their own
//! arguments.

use mothergod_bench::baseline::{
    CaseSet, Probe, Snapshot, deltas, format_baseline, hold_at_best, mean_delta, measure_gate,
    output_changes, parse_baseline, regressions,
};
use mothergod_bench::field::level_of_digit;
use mothergod_bench::instructions;
use mothergod_bench::pair::{self, Pair, PairReport};
use mothergod_bench::reference::cpu_model;
use mothergod_bench::speed;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Read as _;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

/// `bench/baseline.json`, located relative to this crate's manifest so the
/// path is correct regardless of the caller's working directory.
fn baseline_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("baseline.json")
}

/// Measures [`speed::decode_cost`] on the gate cases once, prints it under
/// each [`speed::Kernel`] with the CPU it ran on, and returns the gating
/// [`speed::Kernel::Walk`] cost. The candidate's line gates nothing (#1184).
fn measure_decode_cost() -> f64 {
    let (seconds, bytes) = speed::decode_seconds(&mothergod_bench::baseline::cases());
    let cpu = cpu_model().unwrap_or_else(|| "unknown CPU".to_string());
    let print_cost = |kernel: speed::Kernel| {
        let cost = speed::decode_cost(kernel, seconds, bytes, kernel.seconds());
        println!("{}", speed::cost_line(kernel, cost, &cpu));
        cost
    };
    let gating = print_cost(speed::Kernel::Walk);
    print_cost(speed::Kernel::Fp);
    gating
}

/// Names a speed regression and the way to accept it.
fn report_slowdown(slow: &speed::Slowdown) {
    eprintln!(
        "bench speed gate: decode cost {:.2} -> {:.2} calibration steps/byte \
         (+{:.1}%, margin {:.0}%)",
        slow.baseline,
        slow.measured,
        slow.fraction() * 100.0,
        speed::MAX_SLOWDOWN * 100.0
    );
    eprintln!(
        "if this slowdown is an accepted trade, set `speed::BASELINE_DECODE_COST` to the \
         `-- speed` output in the same PR and say why in the PR body."
    );
}

/// Every case's move of `measure(probe)` against the baseline file at
/// `path`, one line per case, then the mean, named by the set measured.
/// `Err` when the file cannot be read or parsed, when the probe it records
/// is not `probe` (issue #1894: a file measured at another `--level` or
/// `--len` shares every case name, and each move would be the gap between
/// two unrelated reads), or when a measured case is absent from it: the
/// mean's denominator is every measured case or there is no mean (issue
/// #1892, where a sealed read of a train file printed a mean of
/// `+0.000000` over 0 cases and exited 0). A file with no probe record,
/// `bench/baseline.json` among them, reads as [`Probe::default`]. The
/// probe is checked before `measure` runs, so a refusal costs no
/// measurement. A case only the file holds is skipped, so
/// `bench/baseline.json`, which adds the reach cases, still reads. A
/// regression is a line in the report, never an `Err`, because `delta`
/// reports and `check` gates.
fn delta_report(
    path: &Path,
    probe: Probe,
    measure: impl FnOnce(Probe) -> BTreeMap<String, f64>,
) -> Result<String, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|err| format!("failed to read {}: {err}", path.display()))?;
    let baseline = parse_baseline(&text).map_err(|err| format!("{}: {err}", path.display()))?;
    let recorded = match baseline.probe {
        Some(recorded) => format!("was measured with `{recorded}`"),
        None => format!("records no probe, read as `{}`", Probe::default()),
    };
    if baseline.probe.unwrap_or_default() != probe {
        return Err(format!(
            "{}: {recorded}, this delta reads `{probe}`; \
             delta reads a file `measure` wrote with the same options",
            path.display()
        ));
    }
    let set = probe.set;
    let measured = &measure(probe);
    let baseline = baseline.bpb();
    let missing: Vec<&str> = measured
        .keys()
        .filter(|name| !baseline.contains_key(*name))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "{}: holds {} of the {} {} cases measured (missing: {}); \
             delta reads a file `measure` wrote with the same options",
            path.display(),
            measured.len() - missing.len(),
            measured.len(),
            set.label(),
            missing.join(", ")
        ));
    }
    let found = deltas(&baseline, measured);
    let mut out = String::new();
    for case in &found {
        writeln!(
            out,
            "{}: {:.6} -> {:.6} bits/byte ({:+.6})",
            case.name,
            case.baseline_bpb,
            case.measured_bpb,
            case.delta()
        )
        .expect("writing to a String never fails");
    }
    writeln!(
        out,
        "{} mean {:+.6} bits/byte over {} cases",
        set.label(),
        mean_delta(&found),
        found.len()
    )
    .expect("writing to a String never fails");
    Ok(out)
}

/// The `check` mode: gates `measured` against the committed baseline and the
/// decode speed, naming each failure and its fix.
fn check(measured: &Snapshot) -> ExitCode {
    let text = match std::fs::read_to_string(baseline_path()) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("failed to read {}: {err}", baseline_path().display());
            return ExitCode::FAILURE;
        }
    };
    let baseline = match parse_baseline(&text) {
        Ok(baseline) => baseline,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    };
    let regs = regressions(&baseline.bpb(), &measured.bpb());
    let changed = output_changes(&baseline, measured);
    let slow = speed::slowdown(
        speed::BASELINE_DECODE_COST,
        measure_decode_cost(),
        speed::MAX_SLOWDOWN,
    );

    if !regs.is_empty() {
        eprintln!("bench baseline gate: {} case(s) regressed:", regs.len());
        for reg in &regs {
            eprintln!(
                "  {}: {:.6} -> {:.6} bits/byte (+{:.6})",
                reg.name,
                reg.baseline_bpb,
                reg.measured_bpb,
                reg.delta()
            );
        }
        eprintln!(
            "if this regression is an accepted trade, raise the case's value in \
             bench/baseline.json by hand in the same PR and say why in the PR body \
             (`-- write` holds a grown case at its old value, issue #1230)."
        );
    }
    if !changed.is_empty() {
        eprintln!(
            "bench baseline gate: {} case(s) compress to different bytes than bench/baseline.json \
             commits: {}",
            changed.len(),
            changed.join(", ")
        );
        eprintln!(
            "an intended output change regenerates the baseline in this PR and says so in the PR body:\n\
             \x20 cargo run -p mothergod-bench --release --bin baseline_gate -- write"
        );
    }
    if let Some(slow) = &slow {
        report_slowdown(slow);
    }

    if regs.is_empty() && changed.is_empty() && slow.is_none() {
        println!(
            "bench baseline gate: {} cases, no regression, output unchanged, decode speed within margin",
            measured.cases.len()
        );
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The `write` mode: records `measured` over the committed baseline, holding
/// every case that grew at its old value (issue #1230) and naming each with
/// both numbers. A deliberate loosening is a hand edit of the JSON, never
/// this mode.
fn write(measured: &Snapshot) -> ExitCode {
    let path = baseline_path();
    let baseline = match std::fs::read_to_string(&path) {
        Ok(text) => match parse_baseline(&text) {
            Ok(baseline) => baseline,
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
        },
        Err(err) => {
            eprintln!("failed to read {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
    };
    let (bpb, held) = hold_at_best(&baseline.bpb(), &measured.bpb());
    let written = measured.with_bpb(&bpb);
    if let Err(err) = std::fs::write(&path, format_baseline(&written)) {
        eprintln!("failed to write {}: {err}", path.display());
        return ExitCode::FAILURE;
    }
    for case in &held {
        println!(
            "held {}: kept {:.6}, measured {:.6} bits/byte ({:+.6})",
            case.name,
            case.baseline_bpb,
            case.measured_bpb,
            case.delta()
        );
    }
    println!(
        "wrote {} cases to {}, held {} at the old value",
        written.cases.len(),
        path.display(),
        held.len()
    );
    ExitCode::SUCCESS
}

/// The [`Probe`] `measure`'s and `delta`'s options select, from the
/// arguments after the mode's own: `--level <1-4>`, `--len <bytes>` (at
/// least one) and `--sealed`, in any order, each at most once in effect
/// (a repeat overrides). `Err` names the first argument it cannot read.
fn parse_probe(args: impl IntoIterator<Item = String>) -> Result<Probe, String> {
    let mut probe = Probe::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--sealed" => probe.set = CaseSet::Sealed,
            "--level" => {
                let value = args.next().unwrap_or_default();
                probe.level = level_of_digit(&value)
                    .ok_or_else(|| format!("--level {value:?}: the levels are 1 to 4"))?;
            }
            "--len" => {
                let value = args.next().unwrap_or_default();
                probe.len = value
                    .parse()
                    .ok()
                    .filter(|&len| len > 0)
                    .ok_or_else(|| format!("--len {value:?}: a byte count of at least 1"))?;
            }
            other => {
                return Err(format!(
                    "unknown option {other:?}, expected --level, --len or --sealed"
                ));
            }
        }
    }
    Ok(probe)
}

/// `spread`'s `--help`: what it reads and the pipe that fetches it.
const SPREAD_USAGE: &str = "\
usage: baseline_gate spread [--fp] < logs

Reads CI log text on stdin, keeps the `bench speed gate: decode cost ...` lines
`baseline_gate speed` prints, and prints runs, min, median, max and range
((max - min) / min) of the cost per CPU model. `--fp` reads the
`bench speed gate: fp kernel decode cost ...` lines instead, the candidate
kernel #1184 validates; only runs of a build that prints them carry any.

The `ratio` job's log of every `ci.yml` push run on main:

  gh run list --workflow ci.yml --branch main --event push --limit 200 \\
      --json databaseId --jq '.[].databaseId' \\
    | while read -r id; do gh run view \"$id\" --log; done \\
    | cargo run -p mothergod-bench --release --bin baseline_gate -- spread
";

/// `pair`'s `--help`: what it runs, what its line says, and how to build
/// the base it reads.
const PAIR_USAGE: &str = "\
usage: baseline_gate pair <base binary> [--pairs <n>]

Times the gate cases' decode in the base build and in this build, each a
child process running `decode-seconds`, in <n> pairs (default 7), the order
alternating base first. Prints each pair, then one line: the median of the
pairs' head/base time ratios, the pair count and range, the margin (the
run's own spread, never under PAIR_NOISE_FLOOR) and the head's change in
decode time, or no reading inside the margin, on the CPU model named.
A decode speed claim and its review each paste that line from their own
runner.

The base must be a build with the `decode-seconds` mode (issue #1978).
Build it once from the commit the head is compared against:

  git worktree add ../base <commit>
  cargo build --manifest-path ../base/Cargo.toml -p mothergod-bench \\
      --release --bin baseline_gate
  cargo run -p mothergod-bench --release --bin baseline_gate -- \\
      pair ../base/target/release/baseline_gate
";

/// Pairs `pair` runs without `--pairs`: odd, so the median is one pair's
/// ratio.
const DEFAULT_PAIRS: NonZeroUsize = NonZeroUsize::new(7).expect("nonzero");

/// The base binary and pair count `pair`'s arguments name: the binary
/// first, then `--pairs <n>` with `n` at least 1. `Err` names the first
/// argument it cannot read.
fn parse_pair_args(
    args: impl IntoIterator<Item = String>,
) -> Result<(PathBuf, NonZeroUsize), String> {
    let mut args = args.into_iter();
    let base = args
        .next()
        .filter(|base| !base.starts_with("--"))
        .ok_or("pair needs the base binary first; see `pair --help`")?;
    let mut pairs = DEFAULT_PAIRS;
    while let Some(arg) = args.next() {
        if arg != "--pairs" {
            return Err(format!("unknown pair option {arg:?}, expected --pairs"));
        }
        let value = args.next().unwrap_or_default();
        pairs = value
            .parse()
            .map_err(|_| format!("--pairs {value:?}: a count of at least 1"))?;
    }
    Ok((PathBuf::from(base), pairs))
}

/// `binary`'s `decode-seconds` reading, its seconds and bytes, the child's
/// stderr passed through. `Err` names the binary when it cannot run or
/// prints no seconds line.
fn decode_seconds_of(binary: &Path) -> Result<(f64, usize), String> {
    let output = Command::new(binary)
        .arg("decode-seconds")
        .stderr(Stdio::inherit())
        .output()
        .map_err(|err| format!("failed to run {}: {err}", binary.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    match pair::parse_seconds_line(&stdout) {
        Some(reading) if output.status.success() => Ok(reading),
        _ => Err(format!(
            "{} decode-seconds ({}) printed no seconds line; \
             a build without issue #1978's `decode-seconds` mode cannot be a base",
            binary.display(),
            output.status
        )),
    }
}

/// The `pair` mode: `pairs` pairs of `base` and this build's own binary,
/// each printed as it lands, pooled into the report. `Err` when either
/// build cannot be read, or when the two decode different byte counts,
/// because their times would be of two workloads.
fn run_pairs(base: &Path, pairs: NonZeroUsize) -> Result<PairReport, String> {
    let head =
        std::env::current_exe().map_err(|err| format!("failed to locate this build: {err}"))?;
    let mut read = Vec::with_capacity(pairs.get());
    for index in 0..pairs.get() {
        let head_first = pair::head_first(index);
        let ((base_seconds, base_bytes), (head_seconds, head_bytes)) = if head_first {
            let head = decode_seconds_of(&head)?;
            (decode_seconds_of(base)?, head)
        } else {
            let base = decode_seconds_of(base)?;
            (base, decode_seconds_of(&head)?)
        };
        if base_bytes != head_bytes {
            return Err(format!(
                "base decoded {base_bytes} bytes and head {head_bytes}: \
                 the gate cases differ, so the times are of two workloads"
            ));
        }
        let pair = Pair {
            base: base_seconds,
            head: head_seconds,
        };
        println!(
            "pair {} of {pairs}, {} first: base {base_seconds:.6} s, head {head_seconds:.6} s, head/base {:.4}",
            index + 1,
            if head_first { "head" } else { "base" },
            pair.ratio()
        );
        read.push(pair);
    }
    Ok(PairReport::new(cpu_model(), read).expect("a nonzero count ran at least one pair"))
}

/// The `instructions` mode: this build's `decode-once` under callgrind,
/// the total it collected over the gate cases' bytes. `Err` names what
/// failed: no `valgrind`, a run that failed, or one that collected nothing.
fn run_instructions() -> Result<String, String> {
    let binary =
        std::env::current_exe().map_err(|err| format!("failed to locate this build: {err}"))?;
    let out_file =
        std::env::temp_dir().join(format!("mothergod-callgrind.{}.out", std::process::id()));
    let output = Command::new("valgrind")
        .args(instructions::valgrind_args(&out_file, &binary))
        .env("GLIBC_TUNABLES", instructions::PINNED_TUNABLES)
        .stdout(Stdio::null())
        .output()
        .map_err(|err| format!("failed to run valgrind (is it installed?): {err}"));
    // The profile is read by nobody here; a leftover file is a temp file.
    drop(std::fs::remove_file(&out_file));
    let output = output?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        return Err(format!("valgrind exited {}:\n{stderr}", output.status));
    }
    let total = instructions::parse_collected(&stderr)
        .filter(|&total| total > 0)
        .ok_or_else(|| format!("valgrind printed no collected instructions:\n{stderr}"))?;
    let bytes = mothergod_bench::baseline::cases()
        .iter()
        .map(|case| case.data.len())
        .sum();
    Ok(instructions::instructions_line(total, bytes))
}

/// The `instructions` mode's line on stdout, or its error on stderr.
fn instructions_mode() -> ExitCode {
    match run_instructions() {
        Ok(line) => {
            println!("{line}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

/// The `pair` mode over the arguments after it: its usage on `--help`,
/// else [`run_pairs`] and the report's line.
fn pair_mode(args: Vec<String>) -> ExitCode {
    if matches!(args.first().map(String::as_str), Some("--help" | "-h")) {
        print!("{PAIR_USAGE}");
        return ExitCode::SUCCESS;
    }
    match parse_pair_args(args).and_then(|(base, pairs)| run_pairs(&base, pairs)) {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "check".to_string());
    if mode == "spread" {
        let kernel = match args.next().as_deref() {
            Some("--help" | "-h") => {
                print!("{SPREAD_USAGE}");
                return ExitCode::SUCCESS;
            }
            Some("--fp") => speed::Kernel::Fp,
            None => speed::Kernel::Walk,
            Some(other) => {
                eprintln!("unknown spread option {other:?}; see `spread --help`");
                return ExitCode::FAILURE;
            }
        };
        let mut log = String::new();
        if let Err(err) = std::io::stdin().read_to_string(&mut log) {
            eprintln!("failed to read stdin: {err}");
            return ExitCode::FAILURE;
        }
        let rows = speed::spread(kernel, &log);
        if rows.is_empty() {
            eprintln!("no cost line of that kernel on stdin; see `spread --help`");
            return ExitCode::FAILURE;
        }
        print!("{}", speed::format_spread(&rows));
        return ExitCode::SUCCESS;
    }
    if mode == "speed" {
        measure_decode_cost();
        return ExitCode::SUCCESS;
    }
    if mode == "decode-seconds" {
        let (seconds, bytes) = speed::decode_seconds(&mothergod_bench::baseline::cases());
        println!("{}", pair::seconds_line(seconds, bytes));
        return ExitCode::SUCCESS;
    }
    if mode == "decode-once" {
        speed::decode_once(&mothergod_bench::baseline::cases());
        return ExitCode::SUCCESS;
    }
    if mode == "instructions" {
        return instructions_mode();
    }
    if mode == "pair" {
        return pair_mode(args.collect());
    }
    let baseline_file = if mode == "delta" {
        let Some(file) = args.next() else {
            eprintln!(
                "usage: baseline_gate delta <baseline file> [--level <1-4>] [--len <bytes>] [--sealed]"
            );
            return ExitCode::FAILURE;
        };
        Some(PathBuf::from(file))
    } else {
        None
    };
    let probe = if matches!(mode.as_str(), "measure" | "delta") {
        match parse_probe(args) {
            Ok(probe) => probe,
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        Probe::default()
    };
    match mode.as_str() {
        "measure" => {
            print!("{}", format_baseline(&probe.measure()));
            ExitCode::SUCCESS
        }
        "delta" => {
            let path = baseline_file.expect("delta always reads its file argument above");
            match delta_report(&path, probe, |probe| probe.measure().bpb()) {
                Ok(report) => {
                    print!("{report}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("{err}");
                    ExitCode::FAILURE
                }
            }
        }
        "write" => write(&measure_gate()),
        "check" => check(&measure_gate()),
        other => {
            eprintln!(
                "unknown mode {other:?}, expected \"check\", \"write\", \"speed\", \"spread\", \"measure\", \"delta\", \"pair\", \"instructions\", \"decode-seconds\" or \"decode-once\""
            );
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BTreeMap, CaseSet, DEFAULT_PAIRS, PathBuf, Probe, Snapshot, delta_report, format_baseline,
        parse_pair_args, parse_probe,
    };
    use mothergod::Level;
    use mothergod_bench::baseline::Entry;

    fn scratch_baseline(name: &str, text: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("mothergod-delta-{}-{name}", std::process::id()));
        std::fs::write(&path, text).unwrap();
        path
    }

    /// A baseline file of `(name, bpb)` rows recording `probe`, in the
    /// shape `measure` emits, or `write` when `probe` is `None`.
    fn baseline_text(probe: Option<Probe>, rows: &[(&str, u32)]) -> String {
        let cases = rows
            .iter()
            .map(|&(name, bpb)| {
                (
                    name.to_string(),
                    Entry {
                        bpb: f64::from(bpb),
                        digest: 0,
                    },
                )
            })
            .collect();
        format_baseline(&Snapshot { probe, cases })
    }

    /// The default probe with the sealed set.
    fn sealed() -> Probe {
        Probe {
            set: CaseSet::Sealed,
            ..Probe::default()
        }
    }

    /// `delta_report` against `rows` recording `recorded`, read by `probe`,
    /// with `measured` as the measurement.
    fn delta(
        name: &str,
        recorded: Option<Probe>,
        rows: &[(&str, u32)],
        probe: Probe,
        measured: &[(&str, f64)],
    ) -> Result<String, String> {
        let path = scratch_baseline(name, &baseline_text(recorded, rows));
        let measured = measured
            .iter()
            .map(|&(name, bpb)| (name.to_string(), bpb))
            .collect::<BTreeMap<_, _>>();
        let report = delta_report(&path, probe, |_| measured);
        std::fs::remove_file(&path).unwrap();
        report
    }

    #[test]
    fn delta_report_is_ok_on_a_regression_past_the_gate_tolerance() {
        let report = delta(
            "regression",
            Some(Probe::default()),
            &[("a", 1), ("b", 2)],
            Probe::default(),
            &[("a", 5.0), ("b", 1.0)],
        )
        .expect("a regression is a report, not an error");
        assert_eq!(
            report,
            "a: 1.000000 -> 5.000000 bits/byte (+4.000000)\n\
             b: 2.000000 -> 1.000000 bits/byte (-1.000000)\n\
             train mean +1.500000 bits/byte over 2 cases\n"
        );
    }

    #[test]
    fn delta_report_names_the_sealed_mean_on_a_sealed_read() {
        let report = delta(
            "sealed",
            Some(sealed()),
            &[("a", 2)],
            sealed(),
            &[("a", 1.0)],
        )
        .unwrap();
        assert!(
            report.ends_with("sealed mean -1.000000 bits/byte over 1 cases\n"),
            "{report}"
        );
    }

    #[test]
    fn delta_report_reads_a_file_without_a_probe_record_as_the_default_probe() {
        // `bench/baseline.json`'s shape: no record, a reach case no probe reads.
        let rows = [("a", 2), ("reach", 3)];
        let report = delta("gate", None, &rows, Probe::default(), &[("a", 1.0)]).unwrap();
        assert_eq!(
            report,
            "a: 2.000000 -> 1.000000 bits/byte (-1.000000)\n\
             train mean -1.000000 bits/byte over 1 cases\n"
        );
        let err = delta("gate-sealed", None, &rows, sealed(), &[]).unwrap_err();
        assert!(
            err.contains(
                "records no probe, read as `--level 3 --len 50000`, \
                 this delta reads `--level 3 --len 50000 --sealed`"
            ),
            "{err}"
        );
    }

    #[test]
    fn delta_report_refuses_a_file_measured_at_another_level_or_length_before_measuring() {
        // #1894: the case names agree, so only the record tells the reads apart.
        let recorded = Probe {
            len: 20_000,
            ..Probe::default()
        };
        for (probe, named) in [
            (
                Probe {
                    len: 50_000,
                    ..recorded
                },
                "this delta reads `--level 3 --len 50000`",
            ),
            (
                Probe {
                    level: Level::Fast,
                    ..recorded
                },
                "this delta reads `--level 2 --len 20000`",
            ),
            (
                sealed(),
                "this delta reads `--level 3 --len 50000 --sealed`",
            ),
        ] {
            let path = scratch_baseline("mismatch", &baseline_text(Some(recorded), &[("a", 2)]));
            let result = delta_report(&path, probe, |_| panic!("measured past a refusal"));
            std::fs::remove_file(&path).unwrap();
            let err = result.expect_err(named);
            assert!(
                err.contains("was measured with `--level 3 --len 20000`"),
                "{err}"
            );
            assert!(err.contains(named), "{err}");
        }
    }

    #[test]
    fn delta_report_errs_naming_a_measured_case_the_file_lacks() {
        // #1892: a sealed read of a file holding no sealed case has no mean.
        let disjoint = delta(
            "disjoint",
            Some(sealed()),
            &[("train", 2)],
            sealed(),
            &[("s1", 1.0), ("s2", 1.0)],
        );
        let err = disjoint.expect_err("no shared case is no mean");
        assert!(
            err.contains("holds 0 of the 2 sealed cases measured (missing: s1, s2)"),
            "{err}"
        );
        // One shared case of two still leaves the mean without a denominator.
        let partial = delta(
            "partial",
            None,
            &[("train", 2)],
            Probe::default(),
            &[("s1", 1.0), ("train", 1.0)],
        );
        let err = partial.expect_err("a missing case is no mean");
        assert!(
            err.contains("holds 1 of the 2 train cases measured (missing: s1)"),
            "{err}"
        );
    }

    #[test]
    fn delta_report_errs_on_an_unreadable_or_malformed_file() {
        let missing = std::env::temp_dir().join("mothergod-delta-no-such-file");
        assert!(delta_report(&missing, Probe::default(), |_| BTreeMap::new()).is_err());
        let path = scratch_baseline("malformed", "{\n  not valid\n}\n");
        let result = delta_report(&path, Probe::default(), |_| BTreeMap::new());
        std::fs::remove_file(&path).unwrap();
        assert!(result.is_err());
    }

    fn pair_args(args: &[&str]) -> Result<(PathBuf, usize), String> {
        parse_pair_args(args.iter().map(ToString::to_string))
            .map(|(base, pairs)| (base, pairs.get()))
    }

    #[test]
    fn pair_reads_the_base_and_an_optional_count() {
        assert_eq!(
            pair_args(&["base/baseline_gate"]),
            Ok((PathBuf::from("base/baseline_gate"), DEFAULT_PAIRS.get()))
        );
        assert_eq!(
            pair_args(&["b", "--pairs", "3"]),
            Ok((PathBuf::from("b"), 3))
        );
    }

    #[test]
    fn pair_arguments_it_cannot_read_are_errors_naming_them() {
        for (args, named) in [
            (&[][..], "base binary first"),
            (&["--pairs", "3"], "base binary first"),
            (&["b", "--pairs", "0"], "\"0\""),
            (&["b", "--pairs", "-1"], "\"-1\""),
            (&["b", "--pairs"], "\"\""),
            (&["b", "--rounds", "3"], "\"--rounds\""),
        ] {
            let err = pair_args(args).expect_err(&format!("{args:?}"));
            assert!(err.contains(named), "{args:?}: {err}");
        }
    }

    fn probe(args: &[&str]) -> Result<Probe, String> {
        parse_probe(args.iter().map(ToString::to_string))
    }

    #[test]
    fn no_option_is_the_default_probe() {
        assert_eq!(probe(&[]), Ok(Probe::default()));
    }

    #[test]
    fn every_option_moves_its_own_field() {
        let read = probe(&["--len", "4000000", "--sealed", "--level", "2"]).unwrap();
        assert_eq!(
            read,
            Probe {
                set: CaseSet::Sealed,
                level: Level::Fast,
                len: 4_000_000,
            }
        );
    }

    #[test]
    fn an_unreadable_option_is_an_error_naming_it() {
        for (args, named) in [
            (&["--level", "5"][..], "\"5\""),
            (&["--level", "22"], "\"22\""),
            (&["--level"], "\"\""),
            (&["--len", "0"], "\"0\""),
            (&["--len", "-1"], "\"-1\""),
            (&["--len"], "\"\""),
            (&["--train"], "\"--train\""),
        ] {
            let err = probe(args).expect_err(&format!("{args:?}"));
            assert!(err.contains(named), "{args:?}: {err}");
        }
    }
}
