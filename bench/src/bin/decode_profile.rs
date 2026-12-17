//! Prints where the default level's decode time goes, per stage, over the
//! files named on the command line (issue #1930, journal S2-R43): the table
//! charter #1922 prices each candidate against, from one command instead of
//! a recipe typed per session.
//!
//! The binary builds the `mothergod` CLI in release with line tables only
//! (`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`, codegen unchanged) into
//! `target/profile`, compresses each file with it at the default level,
//! then decodes each frame under `perf record -e task-clock -g -F 999`,
//! pinned to the highest-numbered CPU with `taskset`, and fails when a
//! decode differs from its file. [`mothergod_bench::decode_profile`]
//! attributes each sample to a stage through its inline chain and prints
//! the table, CPU seconds by the `task-clock` periods, then the same
//! seconds per token class over the tokens
//! [`mothergod::codec::byte_classes`] counts in the frames. Work files are deleted file by file, so the disk holds one
//! file's frame, output and samples at a time.
//!
//! Needs `perf` and `taskset` on `PATH` and `perf_event_paranoid` at 1 or
//! below; a GitHub-hosted runner ships 4, so run `sudo sysctl
//! kernel.perf_event_paranoid=1` first. The event is named, never perf's
//! default: where the host exposes a PMU the default is `cpu/cycles/P`,
//! whose periods are cycles, and the table read them as nanoseconds, 3.9x
//! the decode's CPU time on an Intel Xeon 6975P-C (#2142).
//!
//! Usage: `cargo run -p mothergod-bench --release --bin decode_profile --
//! <file>...`. Encode dominates the wall time: about 27 minutes for all
//! 12 Silesia files at `-3` on an AMD EPYC 9V45.
//!
//! `decode_profile --vectorized` reads no file and needs no `perf`: it
//! emits the optimized LLVM IR of the CLI's library and binary, with line
//! tables, into `target/profile-ir`, emptied first so every run compiles
//! and reads only the IR it wrote, which stays there for inspection until
//! the next run. It demangles the symbols with `c++filt` (binutils 2.36 or
//! later reads Rust's v0 scheme; an older one is refused), and prints how many
//! distinct loops LLVM vectorized per stage, by
//! [`mothergod_bench::decode_profile::Vectorized`]. The IR is built at one
//! codegen unit, where the shipped release build has 16, because above
//! one unit rustc writes an IR file per unit and ignores the `--emit`
//! path (rustc 1.100.1); inlining can
//! differ between the two, so a loop's verdict in the shipped build is
//! inferred from this one, not read. The loop-vectorize remark is not the
//! source: rustc prints none above one unit, and each names only the
//! innermost inlined location, `library/core` for an iterator loop
//! (issue #1930).

use mothergod::codec::{ByteClasses, byte_classes};
use mothergod_bench::decode_profile::{
    Tally, Vectorized, format_classes, format_table, format_vectorized, symbols,
};
use mothergod_bench::reference::{cpu_model, tool_version};
use mothergod_bench::repo_root;
use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const USAGE: &str = "usage: decode_profile <file>... | decode_profile --vectorized";

/// What the arguments ask for.
enum Mode {
    /// The stage table of the decodes of these files, under `perf`.
    Profile(Vec<PathBuf>),
    /// The vectorized loops per stage, from the optimized IR.
    Vectorized,
}

impl Mode {
    /// The mode `args` name, or `None` for the usage line: no argument, or
    /// any flag but a lone `--vectorized`.
    fn parse(args: Vec<String>) -> Option<Self> {
        if args == ["--vectorized"] {
            return Some(Self::Vectorized);
        }
        // The flag guard reads the strings: `Path::starts_with` compares
        // whole components, so on a `PathBuf` only a bare `-` matched
        // (#1935).
        if args.is_empty() || args.iter().any(|arg| arg.starts_with('-')) {
            return None;
        }
        Some(Self::Profile(args.into_iter().map(PathBuf::from).collect()))
    }
}

/// The sampled event, a software clock on every host: its periods are the
/// nanoseconds of CPU time [`Tally`] sums.
const EVENT: &str = "task-clock";

/// Samples per second of [`EVENT`], S2-R43's rate.
const FREQUENCY: &str = "999";

/// Runs `command` to completion, its stdout into `stdout` when given.
fn run(command: &mut Command, stdout: Option<&Path>) -> Result<(), String> {
    if let Some(path) = stdout {
        let file = File::create(path).map_err(|err| format!("{}: {err}", path.display()))?;
        command.stdout(file);
    }
    let status = command
        .status()
        .map_err(|err| format!("{command:?}: {err}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{command:?} exited with {status}"))
    }
}

/// Refuses a kernel that would not let `perf` sample this user's process,
/// naming the command that fixes it.
fn check_paranoid() -> Result<(), String> {
    let path = "/proc/sys/kernel/perf_event_paranoid";
    let text = std::fs::read_to_string(path).map_err(|err| format!("{path}: {err}"))?;
    let level: i32 = text
        .trim()
        .parse()
        .map_err(|_| format!("{path}: {text:?} is not a level"))?;
    if level > 1 {
        return Err(format!(
            "{path} is {level}; perf needs 1 or below: sudo sysctl kernel.perf_event_paranoid=1"
        ));
    }
    Ok(())
}

/// Builds the CLI with line tables into `target/profile` and returns its
/// path; a separate target directory, so the ordinary release build keeps
/// its cache.
fn build(root: &Path) -> Result<PathBuf, String> {
    let target = root.join("target/profile");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    run(
        Command::new(cargo)
            .args(["build", "--quiet", "--release", "--bin", "mothergod"])
            .arg("--manifest-path")
            .arg(root.join("Cargo.toml"))
            .env("CARGO_PROFILE_RELEASE_DEBUG", "line-tables-only")
            .env("CARGO_TARGET_DIR", &target),
        None,
    )?;
    Ok(target.join("release/mothergod"))
}

/// Compresses `input`, decodes it under `perf` on `cpu`, checks the
/// decode, adds its samples to `tally` and its frame's tokens to
/// `classes`; returns the file's length.
fn profile(
    mothergod: &Path,
    input: &Path,
    work: &Path,
    cpu: &str,
    tally: &mut Tally,
    classes: &mut ByteClasses,
) -> Result<usize, String> {
    let frame = work.join("frame.mgdc");
    let decoded = work.join("decoded");
    let samples = work.join("perf.data");
    run(
        Command::new(mothergod).arg("-3").arg("-c").arg(input),
        Some(&frame),
    )?;
    let coded = std::fs::read(&frame).map_err(|err| format!("{}: {err}", frame.display()))?;
    let counted = byte_classes(&coded).map_err(|err| format!("{}: {err}", frame.display()))?;
    classes.literals += counted.literals;
    classes.copies += counted.copies;
    classes.copied += counted.copied;
    classes.untokened += counted.untokened;
    run(
        Command::new("perf")
            .args([
                "record", "--quiet", "-e", EVENT, "-g", "-F", FREQUENCY, "-o",
            ])
            .arg(&samples)
            .args(["--", "taskset", "-c", cpu])
            .arg(mothergod)
            .arg("-dc")
            .arg(&frame),
        Some(&decoded),
    )?;
    let original = std::fs::read(input).map_err(|err| format!("{}: {err}", input.display()))?;
    let output = std::fs::read(&decoded).map_err(|err| format!("{}: {err}", decoded.display()))?;
    if output != original {
        return Err(format!(
            "{}: the decode differs from the file, a lossless failure",
            input.display()
        ));
    }
    let script = Command::new("perf")
        .args(["script", "-F", "ip,sym,dso,period", "--inline", "-i"])
        .arg(&samples)
        .stderr(Stdio::null())
        .output()
        .map_err(|err| format!("perf script: {err}"))?;
    if !script.status.success() {
        return Err(format!("perf script exited with {}", script.status));
    }
    let text = String::from_utf8(script.stdout).map_err(|err| format!("perf script: {err}"))?;
    tally.add(&text)?;
    for path in [&frame, &decoded, &samples] {
        std::fs::remove_file(path).map_err(|err| format!("{}: {err}", path.display()))?;
    }
    Ok(original.len())
}

fn main() -> ExitCode {
    let Some(mode) = Mode::parse(std::env::args().skip(1).collect()) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let result = match mode {
        Mode::Profile(inputs) => report(&inputs),
        Mode::Vectorized => vectorized(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("decode_profile: {err}");
            ExitCode::FAILURE
        }
    }
}

fn report(inputs: &[PathBuf]) -> Result<(), String> {
    check_paranoid()?;
    let perf = tool_version("perf").map_err(|err| format!("perf: {err}"))?;
    let root = repo_root();
    let mothergod = build(&root)?;
    let work = root.join("target/profile/decode_profile");
    std::fs::create_dir_all(&work).map_err(|err| format!("{}: {err}", work.display()))?;
    // The highest-numbered CPU: the first is where interrupts tend to land.
    let cpu = std::thread::available_parallelism()
        .map_or(0, |n| n.get() - 1)
        .to_string();

    let mut tally = Tally::default();
    let mut classes = ByteClasses::default();
    let mut bytes = 0;
    for input in inputs {
        eprintln!("profiling {}...", input.display());
        bytes += profile(&mothergod, input, &work, &cpu, &mut tally, &mut classes)?;
    }
    let machine = cpu_model().unwrap_or_else(|| "unknown CPU".to_string());
    println!(
        "mothergod -3 decode of {} file(s), {bytes} bytes, on CPU {cpu} of {machine}, \
         {perf}, {} {EVENT} samples at {FREQUENCY} Hz\n",
        inputs.len(),
        tally.samples
    );
    print!(
        "{}\n{}",
        format_table(&tally),
        format_classes(&tally, &classes)
    );
    Ok(())
}

/// Each of `symbols` as `c++filt` demangles it, a symbol it cannot read
/// unchanged; the list goes through a file in `work`, so no pipe fills
/// while it is written.
fn demangle(symbols: &BTreeSet<&str>, work: &Path) -> Result<HashMap<String, String>, String> {
    let list = work.join("symbols.txt");
    let text: String = symbols.iter().flat_map(|symbol| [*symbol, "\n"]).collect();
    std::fs::write(&list, text).map_err(|err| format!("{}: {err}", list.display()))?;
    let stdin = File::open(&list).map_err(|err| format!("{}: {err}", list.display()))?;
    let output = Command::new("c++filt")
        .stdin(stdin)
        .output()
        .map_err(|err| format!("c++filt: {err}"))?;
    if !output.status.success() {
        return Err(format!("c++filt exited with {}", output.status));
    }
    std::fs::remove_file(&list).map_err(|err| format!("{}: {err}", list.display()))?;
    let text = String::from_utf8(output.stdout).map_err(|err| format!("c++filt: {err}"))?;
    let names: Vec<&str> = text.lines().collect();
    if names.len() != symbols.len() {
        return Err(format!(
            "c++filt printed {} lines for {} symbols",
            names.len(),
            symbols.len()
        ));
    }
    // A `c++filt` older than binutils 2.36 echoes a v0 name unchanged, no
    // rule matches it, and every loop lands in `rest`: a table of zeros
    // read as "no stage vectorized". Refused here, not printed.
    if let Some(symbol) = symbols
        .iter()
        .zip(&names)
        .find_map(|(symbol, name)| (symbol.starts_with("_R") && symbol == name).then_some(symbol))
    {
        return Err(format!(
            "c++filt left the Rust v0 symbol {symbol} mangled; binutils 2.36 or later reads it"
        ));
    }
    Ok(symbols
        .iter()
        .zip(names)
        .map(|(symbol, name)| ((*symbol).to_string(), name.to_string()))
        .collect())
}

fn vectorized() -> Result<(), String> {
    let rustc = tool_version("rustc").map_err(|err| format!("rustc: {err}"))?;
    let root = repo_root();
    // Its own target directory: the profile build's and the ordinary
    // release build's caches survive a one-unit build. Emptied first,
    // because cargo's fingerprint does not track the `--emit` file: on a
    // fresh build rustc does not run, and the IR read would be a missing
    // or an earlier run's file. Every run compiles both crates.
    let target = root.join("target/profile-ir");
    match std::fs::remove_dir_all(&target) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("{}: {err}", target.display()));
        }
        _ => {}
    }
    std::fs::create_dir_all(&target).map_err(|err| format!("{}: {err}", target.display()))?;
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut found = Vectorized::default();
    for (crate_target, file) in [
        (&["--lib"][..], "lib.ll"),
        (&["--bin", "mothergod"][..], "bin.ll"),
    ] {
        let ir_path = target.join(file);
        run(
            Command::new(&cargo)
                .args(["rustc", "--quiet", "--release", "-p", "mothergod"])
                .args(crate_target)
                .arg("--manifest-path")
                .arg(root.join("Cargo.toml"))
                .arg("--")
                .arg(format!("--emit=llvm-ir={}", ir_path.display()))
                .env("CARGO_PROFILE_RELEASE_DEBUG", "line-tables-only")
                .env("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "1")
                .env("CARGO_TARGET_DIR", &target),
            None,
        )?;
        let ir = std::fs::read_to_string(&ir_path)
            .map_err(|err| format!("{}: {err}", ir_path.display()))?;
        let names = demangle(&symbols(&ir), &target)?;
        found
            .add(&ir, &names)
            .map_err(|err| format!("{}: {err}", ir_path.display()))?;
    }
    println!(
        "Vectorized loops of the mothergod CLI, library and binary, in the optimized IR \
         {rustc} emits at one codegen unit with line tables\n\n\
         The shipped release build has 16 units, whose inlining can differ: a loop's \
         verdict there is inferred from this build, not read. LLVM marks only the loops it \
         vectorized, so no row counts a loop that stayed scalar. The library holds the \
         encoders and `-4` too: a loop counts at the first ruled function of its chain, \
         whoever calls it, and in `rest` where none is. `libm`, `libc` and `kernel` have \
         no IR here.\n"
    );
    print!("{}", format_vectorized(&found));
    Ok(())
}
