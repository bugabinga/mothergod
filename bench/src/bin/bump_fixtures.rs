//! The fixture rewrites a `FORMAT_VERSION` bump owes (issue #1914), in one
//! command: run it after the bump, in the same working tree.
//!
//! 1. Every `tests/golden/` pair that names an older version is re-recorded
//!    as `v<FORMAT_VERSION>-<name>` from its plaintext, each with its old
//!    and new `.mgdc` length and CRC-32 on one line. The PR body's
//!    declared regeneration is pasted from these lines. The old pair is
//!    removed while neither `CHANGELOG.md` holds a released version's
//!    heading nor a version tag exists, and stays unchanged once either
//!    does (`Predecessor`); the line before the pairs names the sign.
//!    The same sign decides `tests/golden/superseded/`: its pairs below the
//!    current version are removed before a release and stay after one,
//!    each named on a `superseded ... removed` line.
//! 2. Every `tests/adversarial/` seed at the previous version is re-stamped
//!    to the current one, its CRC-32 recomputed where it carried a valid
//!    one.
//! 3. Every seed is checked against the error variant `tests/adversarial.rs`
//!    pins it to, and the command fails naming each that no longer bites.
//! 4. `baseline_gate write` records `bench/baseline.json`, which holds each
//!    case that grew at its old value (issue #1230). A deliberate loosening
//!    stays a hand edit.
//!
//! Nothing stale, nothing rewritten: the command says so and stops before
//! step 4, since a run that is no bump has no baseline to re-record.
//! `tests/golden.rs` and `tests/adversarial.rs` stay the check of the
//! result. The prose that names a version (spec, README, CHANGELOG, site)
//! stays the PR's.
//!
//! Usage: `cargo run -p mothergod-bench --release --bin bump_fixtures`.

use std::path::Path;
use std::process::{Command, ExitCode};

use mothergod::FORMAT_VERSION;
use mothergod_bench::fixtures::{
    Predecessor, bump_golden, bump_seeds, bump_superseded, release_sign, seed_failures,
};
use mothergod_bench::repo_root;

fn main() -> ExitCode {
    if std::env::args().len() > 1 {
        eprintln!("usage: bump_fixtures (no arguments; it rewrites the working tree)");
        return ExitCode::FAILURE;
    }
    match run(&repo_root()) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(err) => {
            eprintln!("bump_fixtures: {err}");
            ExitCode::FAILURE
        }
    }
}

/// What a bump does with the old golden pairs, said on stdout with the sign
/// it read, so the PR body's pasted lines show which branch ran.
fn predecessor(root: &Path) -> std::io::Result<Predecessor> {
    let changelog = std::fs::read_to_string(root.join("CHANGELOG.md"))?;
    let tags = Command::new("git")
        .current_dir(root)
        .args(["tag", "--list"])
        .output()?;
    if !tags.status.success() {
        return Err(std::io::Error::other("git tag --list failed"));
    }
    let tags = String::from_utf8_lossy(&tags.stdout);
    match release_sign(&changelog, &tags) {
        Some(sign) => println!("a release exists ({sign}): old golden pairs are kept"),
        None => {
            println!("no release sign in CHANGELOG.md or the tags: old golden pairs are deleted");
        }
    }
    Ok(Predecessor::of_signs(&changelog, &tags))
}

/// The four steps over the repository at `root`; `Ok(false)` when a seed no
/// longer bites or the baseline write failed.
fn run(root: &Path) -> std::io::Result<bool> {
    let Some(previous) = FORMAT_VERSION.checked_sub(1) else {
        return Ok(true);
    };
    let predecessor = predecessor(root)?;
    let golden = bump_golden(&root.join("tests/golden"), FORMAT_VERSION, predecessor)?;
    for pair in &golden {
        println!(
            "{} -> {}: {} -> {} bytes, crc32 {:08x} -> {:08x}",
            pair.from, pair.to, pair.old.len, pair.new.len, pair.old.crc32, pair.new.crc32
        );
    }
    let superseded = bump_superseded(
        &root.join("tests/golden/superseded"),
        FORMAT_VERSION,
        predecessor,
    )?;
    for stem in &superseded {
        println!("{stem}: superseded pair removed, its version decodes no more");
    }
    let seeds = bump_seeds(&root.join("tests/adversarial"), previous, FORMAT_VERSION)?;
    for seed in &seeds {
        println!("{seed}: re-stamped to version {FORMAT_VERSION}");
    }
    println!(
        "version {FORMAT_VERSION}: {} golden pairs re-recorded, {} superseded pairs removed, {} seeds re-stamped",
        golden.len(),
        superseded.len(),
        seeds.len()
    );
    let failures = seed_failures(&root.join("tests/adversarial"))?;
    for failure in &failures {
        eprintln!("seed no longer bites: {failure}");
    }
    if golden.is_empty() && superseded.is_empty() && seeds.is_empty() {
        println!("nothing names version {previous}: not a bump, baseline left");
        return Ok(failures.is_empty());
    }
    let wrote = write_baseline(root);
    Ok(failures.is_empty() && wrote)
}

/// Runs `baseline_gate write` under the cargo that ran this binary.
fn write_baseline(root: &Path) -> bool {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let status = Command::new(cargo)
        .current_dir(root)
        .args([
            "run",
            "-p",
            "mothergod-bench",
            "--release",
            "--bin",
            "baseline_gate",
            "--",
            "write",
        ])
        .status();
    match status {
        Ok(status) => status.success(),
        Err(err) => {
            eprintln!("bump_fixtures: baseline_gate write did not start: {err}");
            false
        }
    }
}
