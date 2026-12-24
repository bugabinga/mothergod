//! Scratch driver of charter #2273: `-3` at frame lengths of 16, 8 and
//! 4 MiB beside today's `compress` and the speed reference, on one corpus,
//! one process at a time through `field`'s instrument.
//!
//! `measure <silesia|canterbury> <mothergod|field>` prints one tab-separated
//! line per row and file; `summarize <file>...` folds every round's lines
//! by `FieldPoint::faster` and prints each row's aggregate and its shares
//! of `xz -9e`'s rates.

use mothergod::Level;
use mothergod_bench::corpus::{
    decompress_silesia, extract_canterbury, fetch_and_cache, parse_manifest,
};
use mothergod_bench::field::{
    FieldPoint, competitors, measure, measure_mothergod, measure_mothergod_framed,
    run_child_if_requested, xz_9e_with,
};
use mothergod_bench::frontier::{Row, speed_shares};
use mothergod_bench::repo_root;
use std::collections::BTreeMap;
use std::process::ExitCode;

const MIB: usize = 1024 * 1024;

fn corpus(name: &str) -> Result<Vec<(String, Vec<u8>)>, String> {
    let root = repo_root();
    let manifest = parse_manifest(
        &std::fs::read_to_string(root.join("bench/corpus.toml")).map_err(|e| e.to_string())?,
    );
    let cache = root.join("target/bench-corpus-cache");
    match name {
        "canterbury" => extract_canterbury(
            &fetch_and_cache(&manifest, "cantrbry", &cache).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string()),
        "silesia" => {
            let mut names: Vec<&str> = manifest
                .iter()
                .filter(|entry| entry.corpus == "silesia")
                .map(|entry| entry.name.as_str())
                .collect();
            names.sort_unstable();
            names
                .into_iter()
                .map(|n| {
                    let bytes = fetch_and_cache(&manifest, n, &cache).map_err(|e| e.to_string())?;
                    Ok((
                        n.to_string(),
                        decompress_silesia(&bytes).map_err(|e| e.to_string())?,
                    ))
                })
                .collect()
        }
        other => Err(format!("unknown corpus {other}")),
    }
}

fn print_point(row: &str, file: &str, len: usize, p: &FieldPoint) {
    println!(
        "{row}\t{file}\t{len}\t{}\t{}\t{}\t{}\t{}",
        p.compressed_len,
        p.encode_secs,
        p.decode_secs,
        p.encode_peak_rss_kib,
        p.decode_peak_rss_kib
    );
}

fn measure_group(corpus_name: &str, group: &str) -> Result<(), String> {
    let files = corpus(corpus_name)?;
    let program = std::env::current_exe().map_err(|e| e.to_string())?;
    let err = |e: std::io::Error| e.to_string();
    for (name, data) in &files {
        match group {
            "mothergod" => {
                let p = measure_mothergod(&program, Level::Best, data).map_err(err)?;
                print_point("compress -3", name, data.len(), &p);
                for mib in [16, 8, 4] {
                    let p = measure_mothergod_framed(&program, Level::Best, mib * MIB, data)
                        .map_err(err)?;
                    print_point(&format!("-3 at {mib} MiB"), name, data.len(), &p);
                }
            }
            "field" => {
                let mut rows = competitors();
                rows.retain(|c| ["xz -9e", "zstd -19"].contains(&c.label().as_str()));
                for c in &rows {
                    print_point(
                        &c.label(),
                        name,
                        data.len(),
                        &measure(c, data).map_err(err)?,
                    );
                }
                for t in ["-T0", "-T1"] {
                    let c = xz_9e_with(t);
                    print_point(
                        &format!("xz -9e {t}"),
                        name,
                        data.len(),
                        &measure(&c, data).map_err(err)?,
                    );
                }
            }
            other => return Err(format!("unknown group {other}")),
        }
    }
    Ok(())
}

fn summarize(paths: &[String]) -> Result<(), String> {
    let mut points: BTreeMap<(String, String), (usize, FieldPoint)> = BTreeMap::new();
    for path in paths {
        for line in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let f: Vec<&str> = line.split('\t').collect();
            let [row, file, len, clen, es, ds, er, dr] = f[..] else {
                continue;
            };
            let num = |s: &str| s.parse::<f64>().map_err(|e| format!("{line}: {e}"));
            let int = |s: &str| s.parse::<u64>().map_err(|e| format!("{line}: {e}"));
            let p = FieldPoint {
                compressed_len: usize::try_from(int(clen)?).map_err(|e| e.to_string())?,
                encode_secs: num(es)?,
                decode_secs: num(ds)?,
                encode_peak_rss_kib: int(er)?,
                decode_peak_rss_kib: int(dr)?,
            };
            let len = usize::try_from(int(len)?).map_err(|e| e.to_string())?;
            points
                .entry((row.to_string(), file.to_string()))
                .and_modify(|(_, old)| {
                    assert_eq!(old.compressed_len, p.compressed_len, "{row} {file}");
                    *old = old.faster(p);
                })
                .or_insert((len, p));
        }
    }
    let mut rows: BTreeMap<String, Vec<(usize, FieldPoint)>> = BTreeMap::new();
    for ((row, _), point) in &points {
        rows.entry(row.clone()).or_default().push(*point);
    }
    let rows: Vec<Row> = rows
        .iter()
        .map(|(label, files)| Row::aggregate(label, files))
        .collect();
    println!("row | files | bytes | b/B | enc MB/s | dec MB/s | peak KiB | enc share | dec share");
    for row in &rows {
        let shares = speed_shares(row, &rows)
            .map_or("none".to_string(), |(e, d)| format!("{e:.3} | {d:.3}"));
        println!(
            "{} | {} | {} | {:.6} | {:.3} | {:.3} | {} | {shares}",
            row.label,
            points.keys().filter(|(r, _)| *r == row.label).count(),
            row.compressed_len,
            row.bpb(),
            row.encode_mbps(),
            row.decode_mbps(),
            row.peak_rss_kib.unwrap_or(0),
        );
    }
    println!("per file, bytes per row:");
    for ((row, file), (_, p)) in &points {
        println!(
            "{row} | {file} | {} | enc {:.3} s | dec {:.3} s | dec peak {} KiB",
            p.compressed_len, p.encode_secs, p.decode_secs, p.decode_peak_rss_kib
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    if let Some(code) = run_child_if_requested() {
        return code;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("measure") if args.len() == 3 => measure_group(&args[1], &args[2]),
        Some("summarize") => summarize(&args[1..]),
        _ => Err(
            "usage: frame_size_probe measure <corpus> <group> | summarize <file>...".to_string(),
        ),
    };
    result.map_or_else(
        |e| {
            eprintln!("{e}");
            ExitCode::FAILURE
        },
        |()| ExitCode::SUCCESS,
    )
}
