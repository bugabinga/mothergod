//! The frontier table of issue #1340: every competitor level and mothergod
//! as one row each, aggregated over a corpus, with mothergod's two
//! neighbours on the ratio/encode-speed plane named.
//!
//! Pure over [`crate::field::FieldPoint`]s: no process, no file, so it
//! builds and tests under the default features, like [`crate::finals`].
//! [`format_section`] is the block `reference::frontier_section` appends to
//! each finals report.
//!
//! Speed on the plane is encode MB/s: it is the axis mothergod is furthest
//! from the field on (ROADMAP M5), and decode MB/s and peak RSS ride in the
//! same row as columns, not as a second plane.

use crate::baseline::bits_per_byte;
use crate::field::{FieldPoint, Tool, picked_levels};
use crate::finals::{FileMeasurement, mb_per_sec};
use crate::graph::escape_markdown_cell;
use crate::reference::DEFAULT_PASSES;
use std::fmt::Write as _;

/// One compressor at one level, aggregated over every file of a corpus.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// `"zstd -19"`, or whatever names mothergod's level.
    pub label: String,
    /// Total original bytes.
    pub original_len: usize,
    /// Total compressed bytes.
    pub compressed_len: usize,
    /// Total encode seconds, one process at a time.
    pub encode_secs: f64,
    /// Total decode seconds, one process at a time.
    pub decode_secs: f64,
    /// Highest resident set of any encode or decode process, KiB; `None`
    /// for a row over no files.
    pub peak_rss_kib: Option<u64>,
}

impl Row {
    /// The row for `label` over `files`, each `(original bytes, its point)`.
    ///
    /// Sizes and times add, so a rate is total bytes over total seconds and
    /// a big file weighs what it costs (the rule of `finals::format_report`'s
    /// aggregate row). Peak resident set is a maximum, never a sum: the
    /// processes ran one after another.
    #[must_use]
    pub fn aggregate(label: &str, files: &[(usize, FieldPoint)]) -> Self {
        Row {
            label: label.to_string(),
            original_len: files.iter().map(|(len, _)| len).sum(),
            compressed_len: files.iter().map(|(_, p)| p.compressed_len).sum(),
            encode_secs: files.iter().map(|(_, p)| p.encode_secs).sum(),
            decode_secs: files.iter().map(|(_, p)| p.decode_secs).sum(),
            peak_rss_kib: files
                .iter()
                .map(|(_, p)| p.encode_peak_rss_kib.max(p.decode_peak_rss_kib))
                .max(),
        }
    }

    /// mothergod's row over `measurements`, summed the way [`Row::aggregate`]
    /// sums, with the peak resident set a maximum as there.
    #[must_use]
    pub fn mothergod(measurements: &[FileMeasurement]) -> Self {
        Row {
            label: "mothergod".to_string(),
            original_len: measurements.iter().map(|m| m.original_len).sum(),
            compressed_len: measurements.iter().map(|m| m.mothergod_len).sum(),
            encode_secs: measurements.iter().map(|m| m.encode_secs).sum(),
            decode_secs: measurements.iter().map(|m| m.decode_secs).sum(),
            peak_rss_kib: measurements.iter().map(|m| m.peak_rss_kib).max(),
        }
    }

    /// Compressed bits per original byte.
    #[must_use]
    pub fn bpb(&self) -> f64 {
        bits_per_byte(self.compressed_len, self.original_len)
    }

    /// Encode rate, decimal MB/s.
    #[must_use]
    pub fn encode_mbps(&self) -> f64 {
        mb_per_sec(self.original_len, self.encode_secs)
    }

    /// Decode rate, decimal MB/s.
    #[must_use]
    pub fn decode_mbps(&self) -> f64 {
        mb_per_sec(self.original_len, self.decode_secs)
    }
}

/// What the frontier headings call [`crate::field::competitors`], as a
/// reader names it: the three every-level tools as prose a test holds to
/// the list, then [`picked_levels`]'s rows by their labels. The destructure
/// stops the build when that list's length changes, so the sentence moves
/// with it.
fn field_name() -> String {
    let [first, second, third, fourth, fifth] =
        picked_levels().map(|competitor| competitor.label());
    format!("every level of gzip, zstd and xz, {first}, {second}, {third}, {fourth} and {fifth}")
}

/// The field row the default level's rates are read against (issue #1921):
/// release 0.1 waits on the default encoding and decoding at a share of this
/// level's rate in the same report pass. A label [`crate::field::competitors`]
/// produces, so the row exists whenever the field was measured.
pub const SPEED_REFERENCE: &str = "xz -9e";

/// `mothergod`'s encode and decode MB/s, each over the [`SPEED_REFERENCE`]
/// row's in `field`, or `None` where `field` holds no such row or one with
/// a zero rate on either axis, which a row over no files is.
#[must_use]
pub fn speed_shares(mothergod: &Row, field: &[Row]) -> Option<(f64, f64)> {
    let reference = field.iter().find(|row| row.label == SPEED_REFERENCE)?;
    let (encode, decode) = (reference.encode_mbps(), reference.decode_mbps());
    // `mb_per_sec` reports a non-positive time as 0.0; a share of that has
    // no meaning, and an infinity would print as one.
    (encode > 0.0 && decode > 0.0).then(|| {
        (
            mothergod.encode_mbps() / encode,
            mothergod.decode_mbps() / decode,
        )
    })
}

/// How many times slower than the faster of its adjacent same-tool levels
/// a field row's encode rate may read before [`rows_to_retime`] names it.
///
/// Encode work grows with level, so a real cliff sits between adjacent
/// levels: over every Canterbury and Silesia report in git history, rows
/// read down to 0.31 of their faster neighbour (`zstd -13` on Silesia) and
/// 0.43 (`xz -9e` against `xz -9`), while the stalled rows read 0.07 to
/// 0.23. A real cliff named here costs one more timing and stands.
pub const ENCODE_STALL_FACTOR: f64 = 2.0;

/// [`ENCODE_STALL_FACTOR`]'s twin for decode MB/s: tighter, because an LZ
/// decoder's work hardly depends on the encoder's level. Over the same
/// history, unstalled rows read at least 0.70 of their faster neighbour and
/// stalled ones at most 0.54 (`xz -4` in the report of issue #2069).
pub const DECODE_STALL_FACTOR: f64 = 1.5;

/// Indices of the rows of `field`, each beside the tool that produced it,
/// that a pass times again: a row whose encode rate times
/// [`ENCODE_STALL_FACTOR`] or decode rate times [`DECODE_STALL_FACTOR`]
/// reads under the faster of its adjacent rows of the same tool (issue
/// #2069), and a row with no same-tool neighbour at all (issue #2295).
///
/// `field` lists each tool's levels in ascending order, as
/// [`crate::field::competitors`] does: adjacency is position. The faster
/// neighbour, not the slower, is the yardstick, because a stall only ever
/// subtracts rate, so the faster of two is the one less likely stalled; two
/// stalled neighbours of one row (`xz -5` and `xz -6` in that report) then
/// do not hide each other. A row with no same-tool neighbour has no
/// yardstick, so no reading of it can be cleared and it is always named:
/// another tool's rate says nothing about a stall.
#[must_use]
pub fn rows_to_retime(field: &[(Tool, Row)]) -> Vec<usize> {
    let neighbours = move |i: usize| {
        let tool = field[i].0;
        [i.checked_sub(1), i.checked_add(1)]
            .into_iter()
            .flatten()
            .filter_map(move |j| field.get(j))
            .filter(move |(neighbour, _)| *neighbour == tool)
            .map(|(_, row)| row)
    };
    let faster_neighbour =
        |i: usize, rate: fn(&Row) -> f64| neighbours(i).map(rate).fold(0.0, f64::max);
    (0..field.len())
        .filter(|&i| {
            let row = &field[i].1;
            neighbours(i).next().is_none()
                || row.encode_mbps() * ENCODE_STALL_FACTOR < faster_neighbour(i, Row::encode_mbps)
                || row.decode_mbps() * DECODE_STALL_FACTOR < faster_neighbour(i, Row::decode_mbps)
        })
        .collect()
}

/// The competitor levels beside mothergod on the ratio/encode-speed plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neighbours<'a> {
    /// The fastest-encoding level that compresses at least as well, or
    /// `None` where no competitor does: mothergod leads on ratio.
    pub as_good: Option<&'a Row>,
    /// The best-compressing level that encodes at least as fast, or `None`
    /// where no competitor does: mothergod is the fastest.
    pub as_fast: Option<&'a Row>,
}

/// `kib` KiB as MiB.
#[allow(
    clippy::cast_precision_loss,
    reason = "a resident set stays far below 2^53 KiB"
)]
fn mib(kib: u64) -> f64 {
    kib as f64 / 1024.0
}

/// The two competitor rows nearest `mothergod` in `field`.
///
/// Ties resolve to the row better on the other axis, so equal speed picks
/// the smaller output and equal ratio the faster encode; a remaining tie
/// keeps the first in `field`'s order. A row over no bytes has no ratio
/// and is never a neighbour.
#[must_use]
pub fn neighbours<'a>(mothergod: &Row, field: &'a [Row]) -> Neighbours<'a> {
    let (bpb, rate) = (mothergod.bpb(), mothergod.encode_mbps());
    let measured = || field.iter().filter(|row| row.original_len > 0);
    // `max_by` keeps the last of equal elements and `min_by` the first, so
    // `as_good` walks `field` backwards to keep the first as well.
    let as_good = measured()
        .rev()
        .filter(|row| row.bpb() <= bpb)
        .max_by(|a, b| {
            a.encode_mbps()
                .total_cmp(&b.encode_mbps())
                .then_with(|| b.bpb().total_cmp(&a.bpb()))
        });
    let as_fast = measured()
        .filter(|row| row.encode_mbps() >= rate)
        .min_by(|a, b| {
            a.bpb()
                .total_cmp(&b.bpb())
                .then_with(|| b.encode_mbps().total_cmp(&a.encode_mbps()))
        });
    Neighbours { as_good, as_fast }
}

/// `mothergod`, its `others` and `field` as one markdown table,
/// best-compressing first, every mothergod row in bold, followed by one
/// line per neighbour.
///
/// `mothergod` is the default level and carries the bare lines `/status`
/// reads, `fastest level at least as good: <level>`. Each of `others`, the
/// other levels a user may pick, carries its own pair, `... as <its label>:
/// <level>`, so a level no competitor row sits beside is still placed.
/// Two last lines carry [`speed_shares`] of the default alone, `encode rate
/// as a share of xz -9e's: <share>` and its decode twin, `none` where no
/// share exists, as the neighbour lines print a missing neighbour.
#[must_use]
pub fn format_table(mothergod: &Row, others: &[Row], field: &[Row]) -> String {
    let mut out = table(std::iter::once(mothergod).chain(others), field);
    neighbour_lines(&mut out, mothergod, "", field);
    for row in others {
        neighbour_lines(&mut out, row, &format!(" as {}", row.label), field);
    }

    let shares = speed_shares(mothergod, field);
    for (axis, share) in [
        ("encode", shares.map(|(encode, _)| encode)),
        ("decode", shares.map(|(_, decode)| decode)),
    ] {
        let share = share.map_or_else(|| "none".to_string(), |share| format!("{share:.3}"));
        writeln!(
            out,
            "\n{axis} rate as a share of {SPEED_REFERENCE}'s: {share}"
        )
        .expect("writing to a String never fails");
    }
    out
}

/// `level` and `field` as one markdown table, `level` in bold, followed by
/// `level`'s pair of neighbour lines, `... as <its label>: <level>`: the
/// table of a level measured apart from the default (issue #1926). No
/// bare neighbour line and no share line, which belong to the default
/// alone, so a reader of the first frontier section never meets a second.
#[must_use]
pub fn format_level_table(level: &Row, field: &[Row]) -> String {
    let mut out = table(std::iter::once(level), field);
    neighbour_lines(&mut out, level, &format!(" as {}", level.label), field);
    out
}

/// The markdown table of `mothergod`'s rows, in bold, and `field`'s,
/// best-compressing first.
fn table<'a>(mothergod: impl Iterator<Item = &'a Row>, field: &'a [Row]) -> String {
    let mut rows: Vec<(&Row, bool)> = field.iter().map(|r| (r, false)).collect();
    rows.extend(mothergod.map(|r| (r, true)));
    // A stable sort: a tie keeps `field`'s order and puts mothergod last.
    rows.sort_by(|(a, _), (b, _)| a.bpb().total_cmp(&b.bpb()));

    let mut out = String::from(
        "| level | b/B | encode MB/s | decode MB/s | peak MiB |\n|---|---|---|---|---|\n",
    );
    for (row, is_mothergod) in rows {
        let peak = row
            .peak_rss_kib
            .map_or_else(|| "-".to_string(), |kib| format!("{:.1}", mib(kib)));
        let cells = [
            escape_markdown_cell(&row.label),
            format!("{:.6}", row.bpb()),
            format!("{:.3}", row.encode_mbps()),
            format!("{:.3}", row.decode_mbps()),
            peak,
        ]
        .map(|cell| {
            if is_mothergod {
                format!("**{cell}**")
            } else {
                cell
            }
        });
        writeln!(out, "| {} |", cells.join(" | ")).expect("writing to a String never fails");
    }
    out
}

/// Appends `row`'s two neighbour lines in `field` to `out`, `of` following
/// the line's subject: empty for the default's bare lines.
fn neighbour_lines(out: &mut String, row: &Row, of: &str, field: &[Row]) {
    let Neighbours { as_good, as_fast } = neighbours(row, field);
    for (what, neighbour) in [
        ("fastest level at least as good", as_good),
        ("best level at least as fast", as_fast),
    ] {
        let named = neighbour.map_or("none", |r| r.label.as_str());
        writeln!(out, "\n{what}{of}: {named}").expect("writing to a String never fails");
    }
}

/// [`format_table`] under a heading and the conditions that make its rates
/// rates, for appending to a finals report.
///
/// Starts with a blank line, so it follows `finals::format_report`'s last
/// row directly.
#[must_use]
pub fn format_section(mothergod: &Row, others: &[Row], field: &[Row]) -> String {
    let field_name = field_name();
    format!(
        "\n## Frontier: {field_name} beside mothergod\n\n\
         Each row sums this corpus's files. Every process ran one at a time, \
         on the machine named above, from a file on stdin: encode and decode \
         MB/s are total bytes over total wall-clock seconds, and peak MiB is \
         the largest resident set of any one process (`/usr/bin/time -f %M`). \
         The speed axis of the neighbour lines is encode MB/s (issue \
         #1340). A row reading more than {ENCODE_STALL_FACTOR}x slower to \
         encode or {DECODE_STALL_FACTOR}x slower to decode than the faster \
         adjacent level of its tool, or the one level of its tool, was \
         timed again, and keeps each process's quicker time (issues #2069, \
         #2295). \
         `mothergod` is the default level, `-3`, which sums the files as \
         the table above timed them, each the quickest of \
         {DEFAULT_PASSES} passes (issue #2329); the other bold rows \
         are the other levels, each with its own neighbour lines (issue \
         #1708), and the level timed apart has its own section below \
         (issues #1824, #1926). The last two lines are the default level's encode and \
         decode MB/s over {SPEED_REFERENCE}'s in this run (issue #1921).\n\n{}",
        format_table(mothergod, others, field)
    )
}

/// Where a level measured apart from the default was timed, for
/// [`format_level_section`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Machine<'a> {
    /// The process that timed the default timed this level too.
    NamedAbove,
    /// Another runner of the same run, described as
    /// `reference::machine_info` describes one.
    Own(&'a str),
}

/// [`format_level_table`] under its own heading, with the machine its rows
/// were timed on, for appending after [`format_section`] (issue #1926).
///
/// `field` is the competitor matrix timed on that `machine`: a rate
/// compares only with rates from the same machine, so the section repeats
/// the matrix rather than placing `level` in the default's table, where a
/// row from another runner would read as a same-machine neighbour.
/// Starts with a blank line, as [`format_section`] does.
#[must_use]
pub fn format_level_section(level: &Row, field: &[Row], machine: Machine<'_>) -> String {
    let timed = match machine {
        Machine::NamedAbove => "on the machine named above".to_string(),
        Machine::Own(description) => format!(
            "on another runner of the same pass, so its rates compare with \
             this section's rows only: {description}"
        ),
    };
    let field_name = field_name();
    format!(
        "\n## Frontier of {label}: {field_name} beside it\n\n\
         Each row sums this corpus's files and was timed as the section above \
         describes, {timed}. `{label}` is timed apart from the default level \
         because it is the pass's longest row, and the default's share lines \
         never wait on it (issue #1926).\n\n{}",
        format_level_table(level, field),
        label = level.label,
    )
}

#[cfg(test)]
mod tests {
    use super::{
        Machine, Neighbours, Row, SPEED_REFERENCE, field_name, format_level_section,
        format_level_table, format_section, format_table, neighbours, rows_to_retime, speed_shares,
    };
    use crate::field::{FieldPoint, Tool};
    use crate::finals::FileMeasurement;

    fn point(
        compressed_len: usize,
        encode_secs: f64,
        decode_secs: f64,
        rss: (u64, u64),
    ) -> FieldPoint {
        FieldPoint {
            compressed_len,
            encode_secs,
            decode_secs,
            encode_peak_rss_kib: rss.0,
            decode_peak_rss_kib: rss.1,
        }
    }

    /// `label` over one 1,000,000-byte file at `compressed` bytes and
    /// `encode_secs`: bits per byte is `compressed * 8 / 1e6`, MB/s is
    /// `1 / encode_secs`.
    fn row(label: &str, compressed: usize, encode_secs: f64) -> Row {
        Row::aggregate(
            label,
            &[(1_000_000, point(compressed, encode_secs, 0.5, (1024, 512)))],
        )
    }

    #[test]
    fn aggregate_weights_by_bytes_and_takes_the_peak_not_the_sum() {
        let files = [
            (1_000_000, point(400_000, 1.0, 0.5, (2048, 1024))),
            (3_000_000, point(900_000, 3.0, 1.5, (4096, 8192))),
        ];
        let r = Row::aggregate("zstd -3", &files);
        assert_eq!((r.original_len, r.compressed_len), (4_000_000, 1_300_000));
        // 1.3e6 * 8 / 4e6, not the mean of 3.2 and 2.4.
        assert!((r.bpb() - 2.6).abs() < 1e-12, "{}", r.bpb());
        assert!((r.encode_mbps() - 1.0).abs() < 1e-12);
        assert!((r.decode_mbps() - 2.0).abs() < 1e-12);
        assert_eq!(r.peak_rss_kib, Some(8192));
    }

    #[test]
    fn aggregate_of_no_files_is_an_empty_row() {
        let r = Row::aggregate("none", &[]);
        assert_eq!(
            (r.original_len, r.compressed_len, r.peak_rss_kib),
            (0, 0, None)
        );
    }

    /// `tool` at `level` over one 1,000,000-byte file, encoding at
    /// `encode_mbps` and decoding at `decode_mbps`.
    fn rated(tool: Tool, level: &str, encode_mbps: f64, decode_mbps: f64) -> (Tool, Row) {
        let label = format!("{} -{level}", tool.command());
        let p = point(500_000, 1.0 / encode_mbps, 1.0 / decode_mbps, (1024, 512));
        (tool, Row::aggregate(&label, &[(1_000_000, p)]))
    }

    #[test]
    fn rows_slower_than_their_faster_neighbour_are_named_on_either_axis() {
        // The rows of issue #2069's Canterbury report, its default-level
        // frontier as #2068 published it: gzip -3 encode and xz -4 to -6
        // decode read stalled; gzip -2, -4 and xz -3, -7 have one stalled
        // neighbour and a clean reading of their own. xz -4 is named on
        // encode too, at 0.39 of xz -3: a real cliff (the report's other
        // runner reads 0.38), the one re-time ENCODE_STALL_FACTOR accepts.
        let field = [
            rated(Tool::Gzip, "2", 73.702, 115.060),
            rated(Tool::Gzip, "3", 4.962, 7.557),
            rated(Tool::Gzip, "4", 62.020, 116.998),
            rated(Tool::Xz, "3", 12.583, 65.610),
            rated(Tool::Xz, "4", 4.898, 35.077),
            rated(Tool::Xz, "5", 2.737, 5.063),
            rated(Tool::Xz, "6", 3.568, 18.996),
            rated(Tool::Xz, "7", 3.944, 54.728),
        ];
        assert_eq!(rows_to_retime(&field), [1, 4, 5, 6]);
    }

    #[test]
    fn a_real_cliff_a_tool_boundary_and_an_exact_factor_name_no_row() {
        let field = [
            // Encode exactly ENCODE_STALL_FACTOR slower: at the line, not past it.
            rated(Tool::Gzip, "8", 4.0, 64.0),
            rated(Tool::Gzip, "9", 2.0, 64.0),
            // A different tool is never a neighbour, however much faster.
            rated(Tool::Zstd, "1", 400.0, 1000.0),
            rated(Tool::Zstd, "2", 300.0, 1000.0),
            // A real encode cliff inside the factor, decode inside its own.
            rated(Tool::Xz, "3", 9.0, 64.0),
            rated(Tool::Xz, "4", 5.0, 48.0),
        ];
        assert_eq!(rows_to_retime(&field), [] as [usize; 0]);
    }

    #[test]
    fn a_row_with_no_same_tool_neighbour_is_always_named() {
        // The one-level rows sit between other tools' levels and read far
        // faster than them: neither the rate nor another tool's row clears
        // them, and they clear no neighbour of their own.
        let field = [
            rated(Tool::Gzip, "8", 50.0, 100.0),
            rated(Tool::Gzip, "9", 50.0, 100.0),
            rated(Tool::Bzip2, "9", 1000.0, 1000.0),
            rated(Tool::Xz, "0", 0.5, 1.0),
            rated(Tool::Xz, "1", 0.5, 1.0),
            rated(Tool::Brotli, "11", 1000.0, 1000.0),
        ];
        assert_eq!(rows_to_retime(&field), [2, 5]);
    }

    #[test]
    fn neighbours_are_the_fastest_as_good_and_the_best_as_fast() {
        // mothergod: 2.0 b/B at 0.04 MB/s.
        let mg = row("mothergod", 250_000, 25.0);
        let field = [
            row("xz -9e", 240_000, 30.0),   // better, slower
            row("zstd -19", 250_000, 5.0),  // equal ratio, 0.2 MB/s
            row("zstd -22", 245_000, 20.0), // better, 0.05 MB/s: faster, the best of those
            row("gzip -9", 330_000, 0.5),   // worse, 2 MB/s
            row("xz -0", 300_000, 25.0),    // worse, equal speed
        ];
        let n = neighbours(&mg, &field);
        assert_eq!(n.as_good.map(|r| r.label.as_str()), Some("zstd -19"));
        assert_eq!(n.as_fast.map(|r| r.label.as_str()), Some("zstd -22"));
    }

    #[test]
    fn a_leader_on_an_axis_has_no_neighbour_on_it() {
        let slow_best = row("mothergod", 200_000, 25.0);
        let field = [row("xz -9e", 240_000, 10.0), row("gzip -9", 330_000, 0.5)];
        assert_eq!(
            neighbours(&slow_best, &field),
            Neighbours {
                as_good: None,
                as_fast: Some(&field[0])
            }
        );
        let fast_worst = row("mothergod", 400_000, 0.1);
        let n = neighbours(&fast_worst, &field);
        assert_eq!(
            (n.as_good.map(|r| r.label.as_str()), n.as_fast),
            (Some("gzip -9"), None)
        );
    }

    #[test]
    fn ties_resolve_to_the_row_better_on_the_other_axis() {
        let mg = row("mothergod", 250_000, 25.0);
        // Both as good and equally fast: the smaller output wins as_fast,
        // the faster encode wins as_good.
        let field = [
            row("a", 250_000, 25.0),
            row("b", 240_000, 25.0),
            row("c", 250_000, 20.0),
        ];
        let n = neighbours(&mg, &field);
        assert_eq!(n.as_good.map(|r| r.label.as_str()), Some("c"));
        assert_eq!(n.as_fast.map(|r| r.label.as_str()), Some("b"));
    }

    #[test]
    fn a_full_tie_keeps_the_first_row_on_both_neighbours() {
        let mg = row("mothergod", 250_000, 25.0);
        let field = [row("first", 250_000, 25.0), row("second", 250_000, 25.0)];
        let n = neighbours(&mg, &field);
        assert_eq!(n.as_good.map(|r| r.label.as_str()), Some("first"));
        assert_eq!(n.as_fast.map(|r| r.label.as_str()), Some("first"));
    }

    #[test]
    fn a_row_over_no_bytes_is_never_a_neighbour() {
        let mg = row("mothergod", 250_000, 25.0);
        let field = [Row::aggregate("empty", &[])];
        assert_eq!(
            neighbours(&mg, &field),
            Neighbours {
                as_good: None,
                as_fast: None
            }
        );
    }

    #[test]
    fn table_lists_best_first_bolds_mothergod_and_names_the_neighbours() {
        let mg = Row::aggregate(
            "mothergod",
            &[(1_000_000, point(250_000, 25.0, 1.0, (0, 0)))],
        );
        let mg = Row {
            peak_rss_kib: None,
            ..mg
        };
        let field = [row("gzip -9", 330_000, 0.5), row("xz -9e", 240_000, 10.0)];
        assert_eq!(
            format_table(&mg, &[], &field),
            "\
| level | b/B | encode MB/s | decode MB/s | peak MiB |
|---|---|---|---|---|
| xz -9e | 1.920000 | 0.100 | 2.000 | 1.0 |
| **mothergod** | **2.000000** | **0.040** | **1.000** | **-** |
| gzip -9 | 2.640000 | 2.000 | 2.000 | 1.0 |

fastest level at least as good: xz -9e

best level at least as fast: xz -9e

encode rate as a share of xz -9e's: 0.400

decode rate as a share of xz -9e's: 0.500
"
        );
    }

    #[test]
    fn a_faster_level_is_a_bold_row_with_its_own_neighbour_lines() {
        let mg = row("mothergod", 250_000, 25.0);
        // 2.4 b/B at 0.5 MB/s.
        let fast = row("mothergod -2", 300_000, 2.0);
        let field = [row("zstd -3", 310_000, 1.0), row("xz -9e", 240_000, 30.0)];
        assert_eq!(
            format_table(&mg, &[fast], &field),
            "\
| level | b/B | encode MB/s | decode MB/s | peak MiB |
|---|---|---|---|---|
| xz -9e | 1.920000 | 0.033 | 2.000 | 1.0 |
| **mothergod** | **2.000000** | **0.040** | **2.000** | **1.0** |
| **mothergod -2** | **2.400000** | **0.500** | **2.000** | **1.0** |
| zstd -3 | 2.480000 | 1.000 | 2.000 | 1.0 |

fastest level at least as good: xz -9e

best level at least as fast: zstd -3

fastest level at least as good as mothergod -2: xz -9e

best level at least as fast as mothergod -2: zstd -3

encode rate as a share of xz -9e's: 1.200

decode rate as a share of xz -9e's: 1.000
"
        );
    }

    #[test]
    fn a_level_apart_has_its_own_table_with_no_bare_or_share_line() {
        let four = row("mothergod -4", 200_000, 50.0);
        let field = [row("xz -9e", 240_000, 10.0), row("gzip -9", 330_000, 0.5)];
        assert_eq!(
            format_level_table(&four, &field),
            "\
| level | b/B | encode MB/s | decode MB/s | peak MiB |
|---|---|---|---|---|
| **mothergod -4** | **1.600000** | **0.020** | **2.000** | **1.0** |
| xz -9e | 1.920000 | 0.100 | 2.000 | 1.0 |
| gzip -9 | 2.640000 | 2.000 | 2.000 | 1.0 |

fastest level at least as good as mothergod -4: none

best level at least as fast as mothergod -4: xz -9e
"
        );
    }

    #[test]
    fn a_level_section_names_where_it_was_timed() {
        let four = row("mothergod -4", 200_000, 50.0);
        let field = [row("xz -9e", 240_000, 10.0)];
        let above = format_level_section(&four, &field, Machine::NamedAbove);
        let own = format_level_section(&four, &field, Machine::Own("EPYC, 4 logical core(s)"));
        for section in [&above, &own] {
            assert!(
                section.starts_with("\n## Frontier of mothergod -4: "),
                "{section}"
            );
            assert!(
                section.ends_with(&format_level_table(&four, &field)),
                "{section}"
            );
        }
        assert!(
            above.contains("describes, on the machine named above. "),
            "{above}"
        );
        assert!(
            own.contains("rows only: EPYC, 4 logical core(s). "),
            "{own}"
        );
    }

    #[test]
    fn shares_are_the_default_rates_over_the_reference_rates() {
        // mothergod: 0.04 MB/s encode, 2.0 decode; xz -9e: 0.1 and 0.5.
        let mg = row("mothergod", 250_000, 25.0);
        let xz = Row::aggregate("xz -9e", &[(1_000_000, point(240_000, 10.0, 2.0, (0, 0)))]);
        let (encode, decode) =
            speed_shares(&mg, &[row("zstd -19", 250_000, 1.0), xz]).expect("xz -9e is measured");
        assert!((encode - 0.4).abs() < 1e-12, "{encode}");
        assert!((decode - 4.0).abs() < 1e-12, "{decode}");
    }

    #[test]
    fn no_reference_row_or_a_zero_rate_prints_none() {
        let mg = row("mothergod", 250_000, 25.0);
        let unmeasured = Row::aggregate("xz -9e", &[]);
        let untimed = |encode_secs, decode_secs| {
            Row::aggregate(
                "xz -9e",
                &[(1_000_000, point(240_000, encode_secs, decode_secs, (0, 0)))],
            )
        };
        for field in [
            vec![row("xz -9", 240_000, 10.0)],
            vec![unmeasured],
            vec![untimed(0.0, 2.0)],
            vec![untimed(10.0, 0.0)],
        ] {
            assert_eq!(speed_shares(&mg, &field), None, "{field:?}");
            assert!(
                format_table(&mg, &[], &field).ends_with(
                    "\nencode rate as a share of xz -9e's: none\n\
                     \ndecode rate as a share of xz -9e's: none\n"
                ),
                "{field:?}"
            );
        }
    }

    #[test]
    fn the_heading_names_every_tool_of_the_field() {
        let name = field_name();
        assert_eq!(
            name,
            "every level of gzip, zstd and xz, bzip2 -9, brotli -q 11, bzip3 -b 16, \
             kanzi -l 8 -j 4 and kanzi -l 9 -j 4"
        );
        for competitor in crate::field::competitors() {
            let tool = competitor.tool.command();
            assert!(name.contains(tool), "{name:?} omits {tool}");
        }
    }

    #[test]
    fn the_reference_is_a_level_the_field_measures() {
        assert!(
            crate::field::competitors()
                .iter()
                .any(|c| c.label() == SPEED_REFERENCE),
            "{SPEED_REFERENCE} names no competitor, so every report would print none"
        );
    }

    #[test]
    fn mothergod_row_sums_the_files_and_takes_the_peak_not_the_sum() {
        let m = |original_len, mothergod_len, secs, peak_rss_kib| FileMeasurement {
            name: String::new(),
            original_len,
            mothergod_len,
            gzip_len: 0,
            zstd_len: 0,
            xz_len: 0,
            encode_secs: secs,
            decode_secs: secs / 2.0,
            peak_rss_kib,
        };
        let r = Row::mothergod(&[
            m(1_000_000, 400_000, 1.0, 2048),
            m(3_000_000, 900_000, 3.0, 4096),
        ]);
        assert_eq!(r.label, "mothergod");
        assert_eq!((r.original_len, r.compressed_len), (4_000_000, 1_300_000));
        assert!((r.encode_mbps() - 1.0).abs() < 1e-12);
        assert!((r.decode_mbps() - 2.0).abs() < 1e-12);
        assert_eq!(r.peak_rss_kib, Some(4096));
    }

    #[test]
    fn section_is_a_heading_and_the_table_after_a_blank_line() {
        let mg = row("mothergod", 250_000, 25.0);
        let field = [row("xz -9e", 240_000, 10.0)];
        let section = format_section(&mg, &[], &field);
        assert!(section.starts_with("\n## Frontier: "), "{section}");
        assert!(
            section.ends_with(&format_table(&mg, &[], &field)),
            "{section}"
        );
    }
}
