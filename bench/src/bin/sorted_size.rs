//! Prints the size of each file named on the command line with `-4`'s
//! context-mixing model coding its sorted blocks, and the total
//! (`research/JOURNAL.md` S1-P10 slice 1, charter #2131): one line per
//! block with every filter's frame bytes, the kept one first, then one line
//! per file, then the total of several. What is priced:
//! [`mothergod_bench::sorted`].
//!
//! Size only, no rate: trials run beside each other.
//!
//! Usage: `cargo run -p mothergod-bench --release --bin sorted_size --
//! <file>...`. The cost is one context-mixing encode per filter per
//! block, a file's trials run one per logical CPU.

use mothergod_bench::baseline::bits_per_byte;
use mothergod_bench::sorted::{BLOCK_LEN, kept, trials};
use std::process::ExitCode;

const USAGE: &str = "usage: sorted_size <file>...";

/// `label`'s size line.
fn line(label: &str, bytes: usize, len: usize) -> String {
    format!(
        "{label}: {len} bytes to {bytes}, {:.6} b/B",
        bits_per_byte(bytes, len)
    )
}

/// Prints `path`'s lines and returns its frames' bytes and its length.
fn report(path: &str) -> Result<(usize, usize), String> {
    let data = std::fs::read(path).map_err(|err| format!("{path}: {err}"))?;
    let mut bytes = 0;
    for (block, mut trials) in trials(&data, BLOCK_LEN).into_iter().enumerate() {
        bytes += kept(&trials).bytes;
        // Stable, so a tie keeps `kept`'s order.
        trials.sort_by_key(|trial| trial.bytes);
        let sizes: Vec<String> = trials
            .iter()
            .map(|trial| format!("{:?} {}", trial.filter, trial.bytes))
            .collect();
        println!("{path} block {block}: {}", sizes.join(", "));
    }
    println!("{}", line(path, bytes, data.len()));
    Ok((bytes, data.len()))
}

fn main() -> ExitCode {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    if paths.is_empty() || paths.iter().any(|arg| arg.starts_with('-')) {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let (mut bytes, mut len) = (0, 0);
    for path in &paths {
        match report(path) {
            Ok((file_bytes, file_len)) => {
                bytes += file_bytes;
                len += file_len;
            }
            Err(err) => {
                // No total over a part of the files.
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
        }
    }
    if paths.len() > 1 {
        println!("{}", line("total", bytes, len));
    }
    ExitCode::SUCCESS
}
