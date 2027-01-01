//! `sorted_size`'s output and exit codes (charter #2131): the lines a
//! finals read copies, the usage guard, and no total over a part of the
//! files.

use mothergod_bench::sorted::{BLOCK_LEN, kept, trials};
use std::process::Command;

fn run(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_sorted_size"))
        .args(args)
        .output()
        .expect("sorted_size spawns");
    (
        output.status.code().expect("exits, not killed"),
        String::from_utf8(output.stdout).expect("utf8"),
        String::from_utf8(output.stderr).expect("utf8"),
    )
}

#[test]
#[cfg_attr(
    target_os = "android",
    ignore = "android-runner ships only the test executable; CARGO_BIN_EXE_sorted_size is a host path (#518)"
)]
fn each_block_leads_with_its_kept_trial_and_the_total_sums_the_files() {
    let dir = std::env::temp_dir().join(format!("sorted_size-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("scratch dir");
    let payload = b"one sorted block per line. ".repeat(20);
    let keep = kept(&trials(&payload, BLOCK_LEN)[0]);
    let file = dir.join("input.txt");
    std::fs::write(&file, &payload).expect("scratch file");
    let path = file.to_str().expect("utf8 path");
    let missing = dir.join("missing");
    let missing = missing.to_str().expect("utf8 path");

    let (code, stdout, _) = run(&[path, path]);
    let (failed, partial, stderr) = run(&[path, missing]);
    std::fs::remove_dir_all(&dir).expect("scratch cleanup");

    assert_eq!(code, 0);
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 5, "{stdout}");
    let opening = format!("{path} block 0: {:?} {}, ", keep.filter, keep.bytes);
    assert!(lines[0].starts_with(&opening), "{stdout}");
    let opening = format!("{path}: {} bytes to {}, ", payload.len(), keep.bytes);
    assert!(lines[1].starts_with(&opening), "{stdout}");
    assert_eq!(lines[2..4], lines[..2]);
    let opening = format!("total: {} bytes to {}, ", 2 * payload.len(), 2 * keep.bytes);
    assert!(lines[4].starts_with(&opening), "{stdout}");

    assert_eq!(failed, 1);
    assert!(stderr.starts_with(missing), "{stderr}");
    assert!(!partial.contains("total"), "{partial}");
}

#[test]
#[cfg_attr(
    target_os = "android",
    ignore = "android-runner ships only the test executable; CARGO_BIN_EXE_sorted_size is a host path (#518)"
)]
fn a_flag_or_no_argument_prints_the_usage_and_exits_two() {
    for args in [&[][..], &["--help"], &["-"], &["file.txt", "--help"]] {
        let (code, _, stderr) = run(args);
        assert_eq!(
            (code, stderr.as_str()),
            (2, "usage: sorted_size <file>...\n"),
            "{args:?}"
        );
    }
}
