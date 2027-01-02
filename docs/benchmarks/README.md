# Benchmarks

Two generated snapshots, kept separate because they measure different
tiers of `research/corpus/POLICY.md`'s corpus and neither should be read
as the other:

- **`baseline.md`/`baseline.svg`**: mothergod's bits/byte on
  `bench/baseline.json`'s fixed regression-gate cases
  (`research/JOURNAL.md` S2-A35) — one case per entropy-ladder target plus
  one per train-eligible structured dataset kind (`bench::DatasetKind`),
  all generated in-repo. Mothergod against itself, run over run; not a
  claim about beating anything.
- **`canterbury.md`**: real, named-corpus numbers against the pinned
  reference compressors (`research/JOURNAL.md` S2-A37) — mothergod,
  `gzip -9`, `zstd -19`, and `xz -9e`, each run on the actual Canterbury
  corpus (`research/corpus/POLICY.md`'s held-out finals). This is the
  first table in this directory CLAUDE.md rule 4's "X bits/byte on
  \<corpus\>" applies to without qualification.
- **`silesia.md`**: the same shape as `canterbury.md`, over Silesia's 12
  individually pinned files (`research/JOURNAL.md` S2-A52).

The report binaries end each finals report in two frontier sections (issue
#1340): every level
of gzip 1 to 9, zstd 1 to 22 and xz 0 to 9e, with `bzip2 -9`,
`brotli -q 11` and `bzip3 -b 16` (issue #2274), and `kanzi -l 8` and
`-l 9` on four jobs (issue #2396), beside mothergod at
`mothergod -1`, `mothergod -2` and `mothergod` for the default `-3`, then
the same competitor levels beside `mothergod -4` in a section of its own
(issue #1926), one row each, with bits/byte, encode and decode MB/s and peak
resident set, and the two competitor levels nearest each mothergod level on
the ratio and encode-speed plane (issue #1708).

**Read the `.md` files, not raw JSON**, for the current numbers.

## Regenerating

The finals reports run every tool they name, from `PATH`. Kanzi has no
Ubuntu package: `.github/scripts/install-kanzi` builds the pinned commit
and installs it to `/usr/local/bin` with `sudo`.

```
cargo run -p mothergod-bench --release --bin render_baseline_graph
cargo x fmt -- docs/benchmarks/baseline.svg
```

Reads `bench/baseline.json`, writes `baseline.svg` and `baseline.md`; the
`fmt` pass picks up the canonical SVG indentation `cargo x fmt --check`
expects, same shape as `site/status-data.json`'s own generate-then-fmt
step. Not
on a schedule; re-run by hand after `bench/baseline.json` changes, same
as `baseline_gate`'s own `write` mode.

```
cargo run -p mothergod-bench --release --features corpus-fetch --bin finals_report
```

Fetches Canterbury (pin-verified, cached under `target/bench-corpus-cache`),
writes `canterbury.md`. Markdown is linted, not formatted
(`cargo x lint -- docs/benchmarks/canterbury.md`). Also by hand; re-run
whenever the codec or a reference-compressor version changes enough to be
worth re-measuring.

```
cargo run -p mothergod-bench --release --features corpus-fetch --bin silesia_report
```

Silesia's counterpart, writes `silesia.md`. `mothergod` is timed one file
at a time (`mothergod_bench::reference::measure_all`), because the MB/s
columns are a rate only if nothing runs beside the encode (issue #1321),
so this is serial; its cost is Silesia's size over the aggregate row's
encode rate in `silesia.md`, plus the decodes. Each encode and decode runs
in a child of the binary itself under `/usr/bin/time -f %M`, the
competitors' instrument, which is where mothergod's peak resident set in
the frontier section comes from (issue #1340). The frontier section then
times every competitor level and mothergod's other three levels one process
at a time as well (`mothergod_bench::reference::frontier_section`), serial
for the same reason, so its cost is added on top; the first runner pass reads it.
`-4`, the longest row, gets a frontier section of its own after the first
(`reference::APART`, issue #1926). Both report binaries take
`-- --except-apart`, which writes the report without that section, or
`-- --apart-only`, which times `-4` and every competitor level and writes
the section alone, with its own machine line, to `target/bench-report/`
under the report's name, so two runners of one pass can split the work and
the second's section is appended to the first's report. No flag does both
in one process against one competitor run.
Also by hand, re-run under the same conditions as `finals_report`.

On a runner, all four at once, because the Silesia pass outgrew a
session's 30 minute foreground command (#1324):

```
GH_TOKEN="$GH_WORKFLOW_TOKEN" gh workflow run bench-report.yml --ref main
```

`.github/workflows/bench-report.yml` runs `baseline_gate -- write` and
then the commands above, in that order on that ref, and uploads the five
files they write as the `bench-report` artifact, kept 14 days; it pushes
nothing. Download with
`gh run download <run-id> -n bench-report`.

The workflow also runs on a weekly clock (Saturday 03:17 UTC) and on
every push to main that moves a pin it lists, `bench/baseline.json` or
`bench/corpus.toml`; a change to the report binaries waits for the week's
pass, because every pass moves the timing columns whether or not a number
behind them did. `.github/scripts/bench-report`
says where main stands, `fresh`, `running`, `publish` or `dispatch`,
and `bench-report --publish` writes a finished pass's five files into
the tree and stamps the figures README.md, site/index.html and
CHANGELOG.md's `[Unreleased]` section copy from them (`tests/claims.rs`
under `MOTHERGOD_BLESS_CLAIMS=1`; the words around a figure are not
stamped), for the PR that publishes them, under the title it prints: the
squash commit's subject is where the next read learns which commit the
reports were generated at, because the commit's own date says only when
they merged.

The two finals reports have one writer: the publish PR the heartbeat cuts
from the pass on main (`bench-report --publish`), whose title names the
generator (ADR-0076). A codec PR commits `bench/baseline.json` and nothing
under `docs/benchmarks/`; `baseline_gate check` does not look at the
reports. Between a byte-moving merge and its publish, `bench-report` reads
`running`, then `publish`, never `fresh`.
