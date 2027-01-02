//! Guard: `README.md`, `site/index.html` and `CHANGELOG.md` restate
//! `FORMAT_VERSION`, the
//! decode promise `docs/format/SPEC.md` makes about it, the published
//! aggregate bits/byte numbers, the published aggregate
//! encode/decode MB/s and `xz -9e`'s beside them, the benchmark CPU model, the per-file win count and the files named behind it, each encoder level's Silesia cost, the
//! measurement date, the
//! reference compressor
//! versions, the pre-alpha/no-release state of the project, the platforms
//! the weekly suite runs on, and the CLI
//! recipe a reader is told to type and the line its first run prints, instead of
//! deriving any of them, so a codec change, a report regeneration, a
//! release or a
//! renamed subcommand can leave any of them stale with nothing catching it
//! (issue #431: twice in seven days, PR #243 and again the day this test
//! was added; issue #469: the report regenerated under an unchanged ratio
//! left only the restated date stale, and nothing compared it; the CPU
//! model had the same gap until this guard: the CI runner rotated between
//! 2026-09-27 and 2026-10-03 and `site/index.html` kept quoting the old
//! one; the per-file win count had the same gap too, unguarded since the
//! sentence was written). Compares
//! every restated claim against its single source of truth:
//! `FORMAT_VERSION` against `src/lib.rs`'s own constant, the aggregate
//! figures, date and tool versions against the matching generated
//! `docs/benchmarks/*.md` report, the release state against
//! `CHANGELOG.md`'s own headings, the platforms against
//! `docs/TESTING.md`'s lane table, the recipe against the binary's own
//! usage output, and fails naming the file, the claimed value, and the
//! true value.
//!
//! A figure copied verbatim from a generated report is a located figure: its
//! locator returns the byte span it occupies in the surface, and
//! `check_figures` compares what sits there with the report's value. With
//! `MOTHERGOD_BLESS_CLAIMS=1` it rewrites the span to the report's value
//! instead of failing (issue #1486), so a benchmark publish moves the digits
//! in one command and this file stays the one parser of those sentences. The
//! words around a figure (a verdict, a win count, "more than twice as fast") are
//! derived claims and fail as before: a floor that breaks is a sentence to
//! rewrite, not a number to stamp.

// Not under Miri: prose-vs-source string comparison, no codec code runs
// here for Miri to observe, so the lane spends its budget elsewhere
// (issue #456).
// Not on Android: every claim here is read from README.md, site/index.html,
// docs/benchmarks/*.md or the built `mothergod` binary, none of which
// `.github/scripts/android-runner` pushes to the device (it pushes only the
// test executable plus tests/adversarial/ and tests/golden/), so every read
// and the binary spawn are a guaranteed failure unrelated to whether the
// claims are true (issue #518).
#![cfg(not(any(miri, target_os = "android")))]

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::ops::Range;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

/// Every file a test here reads, lists or runs the binary on: a path, or a
/// directory prefix ending in `/`. `ci.yml`'s `changes` job runs `test` on
/// a PR only for a changed path its `rust` filter names, so a claim about
/// a file that filter misses passes every PR and fails on main's next
/// push, where every job runs (issue #1009; `LICENSE` arrived that way in
/// PR #1215). `input` holds this file to the list, and
/// `.github/scripts/ci-filter.test.mjs` holds the filter to it, so a new
/// input fails `claims` until it is listed and `worker` until the filter
/// names it, both in the PR that adds it.
const INPUTS: &[&str] = &[
    "README.md",
    "CHANGELOG.md",
    "CLAUDE.md",
    "LICENSE",
    "bench/corpus.toml",
    "research/progress.jsonl",
    "docs/TESTING.md",
    "docs/benchmarks/",
    "fuzz/fuzz_targets/",
    "site/",
];

/// `relative`, after checking it is a listed input: a file `INPUTS` names,
/// a listed directory, or a path under one.
fn input(relative: &str) -> &str {
    let listed = INPUTS.iter().any(|entry| {
        if entry.ends_with('/') {
            relative.starts_with(entry)
        } else {
            relative == *entry
        }
    });
    assert!(
        listed,
        "{relative} is not in INPUTS: list it there and in ci.yml's `rust` filter, or a PR editing it skips `test`"
    );
    relative
}

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(input(relative));
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {relative}: {error}"))
}

/// Serializes `check_figures`: tests run on threads and two of them rewrite
/// `README.md` or `site/index.html`, so each read, locate, compare, splice
/// and write happens whole under this lock, on a fresh read of the file. A
/// failing check panics holding it, so a poisoned lock is still a lock.
static SURFACES: Mutex<()> = Mutex::new(());

/// Whether a stale figure is rewritten to its source's value instead of
/// failing the test.
fn blessing() -> bool {
    std::env::var_os("MOTHERGOD_BLESS_CLAIMS").is_some_and(|value| value == "1")
}

/// Compares each figure `locate` finds in `file` with `truth`, in order.
/// A stale figure fails naming the file, `name(index)`, the claimed text and
/// the `source` that says otherwise; under `MOTHERGOD_BLESS_CLAIMS=1` it is
/// rewritten in place instead. Truth is the exact text the surface carries,
/// so a figure the reader sees as "1.37" where the report says "1.370" is
/// stale too.
fn check_figures(
    file: &str,
    source: &str,
    locate: impl Fn(&str) -> Vec<Range<usize>>,
    truth: &[String],
    name: impl Fn(usize) -> String,
) {
    check_figures_within(file, source, |text| 0..text.len(), locate, truth, name);
}

/// `check_figures` that rewrites only figures inside `scope(text)`: a figure
/// outside it, such as one in a released `CHANGELOG.md` section, is history
/// and fails even under bless, because blessing it would rewrite the record.
fn check_figures_within(
    file: &str,
    source: &str,
    scope: impl Fn(&str) -> Range<usize>,
    locate: impl Fn(&str) -> Vec<Range<usize>>,
    truth: &[String],
    name: impl Fn(usize) -> String,
) {
    let _held = SURFACES.lock().unwrap_or_else(PoisonError::into_inner);
    let mut text = read(file);
    let spans = locate(&text);
    assert_eq!(
        spans.len(),
        truth.len(),
        "{file}: found {} figures where {source} has {}",
        spans.len(),
        truth.len()
    );

    let scope = scope(&text);
    let mut stale = Vec::new();
    let mut failures = Vec::new();
    for (index, (span, truth)) in spans.iter().zip(truth).enumerate() {
        let claim = &text[span.clone()];
        if claim == truth {
            continue;
        }
        if blessing() && scope.start <= span.start && span.end <= scope.end {
            stale.push((span.clone(), truth));
        } else {
            failures.push(format!(
                "{file}'s {} is {claim}, {source} says {truth}",
                name(index)
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    if stale.is_empty() {
        return;
    }

    // Back to front, so a longer or shorter replacement cannot move a span
    // still to be spliced.
    stale.sort_by_key(|(span, _)| std::cmp::Reverse(span.start));
    for (span, truth) in stale {
        text.replace_range(span, truth);
    }
    // Rename, not truncate-and-write: a test reading the file without the
    // lock must see the old file or the new one, never half of one.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(file);
    let staging = path.with_extension("blessing");
    std::fs::write(&staging, text)
        .and_then(|()| std::fs::rename(&staging, &path))
        .unwrap_or_else(|error| panic!("cannot bless {file}: {error}"));
}

/// The one value every `(source, value)` pair agrees on. A figure two
/// reports both carry (the CPU model, the date, a tool version) has no single
/// truth to stamp when they differ, so that fails even under bless.
fn agreed(what: &str, from: &[(String, String)]) -> String {
    let (first_source, first) = &from[0];
    for (source, value) in &from[1..] {
        assert_eq!(
            value, first,
            "{what} is {first} in {first_source} and {value} in {source}"
        );
    }
    first.clone()
}

/// The first run of ASCII digits after `marker`, skipping intervening
/// whitespace: a line wrap can sit between a closing tag and its number.
fn digits_after(text: &str, marker: &str) -> u8 {
    number_and_tail_after(text, marker).0
}

/// `digits_after`'s number, plus the prose that follows it with leading
/// whitespace trimmed. A claim of the shape "version 2 or later" states its
/// floor in the number and whether it is open-ended in the tail, and only
/// the pair says whether the claim still covers the current version.
fn number_and_tail_after<'a>(text: &'a str, marker: &str) -> (u8, &'a str) {
    let after = text.find(marker).map_or_else(
        || panic!("{marker:?} not found"),
        |index| text[index + marker.len()..].trim_start(),
    );
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    let number = digits
        .parse()
        .unwrap_or_else(|_| panic!("no number follows {marker:?}"));
    (number, after[digits.len()..].trim_start())
}

/// Byte ranges of the numbers found between a `>` and the following `<`
/// within `region` of `text`, in encounter order: picks HTML tag *content*
/// (`<td class="ours">1.374</td>` -> `1.374`) while skipping tag attributes
/// and non-numeric content (`Canterbury`).
fn html_number_spans(text: &str, region: Range<usize>) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut at = region.start;
    while let Some(tag_end) = text[at..region.end].find('>') {
        let start = at + tag_end + 1;
        let len = text[start..region.end]
            .find('<')
            .unwrap_or(region.end - start);
        let content = &text[start..start + len];
        let number = content.trim();
        if number.parse::<f64>().is_ok() {
            let from = start + content.len() - content.trim_start().len();
            spans.push(from..from + number.len());
        }
        at = start + len;
    }
    spans
}

/// Byte ranges of the numbers in the cells of the markdown table row at
/// `line` of `text`, `**bold**` or plain, in column order; a non-numeric cell
/// (a label, an empty edge cell) is skipped.
fn markdown_number_spans(text: &str, line: Range<usize>) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut cell_start = line.start;
    for cell in text[line].split('|') {
        let number = cell.trim().trim_matches('*').trim();
        if number.parse::<f64>().is_ok() {
            // The cell holds only whitespace and asterisks before its number.
            let from = cell_start + cell.find(number).expect("the number is in its cell");
            spans.push(from..from + number.len());
        }
        cell_start += cell.len() + 1;
    }
    spans
}

/// Numbers in a markdown table row's cells, read through the same locator
/// the surfaces' figures use.
fn markdown_numbers(row: &str) -> Vec<f64> {
    markdown_number_spans(row, 0..row.len())
        .into_iter()
        .map(|span| row[span].parse().expect("a located number parses"))
        .collect()
}

/// Byte ranges of the decimal numbers anywhere in `region` of free-flowing
/// prose, in encounter order: `"(1.374 bits/byte vs 1.470 and 1.403)"` ->
/// the three. Unlike `markdown_number_spans`, there is no cell delimiter to
/// split on, so this scans character by character instead.
fn prose_number_spans(text: &str, region: Range<usize>) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let bytes = text.as_bytes();
    let mut index = region.start;
    while index < region.end {
        if bytes[index].is_ascii_digit() {
            let start = index;
            while index < region.end && (bytes[index].is_ascii_digit() || bytes[index] == b'.') {
                index += 1;
            }
            if text[start..index].parse::<f64>().is_ok() {
                spans.push(start..index);
            }
        } else {
            index += 1;
        }
    }
    spans
}

/// The first line of `text` containing `needle`, newline excluded.
fn line_range(text: &str, needle: &str) -> Range<usize> {
    let at = text
        .find(needle)
        .unwrap_or_else(|| panic!("no line contains {needle:?}"));
    let start = text[..at].rfind('\n').map_or(0, |newline| newline + 1);
    let end = text[at..]
        .find('\n')
        .map_or(text.len(), |newline| at + newline);
    start..end
}

fn line_containing<'a>(text: &'a str, needle: &str) -> &'a str {
    &text[line_range(text, needle)]
}

#[test]
fn format_version_is_current_everywhere_it_is_restated() {
    let true_version = mothergod::FORMAT_VERSION;

    let readme_claim = digits_after(&read("README.md"), "`FORMAT_VERSION`");
    assert_eq!(
        readme_claim, true_version,
        "README.md claims FORMAT_VERSION {readme_claim}, src/lib.rs's FORMAT_VERSION is {true_version}"
    );

    let site_claim = digits_after(
        &normalize_whitespace(&read("site/index.html")),
        "container format (version",
    );
    assert_eq!(
        site_claim, true_version,
        "site/index.html claims container format version {site_claim}, src/lib.rs's FORMAT_VERSION is {true_version}"
    );

    // The release notes state the version twice: the format a release
    // writes, and the floor below which nothing decodes. The decoder reads
    // exactly one version, so both are the current one.
    let changelog = read("CHANGELOG.md");
    for marker in [
        "Bitstream format at `FORMAT_VERSION`",
        "Format versions below",
    ] {
        let changelog_claim = digits_after(&changelog, marker);
        assert_eq!(
            changelog_claim, true_version,
            "CHANGELOG.md's {marker:?} claims {changelog_claim}, src/lib.rs's FORMAT_VERSION is {true_version}"
        );
    }
}

#[test]
fn format_promise_claims_agree_with_the_changelog() {
    // docs/format/SPEC.md's status paragraph owns the format promise
    // (ADR-0050): until 1.0 a version can be retired, and from the first
    // version a 1.0 build writes none ever is. README.md and
    // site/index.html restate it in plain words, and the restatement has
    // one stale mode, the pre-1.0 framing outliving 1.0. Same shape as
    // `release_state_claims_agree_with_the_changelog`: CHANGELOG.md is the
    // source for whether 1.0 has shipped, and before it ships the marker
    // has to match live prose, so a rewording cannot leave this guarding a
    // phrase nobody writes.
    const SURFACES: [&str; 2] = ["README.md", "site/index.html"];
    const PRE_1_0: &str = "until 1.0";

    let released_1_0 = changelog_released_versions().into_iter().find(|version| {
        version
            .split('.')
            .next()
            .and_then(|major| major.parse::<u32>().ok())
            .is_some_and(|major| major >= 1)
    });
    for file in SURFACES {
        let quotes = quotes_containing(file, PRE_1_0);
        if let Some(version) = &released_1_0 {
            assert!(
                quotes.is_empty(),
                "CHANGELOG.md records release {version}, so {file} may no longer frame the format promise as pre-1.0: {quotes:?}"
            );
        } else {
            assert!(
                !quotes.is_empty(),
                "{file} no longer says {PRE_1_0:?}; before 1.0 it states the format promise in ADR-0050's pre-1.0 form, or this guard watches a phrase nobody writes"
            );
        }
    }
}

/// Every version `CHANGELOG.md` records as released: the bracket content of
/// each `## [...]` heading that is not `Unreleased`. Keep a Changelog's
/// release step renames that one heading, so this file carries the release
/// in the commit that cuts it, earlier than a tag reaches a shallow
/// checkout and earlier than a generated field can be regenerated.
fn changelog_released_versions() -> Vec<String> {
    read("CHANGELOG.md")
        .lines()
        .filter_map(|line| {
            let heading = line.strip_prefix("## [")?;
            let version = heading.split_once(']')?.0;
            (version != "Unreleased").then(|| version.to_owned())
        })
        .collect()
}

/// Every occurrence of `marker` in `file`, quoted with the words around it,
/// matched case-insensitively against whitespace-normalized text so a claim
/// wrapped across source lines still matches. A window rather than the
/// enclosing sentence, because these surfaces include HTML: markup carries
/// few sentence boundaries, so a sentence-scoped quote of `site/index.html`
/// runs to hundreds of characters of tags and reads as noise. Lowercasing is
/// ASCII-only, which leaves every byte offset into `text` valid.
fn quotes_containing(file: &str, marker: &str) -> Vec<String> {
    /// Characters of surrounding prose to quote on each side.
    const CONTEXT: usize = 40;

    let text = normalize_whitespace(&read(file));
    let haystack = text.to_ascii_lowercase();
    let mut quotes = Vec::new();
    let mut from = 0;
    while let Some(offset) = haystack[from..].find(marker) {
        let at = from + offset;
        let start = text[..at]
            .char_indices()
            .rev()
            .take(CONTEXT)
            .last()
            .map_or(at, |(index, _)| index);
        let end = text[at..]
            .char_indices()
            .nth(marker.len() + CONTEXT)
            .map_or(text.len(), |(index, _)| at + index);
        quotes.push(text[start..end].to_owned());
        from = at + marker.len();
    }
    quotes
}

#[test]
fn release_state_claims_agree_with_the_changelog() {
    // Five sentences on `/` and two in README.md tell the reader that
    // mothergod is pre-alpha and that no release exists, including the
    // `description`/`og:description` copy that is all an unfurled link
    // shows. `status-data.py` derives the same fact as `phase`, but it
    // renders only on `/status.html`, which no measured pageload has ever
    // landed on (marketing/JOURNAL.md, 2026-08-31, 09-12, 09-19). So the
    // copies that matter are hand-typed, and cutting 0.1.0 touches none of
    // the files they live in (issue #703). `/` is JavaScript-free by
    // decision (issue #431), so the mechanism is a guard on the copies
    // rather than a fetch of the generated field.
    //
    // Residual gap, named rather than hidden: this watches a fixed
    // vocabulary of denials, so a sixth sentence that denies the release in
    // other words goes unguarded. That is why the pre-release branch below
    // asserts each marker still matches live prose. A marker matching
    // nothing is dead machinery guarding nobody, and it would pass forever.
    const SURFACES: [&str; 4] = [
        "README.md",
        "site/index.html",
        "site/status.html",
        "site/agents.html",
    ];
    // Both fall with the first release: a project with a published version
    // has a release, and does not call itself pre-alpha on its landing page.
    const DENIALS: [&str; 2] = ["no release", "pre-alpha"];

    let released = changelog_released_versions();
    for marker in DENIALS {
        let found: Vec<(&str, Vec<String>)> = SURFACES
            .iter()
            .map(|file| (*file, quotes_containing(file, marker)))
            .filter(|(_, quotes)| !quotes.is_empty())
            .collect();

        if let Some(version) = released.first() {
            assert!(
                found.is_empty(),
                "CHANGELOG.md records release {version}, so {marker:?} is false wherever it is still written: {found:?}"
            );
        } else {
            assert!(
                !found.is_empty(),
                "no surface says {marker:?} anymore, so this guard watches a phrase nobody writes; re-anchor it on the words the surfaces use now"
            );
        }
    }
}

/// The aggregate row's mothergod/gzip -9/zstd -19/xz -9e bits/byte, read
/// from the generated report that is the single source of truth for them.
fn aggregate_from_report(report_file: &str) -> [f64; 4] {
    let text = read(&format!("docs/benchmarks/{report_file}"));
    let row = line_containing(&text, "**aggregate");
    let numbers = markdown_numbers(row);
    // Column order: bytes, mothergod, gzip -9, zstd -19, xz -9e, regret,
    // encode MB/s, decode MB/s (docs/benchmarks/{canterbury,silesia}.md's
    // own header row) -- skip the byte count, keep the four ratios.
    [numbers[1], numbers[2], numbers[3], numbers[4]]
}

/// The first four numbers of README's table row for `corpus`: mothergod,
/// gzip -9, zstd -19, xz -9e, in the report's column order.
fn aggregate_spans_in_readme(text: &str, corpus: &str) -> Vec<Range<usize>> {
    let row = line_range(text, &format!("| {corpus} |"));
    markdown_number_spans(text, row)
        .into_iter()
        .take(4)
        .collect()
}

/// The first four numbers of the site's Measured-table row for `corpus`, in
/// the same order.
fn aggregate_spans_in_site(text: &str, corpus: &str) -> Vec<Range<usize>> {
    let marker = format!("<th scope=\"row\">{corpus}</th>");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("{marker:?} not found in site/index.html"));
    let end = text[start..]
        .find("</tr>")
        .map_or(text.len(), |at| start + at);
    html_number_spans(text, start..end)
        .into_iter()
        .take(4)
        .collect()
}

/// A report figure as the surfaces print it: three decimals (issue #431:
/// "1.374", not "1.373741"). The throughput columns already carry three.
fn three_decimals(value: f64) -> String {
    format!("{value:.3}")
}

#[test]
fn aggregate_ratios_match_their_generated_reports() {
    let corpora = [("Canterbury", "canterbury.md"), ("Silesia", "silesia.md")];
    let columns = ["mothergod", "gzip -9", "zstd -19", "xz -9e"];

    for (corpus, report_file) in corpora {
        let truth = aggregate_from_report(report_file).map(three_decimals);
        let source = format!("docs/benchmarks/{report_file}");
        let name = |index: usize| format!("{corpus} {} bits/byte", columns[index]);

        check_figures(
            "README.md",
            &source,
            |text| aggregate_spans_in_readme(text, corpus),
            &truth,
            name,
        );
        check_figures(
            "site/index.html",
            &source,
            |text| aggregate_spans_in_site(text, corpus),
            &truth,
            name,
        );
    }
}

/// The `[Unreleased]` section of `CHANGELOG.md`: its heading to the next
/// release heading. A figure in a released section is history.
fn changelog_unreleased(text: &str) -> Range<usize> {
    let start = text
        .find("## [Unreleased]")
        .expect("CHANGELOG.md has an [Unreleased] section");
    let end = text[start..]
        .find("\n## [")
        .map_or(text.len(), |at| start + at);
    start..end
}

/// `CHANGELOG.md`'s ratio highlight names only three of the four columns the
/// other surfaces carry, in this order: `[mothergod, zstd -19, xz -9e]`. It
/// never names gzip, so it maps onto `aggregate_from_report`'s four-wide
/// array by skipping index 1.
fn aggregate_spans_in_changelog(text: &str, corpus: &str) -> Vec<Range<usize>> {
    let marker = format!("{corpus} (");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("{marker:?} not found in CHANGELOG.md"))
        + marker.len();
    let end = text[start..]
        .find(')')
        .unwrap_or_else(|| panic!("unterminated {corpus} parenthetical in CHANGELOG.md"))
        + start;
    prose_number_spans(text, start..end)
        .into_iter()
        .take(3)
        .collect()
}

#[test]
fn changelog_ratio_claim_matches_its_generated_reports() {
    let corpora = [("Canterbury", "canterbury.md"), ("Silesia", "silesia.md")];
    let columns = ["mothergod", "zstd -19", "xz -9e"];
    let report_indices = [0, 2, 3];

    for (corpus, report_file) in corpora {
        let report = aggregate_from_report(report_file);
        let truth = report_indices.map(|index| three_decimals(report[index]));

        check_figures_within(
            "CHANGELOG.md",
            &format!("docs/benchmarks/{report_file}"),
            changelog_unreleased,
            |text| aggregate_spans_in_changelog(text, corpus),
            &truth,
            |index| format!("{corpus} {} bits/byte", columns[index]),
        );
    }
}

/// Plain (non-decimal) integers anywhere in free-flowing prose, in
/// encounter order: `"wins 6 of 11 on Canterbury"` -> `[6, 11]`. Separate
/// from `prose_number_spans` because a win count has no fractional part, and
/// parsing straight to `usize` avoids a float-to-int cast on a count.
fn prose_integers(text: &str) -> Vec<usize> {
    let mut values = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_digit() {
            let start = index;
            while index < bytes.len() && bytes[index].is_ascii_digit() {
                index += 1;
            }
            if let Ok(value) = text[start..index].parse::<usize>() {
                values.push(value);
            }
        } else {
            index += 1;
        }
    }
    values
}

/// Each data row's regret column (mothergod's bits/byte minus the stronger
/// of zstd/xz, `docs/benchmarks/{canterbury,silesia}.md`'s own header),
/// read off the single source of truth rather than recomputed from the
/// four compressor columns, so this guard and the report agree on what
/// "stronger" means by construction. Excludes the `**aggregate` row, which
/// a per-file win count never counts. Paired with the file's name, the
/// row's first backticked cell.
fn per_file_regrets(report_file: &str) -> Vec<(String, f64)> {
    let text = read(&format!("docs/benchmarks/{report_file}"));
    text.lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| {
            let name = line.split('`').nth(1).unwrap_or_default().to_owned();
            (name, markdown_numbers(line)[5])
        })
        .collect()
}

/// How many files mothergod wins (negative regret) out of how many total.
fn win_count_from_report(report_file: &str) -> (usize, usize) {
    let regrets = per_file_regrets(report_file);
    let wins = regrets.iter().filter(|(_, regret)| *regret < 0.0).count();
    (wins, regrets.len())
}

/// The "wins `<N>` of `<M>` on Canterbury and `<N>` of `<M>` on Silesia"
/// sentence's four numbers, in that order.
fn win_claim(text: &str) -> [(usize, usize); 2] {
    let marker = "wins ";
    let start = text
        .find(marker)
        .unwrap_or_else(|| panic!("{marker:?} not found"))
        + marker.len();
    let rest = &text[start..];
    let end = rest.find('.').unwrap_or(rest.len());
    let numbers = prose_integers(&rest[..end]);
    assert_eq!(
        numbers.len(),
        4,
        "expected 4 numbers (wins, total, wins, total) in the win-count sentence, found {numbers:?}"
    );
    [(numbers[0], numbers[1]), (numbers[2], numbers[3])]
}

#[test]
fn win_count_claims_match_their_generated_reports() {
    let corpora = [("Canterbury", "canterbury.md"), ("Silesia", "silesia.md")];
    let surfaces = [
        ("README.md", read("README.md")),
        ("site/index.html", read("site/index.html")),
    ];

    for (surface_name, text) in &surfaces {
        let claims = win_claim(text);
        for (index, (corpus, report_file)) in corpora.iter().enumerate() {
            let truth = win_count_from_report(report_file);
            assert_eq!(
                claims[index], truth,
                "{surface_name}'s {corpus} per-file win claim is {} of {}, docs/benchmarks/{report_file} says {} of {}",
                claims[index].0, claims[index].1, truth.0, truth.1
            );
        }
    }
}

/// The code-quoted file names in the sentence of `text` that opens with
/// `marker`, sorted; `quote` is the opening and closing delimiter pair,
/// backticks in Markdown, `<code>` tags in HTML. Whitespace is collapsed
/// first so a sentence wrapped across source lines still matches; the
/// sentence ends at a period followed by a space, never at the period
/// inside `fields.c`. An empty list panics: the loss check sizes its
/// ranking by this list's length, so zero names would compare an empty
/// claim to an empty truth.
fn files_named_after(text: &str, marker: &str, (open, close): (&str, &str)) -> Vec<String> {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let start = flat
        .find(marker)
        .unwrap_or_else(|| panic!("{marker:?} not found"));
    let rest = &flat[start..];
    let mut sentence = &rest[..rest.find(". ").unwrap_or(rest.len())];
    let mut names = Vec::new();
    while let Some(at) = sentence.find(open) {
        let quoted = &sentence[at + open.len()..];
        let end = quoted
            .find(close)
            .unwrap_or_else(|| panic!("unclosed {open:?} after {marker:?}"));
        names.push(quoted[..end].to_owned());
        sentence = &quoted[end + close.len()..];
    }
    assert!(
        !names.is_empty(),
        "the sentence opening {marker:?} names no code-quoted file, so the claim checks nothing"
    );
    names.sort();
    names
}

#[test]
fn named_wins_and_widest_losses_match_their_generated_reports() {
    // README and the site name the files behind the win count, and the
    // files mothergod loses on by the widest margin, so a reader can ask
    // "will it win on my data" (issues #1515, #1566). Every regret across
    // both reports is the truth: the named wins are exactly the files with
    // negative regret, and the named losses are exactly as many files as
    // are named, taken from the top of the regret ranking.
    let mut regrets = per_file_regrets("canterbury.md");
    regrets.extend(per_file_regrets("silesia.md"));
    let mut true_wins: Vec<String> = regrets
        .iter()
        .filter(|(_, regret)| *regret < 0.0)
        .map(|(name, _)| name.clone())
        .collect();
    true_wins.sort();
    regrets.sort_by(|a, b| b.1.total_cmp(&a.1));

    let surfaces = [
        ("README.md", ("`", "`")),
        ("site/index.html", ("<code>", "</code>")),
    ];
    for (surface, quote) in surfaces {
        let text = read(surface);
        let claimed_wins = files_named_after(&text, "The wins are ", quote);
        assert_eq!(
            claimed_wins, true_wins,
            "{surface} names {claimed_wins:?} as its per-file wins, docs/benchmarks/ says {true_wins:?}"
        );

        let claimed_losses = files_named_after(&text, "The widest losses are ", quote);
        let mut true_losses: Vec<String> = regrets
            .iter()
            .take(claimed_losses.len())
            .map(|(name, _)| name.clone())
            .collect();
        true_losses.sort();
        assert_eq!(
            claimed_losses, true_losses,
            "{surface} names {claimed_losses:?} as its widest losses, docs/benchmarks/ ranks {true_losses:?} widest"
        );
    }
}

/// The verdict strip's per-corpus judgment word ("Wins"/"Loses") and its
/// caption text, in strip order. Scoped between the `class="verdict"`
/// container and its closing `</div>` so a same-named span elsewhere on
/// the page cannot match.
fn verdict_items(page: &str) -> Vec<(String, String)> {
    let container_start = page
        .find("class=\"verdict\"")
        .unwrap_or_else(|| panic!("no .verdict container in site/index.html"));
    let container_end = page[container_start..]
        .find("<p class=\"verdict-link\"")
        .map_or(page.len(), |offset| container_start + offset);
    let container = &page[container_start..container_end];

    let mut items = Vec::new();
    let mut rest = container;
    while let Some(item_start) = rest.find("class=\"verdict-item\"") {
        let item = &rest[item_start..];
        let item_end = item
            .find("</div>")
            .unwrap_or_else(|| panic!("unterminated verdict-item div"));
        let item = &item[..item_end];

        let figure = {
            let marker = "verdict-figure";
            let marker_start = item
                .find(marker)
                .unwrap_or_else(|| panic!("verdict-item has no verdict-figure span"));
            let tag_end = item[marker_start..]
                .find('>')
                .unwrap_or_else(|| panic!("unterminated verdict-figure span"))
                + marker_start;
            let text_end = item[tag_end..]
                .find('<')
                .unwrap_or_else(|| panic!("unterminated verdict-figure span"))
                + tag_end;
            item[tag_end + 1..text_end].trim().to_string()
        };
        let caption = {
            let marker = "verdict-caption";
            let marker_start = item
                .find(marker)
                .unwrap_or_else(|| panic!("verdict-item has no verdict-caption span"));
            let tag_end = item[marker_start..]
                .find('>')
                .unwrap_or_else(|| panic!("unterminated verdict-caption span"))
                + marker_start;
            let text_end = item[tag_end..]
                .find("</span>")
                .unwrap_or_else(|| panic!("unterminated verdict-caption span"))
                + tag_end;
            item[tag_end + 1..text_end].to_string()
        };
        items.push((figure, caption));
        rest = &rest[item_start + item_end..];
    }
    items
}

/// What the verdict strip must say of the aggregate in `report_file`: the
/// judgment word, "Wins" or "Loses" against both reference compressors or
/// "Splits" between them, and the caption fragments a split must carry so
/// the reader learns which reference it beats and which it trails.
fn verdict_truth(report_file: &str) -> (&'static str, &'static [&'static str]) {
    let [mothergod, _gzip, zstd, xz] = aggregate_from_report(report_file);
    let order = |reference: f64| {
        mothergod.partial_cmp(&reference).unwrap_or_else(|| {
            panic!("docs/benchmarks/{report_file}'s aggregate holds a NaN ratio")
        })
    };
    match (order(zstd), order(xz)) {
        (Ordering::Less, Ordering::Less) => ("Wins", &[]),
        (Ordering::Greater, Ordering::Greater) => ("Loses", &[]),
        (Ordering::Less, Ordering::Greater) => (
            "Splits",
            &["beats <code>zstd -19</code>", "trails <code>xz -9e</code>"],
        ),
        (Ordering::Greater, Ordering::Less) => (
            "Splits",
            &["beats <code>xz -9e</code>", "trails <code>zstd -19</code>"],
        ),
        _ => panic!(
            "docs/benchmarks/{report_file}'s aggregate ties a reference compressor; no \
             verdict word represents a tie honestly"
        ),
    }
}

#[test]
fn verdict_strip_words_match_their_aggregate_comparisons() {
    // The header's verdict strip restates a qualitative claim the Measured
    // section's numbers already prove (issue #604 item 1), but as a second,
    // separate location: nothing but this test ties its "Wins"/"Loses"/
    // "Splits" words to the comparison they name, so a regenerated report that flips
    // one could leave the header stale (site/index.html itself calls
    // closing Silesia the head of the roadmap, i.e. the exact word this
    // strip hardcodes for Silesia today is a live target).
    let site = read("site/index.html");
    let items = verdict_items(&site);

    for (corpus, report_file) in [("Canterbury", "canterbury.md"), ("Silesia", "silesia.md")] {
        let (truth, fragments) = verdict_truth(report_file);
        let (word, caption) = items
            .iter()
            .find(|(_, caption)| caption.starts_with(corpus))
            .unwrap_or_else(|| {
                panic!("no verdict-item caption in site/index.html mentions {corpus}")
            });
        assert_eq!(
            word, truth,
            "site/index.html's verdict strip says {corpus} {word:?}, but docs/benchmarks/{report_file} says mothergod {truth} it"
        );
        let caption = normalize_whitespace(caption);
        for fragment in fragments {
            assert!(
                caption.contains(fragment),
                "site/index.html's {corpus} verdict caption {caption:?} lacks {fragment:?}, which docs/benchmarks/{report_file}'s aggregate makes true"
            );
        }
    }
}

/// The aggregate row's encode and decode MB/s, from the generated report.
fn throughput_from_report(report_file: &str) -> [f64; 2] {
    let text = read(&format!("docs/benchmarks/{report_file}"));
    let row = line_containing(&text, "**aggregate");
    let numbers = markdown_numbers(row);
    // Same column order as `aggregate_from_report`: bytes, mothergod,
    // gzip -9, zstd -19, xz -9e, regret, encode MB/s, decode MB/s.
    [numbers[6], numbers[7]]
}

/// Byte ranges of the first two numbers immediately followed by `MB/s`,
/// scanning from `marker` onward. README states a corpus name once and then
/// gives its two rates in encode-then-decode order in prose ("encoded
/// Canterbury at 0.133 MB/s and decoded it at 4.422 MB/s"), so the corpus
/// name is the only anchor this needs and the prose stays free to reword
/// around it.
fn throughput_spans_after(text: &str, marker: &str) -> Vec<Range<usize>> {
    let mut cursor = text
        .find(marker)
        .unwrap_or_else(|| panic!("{marker:?} not found"))
        + marker.len();
    (0..2)
        .map(|_| {
            let unit = cursor
                + text[cursor..]
                    .find("MB/s")
                    .unwrap_or_else(|| panic!("no MB/s rate after {marker:?}"));
            let end = text[..unit].trim_end().len();
            let digits = text[cursor..end]
                .bytes()
                .rev()
                .take_while(|byte| byte.is_ascii_digit() || *byte == b'.')
                .count();
            cursor = unit + "MB/s".len();
            end - digits..end
        })
        .collect()
}

/// The Speed table's encode and decode MB/s cells for `corpus`, scoped to
/// `id="speed"` so it cannot match the Measured table's own
/// `<th scope="row">{corpus}</th>` row (issue #604 item 2: the Speed section
/// states its rates in a table, not prose, so this reads cells the way
/// `aggregate_spans_in_site` does).
fn throughput_spans_in_site(text: &str, corpus: &str) -> Vec<Range<usize>> {
    let table = text
        .find("id=\"speed\"")
        .unwrap_or_else(|| panic!("no #speed table in site/index.html"));
    let marker = format!("<th scope=\"row\">{corpus}</th>");
    let start = table
        + text[table..]
            .find(&marker)
            .unwrap_or_else(|| panic!("{marker:?} not found in the #speed table"));
    let end = text[start..]
        .find("</tr>")
        .map_or(text.len(), |at| start + at);
    html_number_spans(text, start..end)
        .into_iter()
        .take(2)
        .collect()
}

#[test]
fn published_throughput_matches_its_generated_reports() {
    let corpora = [("Canterbury", "canterbury.md"), ("Silesia", "silesia.md")];

    for (corpus, report_file) in corpora {
        let truth = throughput_from_report(report_file).map(three_decimals);
        let source = format!("docs/benchmarks/{report_file}");
        let name = |index: usize| format!("{corpus} {} MB/s", ["encode", "decode"][index]);
        let marker = format!("encoded {corpus} at");

        check_figures(
            "README.md",
            &source,
            |text| throughput_spans_after(text, &marker),
            &truth,
            name,
        );
        check_figures(
            "site/index.html",
            &source,
            |text| throughput_spans_in_site(text, corpus),
            &truth,
            name,
        );
    }
}

/// The frontier row's encode and decode MB/s for `level`, from the
/// generated report's every-level table.
fn frontier_throughput(report_file: &str, level: &str) -> [f64; 2] {
    let numbers = frontier_numbers(report_file, &format!("| {level} |"));
    [numbers[1], numbers[2]]
}

/// The frontier row containing `needle`: b/B, encode MB/s, decode MB/s,
/// peak MiB. mothergod's rows are bold, so their needle is `**mothergod -1**`.
fn frontier_numbers(report_file: &str, needle: &str) -> Vec<f64> {
    let text = read(&format!("docs/benchmarks/{report_file}"));
    markdown_numbers(line_containing(&text, needle))
}

/// Byte ranges of the prose numbers in `region` whose next word, past
/// whitespace, starts with one of `units`: `"-2 writes 2.205 bits/byte"`
/// yields the ratio and not the level's digit.
fn unit_number_spans(text: &str, region: Range<usize>, units: &[&str]) -> Vec<Range<usize>> {
    prose_number_spans(text, region)
        .into_iter()
        .filter(|span| {
            let after = text[span.end..].trim_start();
            units.iter().any(|unit| after.starts_with(unit))
        })
        .collect()
}

/// `marker` to the first `"MB/s."` after it: one sentence of README's or the
/// site's "Try it".
fn sentence_after(text: &str, marker: &str) -> Range<usize> {
    let start = text
        .find(marker)
        .unwrap_or_else(|| panic!("{marker:?} not found"));
    let end = text[start..]
        .find("MB/s.")
        .unwrap_or_else(|| panic!("no \"MB/s.\" after {marker:?}"))
        + start;
    start..end + "MB/s".len()
}

/// README, site and the changelog's lead quote what each encoder level
/// costs on Silesia, from the generated report's frontier rows (issue
/// #1702). The changelog's first per-level figures came from a scratch run
/// on another CPU whose `-3` predated a codec gain, and nothing compared
/// them, so they understated both the size cost and the speedup. README and site carry the
/// rows' own figures, `-2`, `-1`, then the default; the changelog derives
/// each faster level's extra size in percent and its encode speedup,
/// rounded to the "about Nx" it prints. "`zstd -6` still writes smaller
/// files than `-1`, and faster" is a derived claim: it holds while the
/// report names that level as the fastest at least as good as `-1` and its
/// encode rate beats `-1`'s.
#[test]
fn per_level_figures_match_their_generated_report() {
    let source = "docs/benchmarks/silesia.md";
    let two = frontier_numbers("silesia.md", "**mothergod -2**");
    let one = frontier_numbers("silesia.md", "**mothergod -1**");
    let three = frontier_numbers("silesia.md", "**mothergod**");
    let rows = [("-2", &two), ("-1", &one), ("-3", &three)];

    let truth: Vec<String> = rows
        .iter()
        .flat_map(|(_, row)| [three_decimals(row[0]), three_decimals(row[1])])
        .collect();
    let name = |index: usize| {
        let what = ["bits/byte", "encode MB/s"][index % 2];
        format!("Silesia {} {what}", rows[index / 2].0)
    };
    let units = ["bits/byte", "MB/s"];
    check_figures(
        "README.md",
        source,
        |text| {
            unit_number_spans(
                text,
                sentence_after(text, "On Silesia, `-2` writes"),
                &units,
            )
        },
        &truth,
        name,
    );
    check_figures(
        "site/index.html",
        source,
        |text| {
            let region = sentence_after(text, "Silesia, <code>-2</code> writes");
            unit_number_spans(text, region, &units)
        },
        &truth,
        name,
    );

    let trade = |row: &[f64]| {
        [
            format!("{:.1}", (row[0] / three[0] - 1.0) * 100.0),
            format!("{:.0}", row[1] / three[1]),
        ]
    };
    let truth: Vec<String> = [trade(&two), trade(&one)].concat();
    check_figures_within(
        "CHANGELOG.md",
        source,
        changelog_unreleased,
        |text| {
            let start = text
                .find("Faster when asked:")
                .expect("the levels highlight");
            let end = text[start..]
                .find("\n- ")
                .map_or(text.len(), |at| start + at);
            unit_number_spans(text, start..end, &["%", "x "])
        },
        &truth,
        |index| {
            let what = ["extra size %", "encode speedup"][index % 2];
            format!("Silesia {} {what} over -3", ["-2", "-1"][index / 2])
        },
    );

    let report = read(source);
    let rival = line_containing(&report, "fastest level at least as good as mothergod -1: ")
        .rsplit(": ")
        .next()
        .expect("the line names a level");
    assert_eq!(
        rival, "zstd -6",
        "README.md and site/index.html say zstd -6 beats -1 on size and speed, {source} names {rival} the fastest level at least as good"
    );
    let rival_encode = frontier_throughput("silesia.md", rival)[0];
    assert!(
        rival_encode > one[1],
        "README.md and site/index.html say zstd -6 encodes Silesia faster than -1, {source} says {rival_encode} MB/s against {}",
        one[1]
    );
}

/// README and site say `-1` and `-2` shorten the encode and "lengthen the
/// decode", quoting the three Silesia decode rates; the site's levels section
/// says all three other levels decompress slower than `-3`, and the
/// changelog's lead says it of `-1` and `-2` (issue #2418). Those two
/// sentences name Silesia and Canterbury, so the order must hold on both, and
/// they must keep naming them: on other input it can reverse, because `-3`
/// may pick the method `-1` and `-2` write. `-4` is timed on another runner
/// than the rest, so it compares through each section's own `xz -9e` row. When
/// a codec change moves the order, the sentences are what has to change. The
/// changelog is searched whole, because a release cut moves its lead out of
/// `[Unreleased]` unchanged.
#[test]
fn faster_levels_slower_decode_claim_matches_its_generated_reports() {
    let decode = |text: &str, row: &str| markdown_numbers(line_containing(text, row))[2];

    let source = "docs/benchmarks/silesia.md";
    let report = read(source);
    let levels = ["**mothergod -2**", "**mothergod -1**", "**mothergod**"];
    let truth = levels.map(|row| three_decimals(decode(&report, row)));
    for surface in ["README.md", "site/index.html"] {
        check_figures(
            surface,
            source,
            |text| unit_number_spans(text, sentence_after(text, "lengthen"), &["MB/s"]),
            &truth,
            |index| format!("Silesia {} decode MB/s", ["-2", "-1", "-3"][index]),
        );
    }

    let site = normalize_whitespace(&read("site/index.html"));
    assert!(
        site.contains(
            "On Silesia and Canterbury, all three decompress slower than <code>-3</code>."
        ),
        "site/index.html no longer says which level decompresses fastest, and on which corpora"
    );
    let changelog = normalize_whitespace(&read("CHANGELOG.md"));
    assert!(
        changelog.contains("On Silesia and Canterbury, both levels decompress slower than `-3`."),
        "CHANGELOG.md's levels highlight no longer names the decode price, and on which corpora"
    );

    for report_file in ["canterbury.md", "silesia.md"] {
        let report = read(&format!("docs/benchmarks/{report_file}"));
        let (main, extreme) = report
            .split_once("\n## Frontier of mothergod -4")
            .unwrap_or_else(|| panic!("docs/benchmarks/{report_file} has no -4 frontier section"));
        let share = |section: &str, row: &str| decode(section, row) / decode(section, "| xz -9e |");
        let three = share(main, "| **mothergod** |");
        for (level, theirs) in [
            ("-1", share(main, "| **mothergod -1** |")),
            ("-2", share(main, "| **mothergod -2** |")),
            ("-4", share(extreme, "| **mothergod -4** |")),
        ] {
            assert!(
                theirs < three,
                "README.md, site/index.html and CHANGELOG.md say {level} decompresses slower than -3, docs/benchmarks/{report_file} has it at {theirs:.3} of xz -9e's rate against -3's {three:.3}"
            );
        }
    }
}

/// README and site's `-4` sentence quotes its Silesia frontier row's ratio,
/// encode and decode rates, and `xz -9e`'s rates beside them, because
/// decode is the price a reader weighs `-4` by (issue #1880). The `xz -9e`
/// row is read from `-4`'s own section: that section is timed on another
/// runner than the first, so only its rows compare with `-4`'s (#1958).
#[test]
fn extreme_level_figures_match_their_generated_report() {
    let source = "docs/benchmarks/silesia.md";
    let report = read(source);
    let (_, section) = report
        .split_once("\n## Frontier of mothergod -4:")
        .expect("the report has a -4 frontier section");
    let units = ["bits/byte", "MB/s"];
    let four = markdown_numbers(line_containing(section, "**mothergod -4**"));
    let xz = markdown_numbers(line_containing(section, "| xz -9e |"));
    let truth: Vec<String> = [four[0], four[1], four[2], xz[1], xz[2]]
        .map(three_decimals)
        .to_vec();
    let name = |index: usize| {
        [
            "Silesia -4 bits/byte",
            "Silesia -4 encode MB/s",
            "Silesia -4 decode MB/s",
            "Silesia xz -9e encode MB/s beside -4",
            "Silesia xz -9e decode MB/s beside -4",
        ][index]
            .to_owned()
    };
    check_figures(
        "README.md",
        source,
        |text| {
            unit_number_spans(
                text,
                sentence_after(text, "On Silesia, `-4` writes"),
                &units,
            )
        },
        &truth,
        name,
    );
    check_figures(
        "site/index.html",
        source,
        |text| {
            let region = sentence_after(text, "Silesia, <code>-4</code> writes");
            unit_number_spans(text, region, &units)
        },
        &truth,
        name,
    );
}

/// The sentence after `-4`'s rates quotes its Silesia peak memory and
/// `xz -9e`'s from the same `-4` section, one decimal as the report prints:
/// the hero sells `-4`, so its memory price stands beside its speed price
/// rather than only the default level's. The memory card's "about a GiB at
/// `-4`" holds while the peak sits within a factor 1.5 of the size the card
/// names, read from the card itself (#2318).
#[test]
fn extreme_level_peak_memory_matches_its_generated_report() {
    let source = "docs/benchmarks/silesia.md";
    let report = read(source);
    let (_, section) = report
        .split_once("\n## Frontier of mothergod -4:")
        .expect("the report has a -4 frontier section");
    let four = markdown_numbers(line_containing(section, "**mothergod -4**"))[3];
    let xz = markdown_numbers(line_containing(section, "| xz -9e |"))[3];
    let truth = [four, xz].map(|mib| format!("{mib:.1}"));
    let name = |index: usize| {
        ["Silesia -4 peak MiB", "Silesia xz -9e peak MiB beside -4"][index].to_owned()
    };
    // Single tokens, because a formatter reflow can break a multi-word marker
    // across source lines. "peaks" must start a word: README's "speaks" sits
    // earlier and would widen the span to unrelated figures. The span ends at
    // the second "MiB" after it, `xz -9e`'s figure.
    let locate = |text: &str| {
        let start = text
            .match_indices("peaks")
            .map(|(at, _)| at)
            .find(|&at| text[..at].ends_with(char::is_whitespace))
            .expect("the -4 memory sentence");
        let end = text[start..]
            .match_indices("MiB")
            .nth(1)
            .map(|(at, unit)| start + at + unit.len())
            .expect("its second figure");
        unit_number_spans(text, start..end, &["MiB"])
    };
    check_figures("README.md", source, locate, &truth, name);
    check_figures("site/index.html", source, locate, &truth, name);
    let (phrase, card) = memory_card_extreme_level_mib(&read("site/index.html"));
    assert!(
        (card / 1.5..=card * 1.5).contains(&four),
        "site/index.html's memory card says about {phrase} at -4, {source} says {four} MiB"
    );
}

/// The size the site's memory card gives `-4`, as the phrase between
/// "about" and "at `-4`" and its value in MiB: "a GiB" is 1024, "2 GiB"
/// 2048, "700 MiB" 700. Scoped to the card after its `Memory` tag, because
/// "at `-4`" recurs across the page. Panics when the card or the phrase is
/// gone, so a deleted claim fails rather than passing unread.
fn memory_card_extreme_level_mib(page: &str) -> (String, f64) {
    let page = normalize_whitespace(page);
    let (_, card) = page
        .split_once(r#"<span class="tag">Memory</span>"#)
        .expect("site/index.html has a Memory card");
    let card = &card[..card.find("</p>").expect("the Memory card's paragraph ends")];
    let (before, _) = card
        .split_once(" at <code>-4</code>")
        .unwrap_or_else(|| panic!("the Memory card names no size at -4: {card:?}"));
    let phrase = before
        .rsplit_once("about ")
        .unwrap_or_else(|| panic!("the Memory card's -4 size opens with no \"about\": {card:?}"))
        .1;
    let (count, unit) = phrase
        .split_once(' ')
        .unwrap_or_else(|| panic!("{phrase:?} is not a count and a unit"));
    let count = if count == "a" {
        1.0
    } else {
        count
            .parse::<f64>()
            .unwrap_or_else(|_| panic!("{phrase:?} counts with neither \"a\" nor a number"))
    };
    let mib = match unit {
        "GiB" => 1024.0,
        "MiB" => 1.0,
        _ => panic!("{phrase:?} sizes in neither GiB nor MiB"),
    };
    (phrase.to_owned(), count * mib)
}

/// README and site say `-4` "writes both corpora smaller than any level of
/// `gzip`, `zstd` or `xz` in the same run". Each report's frontier table
/// holds every level of the three, and its neighbour line names the fastest
/// one at least as good as `-4`; the claim holds while both lines read
/// `none`, because a level that ties or beats `-4` would be named there.
#[test]
fn extreme_level_smallest_claim_matches_its_generated_reports() {
    for report_file in ["canterbury.md", "silesia.md"] {
        let report = read(&format!("docs/benchmarks/{report_file}"));
        let rival = line_containing(&report, "fastest level at least as good as mothergod -4: ")
            .rsplit(": ")
            .next()
            .expect("the line names a level");
        assert_eq!(
            rival, "none",
            "README.md and site/index.html say -4 writes every corpus smaller than any level of gzip, zstd or xz, docs/benchmarks/{report_file} names {rival} at least as good"
        );
    }
}

/// README and site send a reader who finds `-4` too slow to Kanzi: of the
/// other tools in the reports, `kanzi -l 9` is "closest to `-4` in size on
/// both corpora", with what it costs in size and gains in speed on each. The
/// figures are derived from `-4`'s own frontier section, whose rows share a
/// runner, and stamped. When another tool's row comes closer, or Kanzi stops
/// being larger or faster, the paragraph is what has to change.
#[test]
fn kanzi_beside_extreme_level_matches_its_generated_reports() {
    let mut truth = Vec::new();
    for report_file in ["silesia.md", "canterbury.md"] {
        let report = read(&format!("docs/benchmarks/{report_file}"));
        let (_, section) = report
            .split_once("\n## Frontier of mothergod -4:")
            .unwrap_or_else(|| panic!("docs/benchmarks/{report_file} has no -4 frontier section"));
        let four = markdown_numbers(line_containing(section, "| **mothergod -4** |"));
        let row = line_containing(section, "| kanzi -l 9 -j 4 |");
        // The label carries digits too, so the figures start past it.
        let figures = |row: &str| {
            let label_end = row[1..].find('|').expect("a row has a label cell") + 1;
            markdown_numbers(&row[label_end..])
        };
        let kanzi = figures(row);
        let closest = section
            .lines()
            .filter(|line| line.starts_with("| ") && !line.starts_with("| level"))
            .filter(|line| !line.contains("mothergod"))
            .map(|line| figures(line)[0])
            .reduce(f64::min)
            .expect("the section has other tools' rows");
        assert!(
            kanzi[0] <= closest && kanzi[0] > four[0],
            "README.md and site/index.html say kanzi -l 9 is the closest tool above -4 in size, docs/benchmarks/{report_file} has it at {} b/B, the smallest other row at {closest} and -4 at {}",
            kanzi[0],
            four[0]
        );
        assert!(
            kanzi[1] > 1.5 * four[1] && kanzi[2] > 1.5 * four[2],
            "README.md and site/index.html say kanzi -l 9 is the faster pick, docs/benchmarks/{report_file} has it at {} and {} MB/s against -4's {} and {}",
            kanzi[1],
            kanzi[2],
            four[1],
            four[2]
        );
        truth.push(format!("{:.1}", (kanzi[0] / four[0] - 1.0) * 100.0));
        truth.push(format!("{:.0}", kanzi[1] / four[1]));
        truth.push(format!("{:.0}", kanzi[2] / four[2]));
        if report_file == "silesia.md" {
            truth.push(format!("{:.1}", kanzi[3]));
        }
    }
    for (surface, paragraph_end) in [("README.md", "\n\n"), ("site/index.html", "</p>")] {
        check_figures(
            surface,
            "docs/benchmarks/{silesia,canterbury}.md",
            |text| {
                let start = text
                    .find("flanglet/kanzi-cpp")
                    .expect("the Kanzi paragraph links its repository");
                let end = text[start..]
                    .find(paragraph_end)
                    .map_or(text.len(), |at| start + at);
                unit_number_spans(text, start..end, &["%", "x", "MiB"])
            },
            &truth,
            |index| {
                [
                    "Silesia kanzi -l 9 extra size % over -4",
                    "Silesia kanzi -l 9 encode speedup over -4",
                    "Silesia kanzi -l 9 decode speedup over -4",
                    "Silesia kanzi -l 9 peak MiB",
                    "Canterbury kanzi -l 9 extra size % over -4",
                    "Canterbury kanzi -l 9 encode speedup over -4",
                    "Canterbury kanzi -l 9 decode speedup over -4",
                ][index]
                    .to_owned()
            },
        );
    }
}

/// README's and the site's first screens say when to pick another tool:
/// "every level of either reads both corpora back over a hundred times faster
/// than `-4` does", either being `xz` or `zstd` (issue #2368). `-4` is the
/// level those screens offer, and the only one the claim can hold for: since
/// static tables (#2401) `-3` reads Silesia back faster than every xz level.
/// Rates are compared inside `-4`'s own frontier section, because each
/// section is timed on its own runner. When a faster decoder fails this, the
/// advice on both surfaces is what has to change.
#[test]
fn use_xz_or_zstd_advice_matches_its_generated_reports() {
    for surface in ["README.md", "site/index.html"] {
        let text = normalize_whitespace(&read(surface));
        assert!(
            text.replace("<code>-4</code>", "`-4`").contains(
                "every level of either reads both corpora back over a hundred times faster than `-4` does"
            ),
            "{surface} no longer says when xz or zstd is the better pick"
        );
    }
    for report_file in ["canterbury.md", "silesia.md"] {
        let report = read(&format!("docs/benchmarks/{report_file}"));
        let (_, section) = report
            .split_once("\n## Frontier of mothergod -4")
            .unwrap_or_else(|| panic!("docs/benchmarks/{report_file} has no -4 frontier section"));
        let decode_rate = |row: &str| markdown_numbers(row)[2];
        let ours = decode_rate(line_containing(section, "| **mothergod -4** |"));
        for tool in ["| xz -", "| zstd -"] {
            let theirs = section
                .lines()
                .filter(|line| line.starts_with(tool))
                .map(decode_rate)
                .reduce(f64::min)
                .unwrap_or_else(|| panic!("no {tool:?} row in {report_file}"));
            assert!(
                theirs > 100.0 * ours,
                "README.md and site/index.html say every level of xz and zstd reads back over a hundred times faster than -4, docs/benchmarks/{report_file} has one at {theirs} MB/s against -4's {ours} MB/s"
            );
        }
    }
}

/// The homepage hero's bar chart and its two "N% smaller than `xz -9e`"
/// figures restate the reports, and nothing derived them until the page
/// became a product page (issue #2212). The bars are one preset per tool, in
/// the chart's order: `-4`, `xz -9e`, `zstd -22`, `gzip -9`; the caption says
/// so, because `xz -9e` is not xz's smallest level on Canterbury. Each bar's
/// `width` is its figure over 2.6 bits per byte, times the 360 unit track.
/// `-4`'s row is read from its own frontier section, which is
/// timed on another runner but sizes identically. The percentage is how
/// much smaller `-4` writes than `xz -9e`, rounded to a whole percent.
#[test]
fn hero_chart_and_headline_figures_match_their_generated_reports() {
    let page = read("site/index.html");
    let mut percents = Vec::new();
    for (corpus, report_file) in [("Silesia", "silesia.md"), ("Canterbury", "canterbury.md")] {
        let source = format!("docs/benchmarks/{report_file}");
        let report = read(&source);
        let (_, section) = report
            .split_once("\n## Frontier of mothergod -4:")
            .expect("the report has a -4 frontier section");
        let four = markdown_numbers(line_containing(section, "**mothergod -4**"))[0];
        let xz = frontier_numbers(report_file, "| xz -9e |")[0];
        let zstd = frontier_numbers(report_file, "| zstd -22 |")[0];
        let gzip = frontier_numbers(report_file, "| gzip -9 |")[0];
        percents.push(format!("{:.0}", (1.0 - four / xz) * 100.0));

        let truth = [four, xz, zstd, gzip].map(three_decimals);
        let group = format!("<g data-corpus=\"{corpus}\">");
        assert!(page.contains(&group), "no {group} in the hero chart");
        check_figures(
            "site/index.html",
            &source,
            |text| {
                let start = text.find(&group).expect("the chart group is there");
                let end = text[start..]
                    .find("</g>")
                    .map_or(text.len(), |at| start + at);
                let mut spans = Vec::new();
                let mut from = start;
                while let Some(at) = text[from..end].find("class=\"val") {
                    let open = from + at + text[from + at..].find('>').expect("a tag closes") + 1;
                    let close = open + text[open..].find('<').expect("the text closes");
                    // The formatter may put the figure on its own line.
                    let lead = text[open..close].len() - text[open..close].trim_start().len();
                    spans.push(open + lead..open + lead + text[open..close].trim().len());
                    from = close;
                }
                spans
            },
            &truth,
            |index| {
                format!(
                    "{corpus} chart bar {}",
                    ["mothergod -4", "xz -9e", "zstd -22", "gzip -9"][index]
                )
            },
        );
        // A drifted width would contradict the printed figure silently.
        check_figures(
            "site/index.html",
            &source,
            |text| {
                let start = text.find(&group).expect("the chart group is there");
                let end = text[start..]
                    .find("</g>")
                    .map_or(text.len(), |at| start + at);
                let mut spans = Vec::new();
                let mut from = start;
                while let Some(at) = text[from..end].find("class=\"bar") {
                    let tag = from + at;
                    let key = "width=\"";
                    let open = tag + text[tag..].find(key).expect("a bar has a width") + key.len();
                    let close = open + text[open..].find('"').expect("the width closes");
                    spans.push(open..close);
                    from = close;
                }
                spans
            },
            &[four, xz, zstd, gzip].map(|bits| format!("{:.1}", bits / 2.6 * 360.0)),
            |index| {
                format!(
                    "{corpus} chart bar {} width",
                    ["mothergod -4", "xz -9e", "zstd -22", "gzip -9"][index]
                )
            },
        );
    }
    check_figures(
        "site/index.html",
        "docs/benchmarks/{silesia,canterbury}.md",
        |text| {
            let mut spans = Vec::new();
            let mut from = 0;
            while let Some(at) = text[from..].find("class=\"pct\">") {
                let open = from + at + "class=\"pct\">".len();
                let close = open + text[open..].find('%').expect("a percent sign");
                spans.push(open..close);
                from = close;
            }
            spans
        },
        &percents,
        |index| {
            format!(
                "{} percent smaller than xz -9e",
                ["Silesia", "Canterbury"][index]
            )
        },
    );
}

/// README's lead says the homepage's two "N% smaller than `xz -9e`" figures,
/// in bold (`**17%** smaller`), so they derive from the same reports the same
/// way: `-4`'s frontier row against `xz -9e`, rounded to a whole percent.
#[test]
fn readme_headline_percents_match_their_generated_reports() {
    let mut percents = Vec::new();
    for report_file in ["silesia.md", "canterbury.md"] {
        let report = read(&format!("docs/benchmarks/{report_file}"));
        let (_, section) = report
            .split_once("\n## Frontier of mothergod -4:")
            .expect("the report has a -4 frontier section");
        let four = markdown_numbers(line_containing(section, "**mothergod -4**"))[0];
        let xz = frontier_numbers(report_file, "| xz -9e |")[0];
        percents.push(format!("{:.0}", (1.0 - four / xz) * 100.0));
    }
    check_figures(
        "README.md",
        "docs/benchmarks/{silesia,canterbury}.md",
        |text| {
            let mut spans = Vec::new();
            let mut from = 0;
            while let Some(at) = text[from..].find("%** smaller") {
                let close = from + at;
                let open = text[..close].rfind("**").expect("a bold opener") + 2;
                spans.push(open..close);
                from = close + 1;
            }
            spans
        },
        &percents,
        |index| {
            format!(
                "{} percent smaller than xz -9e",
                ["Silesia", "Canterbury"][index]
            )
        },
    );
}

/// README and site anchor "slow" against `xz -9e` on Silesia: they quote its
/// rates from the same run and call it "faster to encode and less than half
/// as fast to decode". The rates are
/// compared like `published_throughput_matches_its_generated_reports`
/// compares mothergod's; each multiplier holds while the report's ratio
/// stays at or above it, `xz`'s rate over ours for encode and ours over
/// `xz`'s for decode, so the gate fails before the sentence turns false. The encode multiplier was ten until the 2026-10-21 run on a
/// different CI CPU measured 9.6: the ratio moves with the machine, so the
/// sentence states what the newest report supports; nine until the
/// 2026-12-17 run measured 7.8; seven until the 2026-12-18 run measured
/// 1.3 after the -3 encoder work from #2170 to #2192, and a quarter until the
/// 2026-12-19 run, on another CI CPU, measured 1.05, so the sentence now
/// claims only "faster". The decode multiplier
/// was twenty until the 2026-12-05 run, on another CI CPU and a faster
/// decoder, measured 19.2, and nineteen until the 2026-12-16 run measured
/// 3.9 after #2134 moved Lz literals off the context-mixing stream, and
/// three until the 2026-12-17 run measured 2.7; "more than twice" until the
/// 2027-01-02 run after static tables (#2401) measured 0.39 and turned the
/// comparison round.
#[test]
fn published_speed_anchor_matches_its_generated_report() {
    let xz = frontier_throughput("silesia.md", "xz -9e");
    let ours = throughput_from_report("silesia.md");
    let truth = xz.map(three_decimals);
    let name = |index: usize| format!("xz -9e Silesia {} MB/s", ["encode", "decode"][index]);

    check_figures(
        "README.md",
        "docs/benchmarks/silesia.md",
        |text| throughput_spans_after(text, "`xz -9e` encoded Silesia at"),
        &truth,
        name,
    );
    check_figures(
        "site/index.html",
        "docs/benchmarks/silesia.md",
        |text| throughput_spans_after(text, "<code>xz -9e</code> encoded Silesia at"),
        &truth,
        name,
    );

    let claims = [
        ("xz -9e is faster to encode", xz[0] / ours[0], 1.0),
        (
            "xz -9e is less than half as fast to decode",
            ours[1] / xz[1],
            2.0,
        ),
    ];
    for (claim, ratio, floor) in claims {
        assert!(
            ratio > floor,
            "README.md and site/index.html say {claim} on Silesia, which holds over {floor}x; docs/benchmarks/silesia.md says {ratio:.2}x"
        );
    }
}

/// README and site say "This run clears that bar": release 0.1's speed bar
/// (ADR-0084), the default level at half of `xz -9e`'s encode and decode
/// rates or better and under `zstd -19`'s size, on both finals. The rates
/// move with the CI runner's CPU, so a later pass can read under the bar,
/// and then the sentence is what has to change.
#[test]
fn cleared_speed_bar_claim_matches_its_generated_reports() {
    for surface in ["README.md", "site/index.html"] {
        assert!(
            normalize_whitespace(&read(surface)).contains("This run clears that bar"),
            "{surface} no longer says whether the newest run clears the release's speed bar"
        );
    }
    for report_file in ["canterbury.md", "silesia.md"] {
        let report = read(&format!("docs/benchmarks/{report_file}"));
        for direction in ["encode", "decode"] {
            let marker = format!("{direction} rate as a share of xz -9e's: ");
            let share: f64 = line_containing(&report, &marker)[marker.len()..]
                .parse()
                .expect("the share line ends in a number");
            assert!(
                share >= 0.5,
                "README.md and site/index.html say this run clears the speed bar, docs/benchmarks/{report_file} reads the {direction} share at {share}, under 0.5"
            );
        }
        let [ours, _gzip, zstd, _xz] = aggregate_from_report(report_file);
        assert!(
            ours < zstd,
            "README.md and site/index.html say this run clears the speed bar, docs/benchmarks/{report_file} reads {ours} bits/byte against zstd -19's {zstd}"
        );
    }
}

/// README and site price memory beside speed: Silesia's peak MiB for the
/// default level and for `xz -9e`, from the same frontier table, in that
/// order (issue #2041). A restated peak rots at the next regeneration like
/// a rate does, so it is held to the report row. The report prints one
/// decimal, and so do the surfaces.
#[test]
fn published_peak_memory_matches_its_generated_report() {
    let source = "docs/benchmarks/silesia.md";
    let peak = |needle: &str| frontier_numbers("silesia.md", needle)[3];
    let truth = [peak("| **mothergod** |"), peak("| xz -9e |")].map(|mib| format!("{mib:.1}"));
    let name =
        |index: usize| ["Silesia mothergod peak MiB", "Silesia xz -9e peak MiB"][index].to_owned();
    // One token, because a formatter reflow can break a multi-word marker
    // across source lines: "on Silesia was" stopped matching the site when
    // a reworded sentence above it moved the wrap.
    let locate = |text: &str| {
        let start = text.find("price:").expect("the peak sentence");
        let end = start
            + text[start..]
                .find("</p>")
                .or_else(|| text[start..].find("\n\n"))
                .expect("its paragraph ends");
        unit_number_spans(text, start..end, &["MiB"])
    };
    check_figures("README.md", source, locate, &truth, name);
    check_figures("site/index.html", source, locate, &truth, name);
}

/// Byte range of the CPU model name after `marker`: everything up to the
/// ", N logical" that follows it, so the report's `"Intel(R) Xeon(R)
/// 6973P-C, 4 logical core(s)"` and the site prose's `"(Intel(R) Xeon(R)
/// 6973P-C, 4 logical cores)"` end at the same place whatever vendor the CI
/// runner's CPU is, and a name containing parentheses or digits needs no
/// special case. The anchor stops at "logical" because the site's formatter
/// may wrap the line between "logical" and "cores".
fn cpu_model_span(text: &str, marker: &str) -> Range<usize> {
    let start = text
        .find(marker)
        .unwrap_or_else(|| panic!("{marker:?} not found"))
        + marker.len();
    let cores = start
        + text[start..]
            .find(" logical")
            .unwrap_or_else(|| panic!("\" logical\" not found after {marker:?}"));
    let end = text[start..cores]
        .rfind(", ")
        .unwrap_or_else(|| panic!("no \", \" before the core count after {marker:?}"));
    start..start + end
}

/// Byte range of the date after `marker`: the run of digits and hyphens, so
/// a surface's "Measured 2026-10-24 against" and a report's "As of
/// 2026-10-24T17:20:21Z" both end at the date.
fn date_span_after(text: &str, marker: &str) -> Range<usize> {
    let start = text
        .find(marker)
        .unwrap_or_else(|| panic!("{marker:?} not found"))
        + marker.len();
    let end = text[start..]
        .find(|c: char| !(c.is_ascii_digit() || c == '-'))
        .map_or(text.len(), |at| start + at);
    start..end
}

/// What `figure` locates in the `docs/benchmarks/` reports, which must agree:
/// both name the CPU, the date and the tool versions of one pass.
fn from_both_reports(what: &str, figure: impl Fn(&str) -> Range<usize>) -> String {
    let readings: Vec<(String, String)> = ["canterbury.md", "silesia.md"]
        .iter()
        .map(|report_file| {
            let text = read(&format!("docs/benchmarks/{report_file}"));
            (
                format!("docs/benchmarks/{report_file}"),
                text[figure(&text)].to_owned(),
            )
        })
        .collect();
    agreed(what, &readings)
}

const BOTH_REPORTS: &str = "docs/benchmarks/{canterbury,silesia}.md";

#[test]
fn published_cpu_model_matches_its_generated_reports() {
    check_figures(
        "site/index.html",
        BOTH_REPORTS,
        |text| vec![cpu_model_span(text, "machine (")],
        &[from_both_reports("the benchmark CPU model", |text| {
            cpu_model_span(text, "cross-machine claim: ")
        })],
        |_| "CPU model".to_owned(),
    );
}

#[test]
fn measurement_date_matches_its_report() {
    let truth = from_both_reports("the measurement date", |text| {
        date_span_after(text, "As of ")
    });
    for file in ["README.md", "site/index.html"] {
        check_figures(
            file,
            BOTH_REPORTS,
            |text| vec![date_span_after(text, "Measured ")],
            std::slice::from_ref(&truth),
            |_| "measurement date".to_owned(),
        );
    }
}

/// Byte range of the first dotted version number (a digit run containing
/// `.`) after the first occurrence of `name` in `text`. Scans past
/// intervening prose rather than taking the text immediately after `name`:
/// the report's own zstd line reads "Zstandard CLI (64-bit) v1.5.7", so a run
/// of digits starts at "64" (from "64-bit") before the actual version, and
/// only the dot distinguishes the real version from that false start.
fn version_span_after(text: &str, name: &str) -> Range<usize> {
    let mut at = text
        .find(name)
        .unwrap_or_else(|| panic!("{name:?} not found"))
        + name.len();
    loop {
        let start = at
            + text[at..]
                .find(|c: char| c.is_ascii_digit())
                .unwrap_or_else(|| panic!("no version digits after {name:?}"));
        let end = text[start..]
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .map_or(text.len(), |len| start + len);
        if text[start..end].contains('.') {
            return start..end;
        }
        at = end;
    }
}

#[test]
fn reference_compressor_versions_match_their_generated_reports() {
    for tool in ["gzip", "Zstandard", "XZ Utils"] {
        let truth = from_both_reports(&format!("the {tool} version"), |text| {
            version_span_after(text, tool)
        });
        // Both headlines name the tools before any version, so each marker
        // is the code-quoted name the versions sentence uses.
        for (file, marker) in [
            ("README.md", format!("`{tool}")),
            ("site/index.html", format!("<code>{tool} ")),
        ] {
            check_figures(
                file,
                BOTH_REPORTS,
                |text| vec![version_span_after(text, &marker)],
                std::slice::from_ref(&truth),
                |_| format!("{tool} version"),
            );
        }
    }
}

/// Every data row's decode MB/s across both reports: the last column of a
/// per-file row (`docs/benchmarks/{canterbury,silesia}.md`'s own header).
/// Excludes the `**aggregate` row, which is not a file.
fn per_file_decode_rates() -> Vec<f64> {
    ["canterbury.md", "silesia.md"]
        .iter()
        .flat_map(|report_file| {
            read(&format!("docs/benchmarks/{report_file}"))
                .lines()
                .filter(|line| line.starts_with("| `"))
                .map(|line| markdown_numbers(line)[7])
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn site_per_file_decode_range_matches_its_generated_reports() {
    // "Per-file decode rates in those reports run from 0.6 to 25.8 MB/s":
    // the slowest and the fastest file of either report, to one decimal.
    // Unpinned until issue #1486: a publish moved it and nothing said so.
    let rates = per_file_decode_rates();
    let slowest = rates.iter().copied().fold(f64::INFINITY, f64::min);
    let fastest = rates.iter().copied().fold(0.0, f64::max);

    check_figures(
        "site/index.html",
        BOTH_REPORTS,
        |text| {
            let marker = "<span class=\"rate\">";
            let start = text
                .find(marker)
                .unwrap_or_else(|| panic!("{marker:?} not found in site/index.html"))
                + marker.len();
            let end = text[start..]
                .find("</span>")
                .map_or(text.len(), |at| start + at);
            prose_number_spans(text, start..end)
        },
        &[format!("{slowest:.1}"), format!("{fastest:.1}")],
        |index| format!("per-file {} decode MB/s", ["lowest", "highest"][index]),
    );
}

/// The three words-not-figures of site/index.html's Silesia speed sentence,
/// computed from the aggregate row of the generated report the figures beside
/// them are stamped from (issue #1611): the time to compress, the time to
/// read back, both in minutes, and how many times slower the encode is. Each word names a band, not
/// a rounding (issue #1834): "roughly eighteen times" flipped to seventeen or
/// nineteen on run-to-run spread, and a reader learns nothing from that digit
/// the table beside it does not say. A band holds at both ends: the one the
/// word names keeps the sentence true, the other keeps it from understating
/// the shape by a whole band, so only a change of shape fails here. A bless
/// run cannot stamp words, so this fails under it too: the sentence is
/// reworded.
#[test]
fn site_silesia_speed_prose_matches_its_generated_report() {
    let report = "silesia.md";
    let text = read(&format!("docs/benchmarks/{report}"));
    let bytes = markdown_numbers(line_containing(&text, "**aggregate"))[0];
    let [encode, decode] = throughput_from_report(report);
    let minutes = |rate: f64| bytes / (rate * 1e6) / 60.0;

    // (phrase, measured value, band low end inclusive, high end exclusive)
    // Each band runs 0.5x to 2x of the number its phrase names, so the gate
    // bites at the same distance either side of the sentence.
    let bands = [
        ("about two minutes to compress", minutes(encode), 1.0, 4.0),
        (
            "about a second to read back",
            minutes(decode),
            0.5 / 60.0,
            2.0 / 60.0,
        ),
        (
            "about 170 times slower than decoding",
            decode / encode,
            85.0,
            340.0,
        ),
    ];
    let site = normalize_whitespace(&read("site/index.html"));
    for (phrase, value, low, high) in bands {
        assert!(
            site.contains(phrase),
            "site/index.html no longer says {phrase:?}"
        );
        assert!(
            (low..high).contains(&value),
            "site/index.html says {phrase:?}, which holds for {low} to {high}; docs/benchmarks/{report} says {value:.3}"
        );
    }
}

/// What `mothergod --help` prints. The binary's own usage text is the source
/// of truth for its interface: `src/bin/mothergod.rs` is where a rename
/// happens, and running it is the only reading that cannot go stale.
fn help_text() -> String {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_mothergod"))
        .arg("--help")
        .output()
        .expect("mothergod binary should spawn");
    assert!(output.status.success(), "mothergod --help should exit 0");
    String::from_utf8(output.stdout).expect("usage text is UTF-8")
}

/// The options a surface tells the reader to type: the dash-led words after
/// each invocation of the built binary on the same line. Anchored on the path
/// segment `release/mothergod ` so it picks up the copy-pasteable command lines
/// (`./target/release/mothergod -d < FILE.mgdc > FILE.out`) and not the prose
/// mentions of `mothergod --help`. The count of invocations rides along: a
/// recipe is a pair, so fewer than two means the anchor stopped matching.
fn published_invocations(surface: &str) -> Vec<Vec<&str>> {
    surface
        .match_indices("release/mothergod")
        .map(|(index, marker)| {
            surface[index + marker.len()..]
                .lines()
                .next()
                .expect("a line follows the binary path")
                .split_whitespace()
                .filter(|word| word.starts_with('-'))
                .collect()
        })
        .collect()
}

#[test]
fn published_cli_recipe_names_options_the_binary_answers_to() {
    // `tests/cli.rs` proves the binary behaves; this proves the recipe on
    // the public surfaces still names what it answers to, which is the half
    // a stranger's terminal would otherwise discover for us.
    let help = help_text();
    // Whole tokens, not substrings: `-d` is a substring of `--decompress`, so
    // a `contains` would keep passing after the short option was renamed.
    let help_words: Vec<&str> = help
        .split(|c: char| c.is_whitespace() || "[](),;|<>".contains(c))
        .filter(|word| !word.is_empty())
        .collect();

    for surface_file in ["README.md", "site/index.html"] {
        let surface = read(surface_file);
        let invocations = published_invocations(&surface);
        assert!(
            invocations.len() >= 2,
            "{surface_file} publishes {} runnable mothergod commands, expected the compress and decompress pair",
            invocations.len()
        );
        for option in invocations.into_iter().flatten() {
            assert!(
                help_words.contains(&option),
                "{surface_file} tells the reader to run `mothergod {option}`; `mothergod --help` does not mention it"
            );
        }
        // The suffix is restated in the recipe on both surfaces and derived
        // from `SUFFIX` in the binary, which prints it in the same usage.
        assert!(
            surface.contains(".mgdc") && help.contains(".mgdc"),
            "{surface_file} and mothergod --help disagree about the compressed-file suffix"
        );
    }
}

#[test]
fn published_first_run_transcript_matches_what_the_binary_prints() {
    // Both "Try it" sections quote one `-v` run on the clone's `LICENSE`
    // (issue #1196). A codec change that moves its size would otherwise
    // leave a stranger's terminal disagreeing with the page they followed.
    // The quoted run is `-v -c LICENSE > /dev/null`: it writes no
    // `LICENSE.mgdc`, so a reader can repeat it (issue #1216), and stdout is
    // not a terminal, which `-c` would refuse. The test runs it the same way.
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_mothergod"))
        .args(["-v", "-c", input("LICENSE")])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdout(std::process::Stdio::null())
        .output()
        .expect("mothergod binary should spawn");
    assert!(
        output.status.success(),
        "mothergod -v -c LICENSE should exit 0"
    );
    let printed = String::from_utf8(output.stderr).expect("verbose line is UTF-8");
    let truth = printed.trim_end();

    for surface_file in ["README.md", "site/index.html"] {
        let surface = read(surface_file).replace("&gt;", ">");
        assert!(
            surface.contains("$ ./target/release/mothergod -v -c LICENSE > /dev/null\n"),
            "{surface_file} no longer quotes the `mothergod -v -c LICENSE > /dev/null` run this test checks"
        );
        // The site's `<pre>` closes on the transcript's last line.
        let claimed = line_containing(&surface, "mothergod: LICENSE: ")
            .trim()
            .trim_end_matches("</pre>");
        assert_eq!(
            claimed, truth,
            "{surface_file} quotes `{claimed}` for `mothergod -v -c LICENSE`; the binary prints `{truth}`"
        );
    }
}

/// An OS family and an architecture word, as both the lane table and the
/// "Try it" sentences can be read into: `("Linux", "ARM64")`.
type Platform = (String, &'static str);

/// The platforms the weekly lane table in `docs/TESTING.md` runs. The
/// family is the Runtime column's first word; the architecture comes from
/// the Rust target column, because the Runtime column spells x64 three ways
/// (`x64`, `Intel`, `x86-64`) and the target spells it one.
fn lane_platforms() -> BTreeSet<Platform> {
    const HEADER: &str = "| Runtime | Hosted runner | Rust target |";
    let testing = read("docs/TESTING.md");
    let (_, table) = testing
        .split_once(HEADER)
        .unwrap_or_else(|| panic!("docs/TESTING.md has no lane table headed {HEADER:?}"));
    let lanes: BTreeSet<Platform> = table
        .lines()
        // The header line's empty remainder, then the separator row.
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .map(|row| {
            let cells: Vec<&str> = row.split('|').map(str::trim).collect();
            let [_, runtime, _, target, _] = cells[..] else {
                panic!("docs/TESTING.md's lane row {row:?} is not `| runtime | runner | target |`")
            };
            let family = runtime
                .split_whitespace()
                .next()
                .unwrap_or_else(|| panic!("docs/TESTING.md's lane row {row:?} names no runtime"));
            let arch = match target.trim_matches('`').split('-').next() {
                Some("x86_64") => "x64",
                Some("aarch64") => "ARM64",
                _ => panic!(
                    "docs/TESTING.md's lane {runtime:?} builds {target}, an architecture the \"Try it\" sentences have no word for; name it there and here"
                ),
            };
            (family.to_owned(), arch)
        })
        .collect();
    assert!(
        !lanes.is_empty(),
        "docs/TESTING.md's lane table under {HEADER:?} has no rows"
    );
    lanes
}

/// The platforms a "Try it" sentence in `file` claims the suite runs on.
/// Its shape is "The test suite runs weekly on A, B and C, each on x64 and
/// ARM64, and on D and E, x64 only;", read up to the semicolon, so a
/// reworded sentence fails here naming the shape instead of passing on
/// words found further down the page.
fn claimed_platforms(file: &str) -> BTreeSet<Platform> {
    const OPENER: &str = "The test suite runs weekly on ";
    const BOTH: &str = ", each on x64 and ARM64, and on ";
    const X64_ONLY: &str = ", x64 only";
    let text = normalize_whitespace(&read(file));
    let shape = || {
        format!(
            "{file} no longer reads \"{OPENER}<families>{BOTH}<families>{X64_ONLY};\"; reword this parser with the sentence"
        )
    };
    let (_, rest) = text
        .split_once(OPENER)
        .unwrap_or_else(|| panic!("{}", shape()));
    let sentence = rest.split(';').next().unwrap_or_default();
    let (both, rest) = sentence
        .split_once(BOTH)
        .unwrap_or_else(|| panic!("{}", shape()));
    let x64_only = rest
        .strip_suffix(X64_ONLY)
        .unwrap_or_else(|| panic!("{}", shape()));
    let families = |list: &str| -> Vec<String> {
        list.split(", ")
            .flat_map(|part| part.split(" and "))
            .map(str::to_owned)
            .collect()
    };
    let mut claimed = BTreeSet::new();
    for family in families(both) {
        claimed.insert((family.clone(), "x64"));
        claimed.insert((family, "ARM64"));
    }
    for family in families(x64_only) {
        claimed.insert((family, "x64"));
    }
    claimed
}

#[test]
fn try_it_platforms_match_the_lane_table() {
    // Both "Try it" sections restate the weekly lane table's platforms by
    // hand (issue #1771). #1731 added the FreeBSD lane and both sentences
    // kept reading "and on Android x64" until #1770 fixed them: a platform
    // left out reads as untested to someone deciding whether to clone, and
    // one named without a lane is a claim no run makes. So the sentence
    // and the table hold the same (family, architecture) pairs, both ways.
    let lanes = lane_platforms();
    for file in ["README.md", "site/index.html"] {
        let claimed = claimed_platforms(file);
        let unnamed: Vec<&Platform> = lanes.difference(&claimed).collect();
        let unrun: Vec<&Platform> = claimed.difference(&lanes).collect();
        assert!(
            unnamed.is_empty() && unrun.is_empty(),
            "{file}'s \"Try it\" sentence leaves out lanes docs/TESTING.md runs: {unnamed:?}; and names lanes it does not run: {unrun:?}"
        );
    }
}

/// The text between `<title>` and `</title>`.
fn title_text(page: &str) -> &str {
    let start = page
        .find("<title>")
        .unwrap_or_else(|| panic!("no <title> tag"))
        + "<title>".len();
    let rest = &page[start..];
    let end = rest
        .find("</title>")
        .unwrap_or_else(|| panic!("unterminated <title>"));
    &rest[..end]
}

/// The full `<... >` tag whose attributes contain `selector` (e.g.
/// `name="description"` or `property="og:title"`), scoped to the `<head>` so
/// a same-named string in page body text cannot match, and bounded to the
/// enclosing `<` and `>` so attribute lookups on it cannot spill into the
/// next tag when this one omits the attribute being looked up.
fn tag_containing<'a>(page: &'a str, selector: &str) -> &'a str {
    let head_end = page.find("</head>").unwrap_or(page.len());
    let head = &page[..head_end];
    let selector_start = head
        .find(selector)
        .unwrap_or_else(|| panic!("no tag with {selector:?} found"));
    let open = head[..selector_start]
        .rfind('<')
        .unwrap_or_else(|| panic!("no tag start before {selector:?}"));
    let close = head[selector_start..]
        .find('>')
        .unwrap_or_else(|| panic!("unterminated tag after {selector:?}"));
    &head[open..selector_start + close]
}

/// The `attr="..."` value inside a single already-scoped tag.
fn attr_value<'a>(tag: &'a str, attr: &str) -> &'a str {
    let marker = format!("{attr}=\"");
    let start = tag
        .find(&marker)
        .unwrap_or_else(|| panic!("tag has no {attr} attribute: {tag:?}"))
        + marker.len();
    let after = &tag[start..];
    let end = after
        .find('"')
        .unwrap_or_else(|| panic!("unterminated {attr} attribute in {tag:?}"));
    &after[..end]
}

/// The `content="..."` value of the head tag matching `selector`.
fn meta_content<'a>(page: &'a str, selector: &str) -> &'a str {
    attr_value(tag_containing(page, selector), "content")
}

/// The `href="..."` value of `<link rel="canonical">`.
fn canonical_href(page: &str) -> &str {
    attr_value(tag_containing(page, "rel=\"canonical\""), "href")
}

/// The number immediately following `marker` in `text`, e.g. `13` in
/// "pins the 13 archives".
fn number_after(text: &str, marker: &str) -> u32 {
    let after = text.find(marker).map_or_else(
        || panic!("{marker:?} not found"),
        |index| &text[index + marker.len()..],
    );
    let digits: String = after
        .trim_start()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits
        .parse()
        .unwrap_or_else(|_| panic!("no number follows {marker:?}"))
}

#[test]
fn fuzz_target_count_matches_fuzz_fuzz_targets() {
    let true_count =
        std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(input("fuzz/fuzz_targets/")))
            .expect("fuzz/fuzz_targets should be readable")
            .filter_map(Result::ok)
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
            .count();

    let claim = number_after(
        &normalize_whitespace(&read("site/index.html")),
        "Backed by ",
    );
    assert_eq!(
        claim as usize, true_count,
        "site/index.html claims {claim} fuzz targets, fuzz/fuzz_targets/ holds {true_count}"
    );
}

#[test]
fn pinned_corpus_archive_count_matches_bench_corpus_toml() {
    let toml = read("bench/corpus.toml");
    let true_count = toml.matches("[[file]]").count();

    let claim = number_after(&normalize_whitespace(&read("site/index.html")), "pins the ");
    assert_eq!(
        claim as usize, true_count,
        "site/index.html claims {claim} pinned archives, bench/corpus.toml has {true_count} [[file]] entries"
    );
}

#[test]
fn experiment_floor_holds_against_research_progress_jsonl() {
    // A floor (`>=`), not an exact count: every experiment appends a line
    // (CLAUDE.md rule 6), so an exact-equality guard here would fail on
    // every unrelated PR that lands a research or codec experiment,
    // dragging site/index.html into a realm it does not own. The floor
    // only trips if the log shrinks or loses rejections, which is the
    // failure worth catching.
    let jsonl = read("research/progress.jsonl");
    let entries: Vec<&str> = jsonl
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let true_total = entries.len();
    let true_rejected = entries
        .iter()
        .filter(|line| line.contains("\"verdict\": \"rejected\""))
        .count();

    // The claim reads "... holds at least 160 entries, at least 40 of them
    // rejected ...": the two "at least" phrases in encounter order give
    // the total, then the rejected floor.
    let site = read("site/index.html");
    let mut floors = site
        .match_indices("at least ")
        .map(|(index, marker)| number_after(&site[index..], marker) as usize);
    let claimed_total = floors.next().expect("a total-experiments floor");
    let claimed_rejected = floors.next().expect("a rejected-experiments floor");

    assert!(
        true_total >= claimed_total,
        "site/index.html claims at least {claimed_total} experiments, research/progress.jsonl holds {true_total}"
    );
    assert!(
        true_rejected >= claimed_rejected,
        "site/index.html claims at least {claimed_rejected} rejected experiments, research/progress.jsonl holds {true_rejected}"
    );
}

/// A numbered rule's full text, from its `"<n>. "`-prefixed line up to the
/// next such line: a hard rule wraps across multiple lines in CLAUDE.md, so
/// `line_containing` alone would miss text on the rule's continuation
/// lines.
fn numbered_rule<'a>(text: &'a str, first_line: &str) -> &'a str {
    let start = text
        .find(first_line)
        .unwrap_or_else(|| panic!("{first_line:?} not found"));
    let rest = &text[start..];
    let end = rest
        .lines()
        .skip(1)
        .position(|line| line.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .map_or(rest.len(), |offset_line| {
            rest.lines()
                .take(offset_line + 1)
                .map(|l| l.len() + 1)
                .sum()
        });
    &rest[..end]
}

/// Whitespace-normalized (newlines and indentation collapsed to single
/// spaces) so a phrase that wraps across a source line still matches a
/// contiguous `contains` check.
fn normalize_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn independent_verification_claim_matches_claude_md_rules_3_and_8() {
    let claude_md = read("CLAUDE.md");
    let rule_3 = normalize_whitespace(numbered_rule(&claude_md, "3. Never weaken a guard"));
    assert!(
        rule_3.contains("you do not grade your own claim"),
        "CLAUDE.md rule 3 no longer forbids grading your own claim; site/index.html cites it by number"
    );
    let rule_8 = numbered_rule(&claude_md, "8. Do not merge your own PR");
    assert!(
        rule_8.contains("Do not merge your own PR"),
        "CLAUDE.md rule 8 no longer forbids merging your own PR; site/index.html cites it by number"
    );
}

#[test]
fn social_preview_tags_match_each_pages_own_title_and_description() {
    // A link unfurler reads `og:*`/`twitter:*`, not `<title>` or
    // `<meta name="description">`, so a page can update the reader-facing
    // pair and silently leave the unfurled preview stale (issue #523). This
    // is the description's single source of truth enforced across the
    // duplicate the OG spec requires: the og:title/og:description content
    // attributes, and the canonical/og:url pair naming the same address.
    let pages = [
        ("site/index.html", "https://mothergod.dev/"),
        ("site/status.html", "https://mothergod.dev/status"),
        ("site/agents.html", "https://mothergod.dev/agents"),
        ("site/decisions.html", "https://mothergod.dev/decisions"),
    ];

    for (file, canonical) in pages {
        let page = read(file);
        let title = title_text(&page);
        let description = meta_content(&page, "name=\"description\"");
        let og_title = meta_content(&page, "property=\"og:title\"");
        let og_description = meta_content(&page, "property=\"og:description\"");
        let og_url = meta_content(&page, "property=\"og:url\"");

        assert_eq!(
            og_title, title,
            "{file}'s og:title is {og_title:?}, its own <title> is {title:?}"
        );
        assert_eq!(
            og_description, description,
            "{file}'s og:description is {og_description:?}, its own meta description is {description:?}"
        );
        assert_eq!(
            canonical_href(&page),
            canonical,
            "{file}'s canonical link does not point at {canonical}"
        );
        assert_eq!(
            og_url, canonical,
            "{file}'s og:url is {og_url:?}, expected {canonical} to match its canonical link"
        );
    }
}

/// The `<nav class="frame">` element of a page, opening tag to closing tag.
fn frame_nav(page: &str) -> &str {
    let start = page
        .find("<nav class=\"frame\"")
        .unwrap_or_else(|| panic!("no <nav class=\"frame\"> on the page"));
    let rest = &page[start..];
    let end = rest
        .find("</nav>")
        .unwrap_or_else(|| panic!("unterminated <nav class=\"frame\">"))
        + "</nav>".len();
    &rest[..end]
}

/// Every link in a frame nav as `(href, visible text, marks the current
/// page)`, in document order. Parsed rather than string-compared so the HTML
/// formatter is free to rewrap the markup: what has to match across the three
/// pages is the destination list, not the indentation.
fn frame_links(nav: &str) -> Vec<(String, String, bool)> {
    nav.match_indices("<a ")
        .map(|(index, _)| {
            let rest = &nav[index..];
            let open_end = rest.find('>').expect("unterminated <a> in the frame nav");
            let open = &rest[..open_end];
            let text_end = rest.find("</a>").expect("unclosed <a> in the frame nav");
            (
                attr_value(open, "href").to_owned(),
                normalize_whitespace(&rest[open_end + 1..text_end]),
                open.contains("aria-current=\"page\""),
            )
        })
        .collect()
}

#[test]
fn shared_frame_offers_the_same_links_on_every_page() {
    // The frame (issue #604 item 4) is one nav copied inline into every page,
    // because the site has no build step to share a stylesheet or a partial.
    // A copy is a synchronization debt: a page gains a destination and the
    // others silently keep the old map, which means a reader who can reach a
    // page from one place and not from another.
    // This is that debt, paid by a test: same destinations in the same order
    // everywhere, and exactly one of them marked as where the reader is.
    // 404.html (issue #753 item 3) carries the same frame but marks none of
    // them current, because a not-found page is none of the site's real
    // destinations.
    let pages = [
        ("site/index.html", Some("/")),
        ("site/status.html", Some("/status")),
        ("site/agents.html", Some("/agents")),
        ("site/decisions.html", Some("/decisions")),
        ("site/404.html", None),
    ];

    // site/404.html says every page the site has is linked from its frame
    // (issue #1283), so the list above must be the directory, not a copy
    // of it: a page added to site/ and left out of the list ships unchecked
    // (issue #1284), and a listed page that is gone is a stale entry.
    let mut on_disk: Vec<String> =
        std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(input("site/")))
            .expect("site/ should be readable")
            .map(|entry| entry.expect("site/ entry should be readable").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "html"))
            .map(|path| format!("site/{}", path.file_name().unwrap().to_string_lossy()))
            .collect();
    on_disk.sort();
    let mut listed: Vec<&str> = pages.iter().map(|(file, _)| *file).collect();
    listed.sort_unstable();
    assert_eq!(
        on_disk, listed,
        "site/*.html differs from the pages this test checks; add the new page to `pages`"
    );

    let mut expected: Option<(&str, Vec<(String, String)>)> = None;
    for (file, own_path) in pages {
        let page = read(file);
        let links = frame_links(frame_nav(&page));
        assert!(
            links.len() >= 3,
            "{file}'s frame nav has {} links; it should carry at least the three pages",
            links.len()
        );

        let current: Vec<&(String, String, bool)> =
            links.iter().filter(|(_, _, current)| *current).collect();
        let expected_current_count = usize::from(own_path.is_some());
        assert_eq!(
            current.len(),
            expected_current_count,
            "{file}'s frame nav marks {} links aria-current=\"page\"; expected {expected_current_count}",
            current.len()
        );
        if let Some(own_path) = own_path {
            assert_eq!(
                current[0].0, own_path,
                "{file}'s frame nav marks {:?} as the current page, but the page is served at {own_path}",
                current[0].0
            );
        }

        let destinations: Vec<(String, String)> = links
            .into_iter()
            .map(|(href, text, _)| (href, text))
            .collect();
        match &expected {
            None => expected = Some((file, destinations)),
            Some((first_file, first)) => assert_eq!(
                &destinations, first,
                "{file}'s frame nav offers {destinations:?}, {first_file}'s offers {first:?}"
            ),
        }
    }
}

#[test]
fn sitemap_lists_exactly_the_pages_with_a_canonical_tag() {
    // #753: a sitemap that names a page the site does not serve, or omits
    // one it does, teaches a crawler the wrong map. Read each page's own
    // canonical tag rather than a hardcoded literal, so this stays tied to
    // the pages' actual source instead of a copy of it.
    let pages = [
        "site/index.html",
        "site/status.html",
        "site/agents.html",
        "site/decisions.html",
    ];
    let canonical_urls: Vec<String> = pages
        .iter()
        .map(|file| canonical_href(&read(file)).to_owned())
        .collect();

    let sitemap = read("site/sitemap.xml");
    let listed: Vec<&str> = sitemap
        .match_indices("<loc>")
        .map(|(index, marker)| {
            let after = &sitemap[index + marker.len()..];
            let end = after
                .find("</loc>")
                .unwrap_or_else(|| panic!("unterminated <loc> in site/sitemap.xml"));
            &after[..end]
        })
        .collect();

    assert_eq!(
        listed,
        canonical_urls
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        "site/sitemap.xml lists {listed:?}, the site's canonical URLs are {canonical_urls:?}"
    );
}

#[test]
fn robots_txt_points_at_the_committed_sitemap() {
    // A robots.txt with a Sitemap: line naming a URL that 404s is worse
    // than no line at all, per the same reasoning #753 filed against the
    // canonical-tag defect: a crawler-facing pointer should name a URL
    // the site actually serves. Exact match, not substring: a `.bak`
    // suffix or any other corruption of the URL must fail this. Also
    // reads the sitemap file itself, so a renamed or deleted
    // site/sitemap.xml fails here too.
    let robots = read("site/robots.txt");
    let line = robots
        .lines()
        .find(|line| line.starts_with("Sitemap:"))
        .unwrap_or_else(|| panic!("site/robots.txt has no Sitemap: line: {robots:?}"));
    let url = line.trim_start_matches("Sitemap:").trim();
    assert_eq!(
        url, "https://mothergod.dev/sitemap.xml",
        "site/robots.txt's Sitemap: line names {url:?}, not the committed sitemap.xml"
    );
    read("site/sitemap.xml");
}

#[test]
fn decode_card_core_count_is_the_concurrent_decode_cap() {
    // The site's decode card said "one core" until
    // `mothergod -d` began decoding frames concurrently (#2278).
    // The count it states is `MAX_CONCURRENT_DECODES`, spelled as a word.
    const WORDS: [&str; 9] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight",
    ];
    let cap = mothergod::MAX_CONCURRENT_DECODES;
    let word = WORDS
        .get(cap)
        .unwrap_or_else(|| panic!("MAX_CONCURRENT_DECODES {cap} has no word in WORDS"));
    let quotes = quotes_containing("site/index.html", "decoding runs on");
    let [quote] = quotes.as_slice() else {
        panic!(
            "site/index.html states the decode core count {} times, want once: {quotes:?}",
            quotes.len()
        );
    };
    let expected = format!("Decoding runs on up to {word} cores.");
    assert!(
        quote.contains(&expected),
        "site/index.html says {quote:?}, MAX_CONCURRENT_DECODES makes it {expected:?}"
    );
}
