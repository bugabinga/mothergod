//! Times the worst-case decode of each coded method at its output ceiling,
//! one after the other in one process, and prints each wall time, the
//! stream bound, and the CPU (issues #1915, #2133). The stream bound is what
//! a caller of `decompress` has: [`codec::MAX_DECODED_LEN`], the most output
//! the coded frames of a buffered stream total, times the dearer of the two
//! per-byte rates (ADR-0090). The payloads and why they are the worst case:
//! [`mothergod_bench::hostile`].
//!
//! The exit code is non-zero only when a decode stops short of its declared
//! length ([`mothergod_bench::hostile::time`] panics): a time carries no
//! verdict, because a seconds figure on one CPU cannot be checked on another.
//!
//! Usage: `cargo run -p mothergod-bench --release --bin hostile_decode`.
//! Expect minutes per method: the run is the measurement, not a gate CI
//! can afford per PR.

use mothergod::codec;
use mothergod_bench::hostile::{Method, time};
use mothergod_bench::reference::cpu_model;
use std::process::ExitCode;

fn main() -> ExitCode {
    if std::env::args().len() > 1 {
        eprintln!("usage: hostile_decode (takes no arguments)");
        return ExitCode::FAILURE;
    }
    if cfg!(debug_assertions) {
        eprintln!("hostile_decode times the release build; rerun with --release");
        return ExitCode::FAILURE;
    }
    let cpu = cpu_model().unwrap_or_else(|| "unknown CPU".to_string());
    println!("hostile decode at each ceiling on {cpu}");
    let readings = Method::ALL.map(|method| {
        let reading = time(method, method.ceiling());
        println!("{}", reading.line());
        reading
    });
    let dearest = readings
        .into_iter()
        .max_by(|a, b| a.ns_per_byte().total_cmp(&b.ns_per_byte()))
        .expect("Method::ALL is not empty");
    println!(
        "stream bound: {} bytes at {}'s {:.0} ns/byte, {:.0} s",
        codec::MAX_DECODED_LEN,
        dearest.method.name(),
        dearest.ns_per_byte(),
        f64::from(codec::MAX_DECODED_LEN) * dearest.ns_per_byte() / 1e9
    );
    ExitCode::SUCCESS
}
