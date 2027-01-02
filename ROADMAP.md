# Roadmap

Where mothergod is going, ranked, and how it is judged. The mission this
serves is [`MISSION.md`](MISSION.md), the operator's to amend and nobody
else's (ADR-0011). Deliverable state is in the GitHub Milestones each
section links (ADR-0047). A measured number lives where it is generated
and never here (ADR-0048); each metric below names that home.

## Scorecard

Outcome metrics (the product):

- **RATIO**: aggregate bits/byte on the held-out finals (whole-file
  Silesia + Canterbury, real bitstreams) vs pinned `gzip -9`, `zstd -19`,
  `xz -9e`. Success ladder: (1) aggregate below zstd -19 on each corpus,
  the founding v0.6 standing; (2) win or tie every file vs zstd -19;
  (3) aggregate below xz -9e; (4) hold all of it as the corpus grows
  adversarially. Published: per file in `docs/benchmarks/`; the aggregate
  gap to the field, and when it last moved, on
  [/status](https://mothergod.dev/status).
- **TRUST**: zero known round-trip violations and zero decoder
  panics/overallocations, ever; adversarial suite green; cumulative clean
  fuzz CPU-hours growing week over week, whole-crate mutation score, and
  region coverage, each with trend (ADR-0043). Published: the trust ledger
  on /status, written by the test workflows themselves (#449).
- **SPEED**: encode and decode MB/s and peak RSS on the finals, mothergod's
  row beside every level of pinned `gzip`, `zstd` and `xz`, and beside
  `bzip2 -9`, `brotli -q 11` and `bzip3 -b 16`, the one level each that
  JOURNAL S2-A203 read on a frontier (#2274), and `kanzi -l 8` and
  `-l 9`, the context-mixing tool S2-A228 read nearest `-4` (#2396), on
  the same machine (ADR-0074). Success is
  position on the field's frontier, read as
  two neighbours per corpus: the fastest competitor level that compresses
  at least as well, and the best-compressing level that is at least as
  fast; a win moves a neighbour. Success ladder, the mission's "best"
  made countable: (1) M9's bar below; (2) every `xz` level dominated,
  meaning some mothergod level compresses smaller and encodes and
  decodes at least as fast, on both finals; (3) every `gzip` level
  dominated the same way; (4) every `zstd` level; (5) hold all of it as
  the corpus grows. No level of the field is conceded: the fast end is
  a rung not yet reached, never out of scope. Decode holds a ratchet against unexplained
  slowdown (`baseline_gate check`, M5). Published: the frontier tables in
  `docs/benchmarks/`, one machine, indicative only, and the neighbours with
  the date they last moved on /status, both #1340's deliverable. The bar
  release 0.1 waits on (ADR-0084): the default level holds RATIO rung 1
  and encodes and decodes at no less than half of xz -9e's rate in the
  same pass, on both finals; its reading is the share line #1921 prints.
- **USERS**: evidence real humans use and like it: GitHub stars, forks and
  watchers with trend, external (non-agent, non-operator) issue and PR
  authors, crates.io downloads once published, and mentions found in the
  wild (Hacker News, lobste.rs, reddit, blogs), queried read-only as
  success proxies. Outcomes to earn, never to manufacture: the system never
  posts on those platforms, and gaming the numbers in any form is a HONESTY
  incident. Published: `marketing/JOURNAL.md`, weekly, from the traffic
  ledger (#435).
- **SIMPLICITY**: total `src/` SLOC and public API surface, with weekly
  delta; growth must be justified by wins elsewhere on this scorecard.
  Dependency count stays zero (ADR-0002). Deletions are celebrated in the
  digest. Published: line counts, and the public API item count with
  its change since the previous reading, on /status.
- **FIT**: the share of the genre's behaviors the CLI and the library
  hold (ADR-0064): one row per behavior gzip, bzip2, xz, zstd, brotli
  and lz4 share (CLI) or flate2, zstd, xz2, brotli and lz4_flex share
  (library), each a test recording `holds` or `gap`, ratcheted both
  ways; a declined row stays in the denominator with its reason. A row
  holds only where it holds on every runtime lane that can run the
  suite. Published: holds over total with trend on /status, from a
  committed count the gate keeps honest, like the API surface.
  Both halves are measured: the CLI's in `tests/fit/cli.txt` (#981), the
  library's in `tests/fit/lib.txt` (#982).

Process metrics (the team, the BDFL's machinery gauge):

- **FLOW**: ≥1 merged PR and ≥1 recorded experiment (accept or reject) per
  week; median PR open to merge under 7 days; no PR red or stalled over
  14 days. Published: merged commits and experiment count on /status; PR
  ages in the weekly survey digest on the ops log.
- **HEALTH**: <20% of agent sessions in a week wasted (failed, stalled, or
  produced no artifact); pause downtime reported; new issues triaged within
  48 h. Published: per-run outcomes and cost on
  [/agents](https://mothergod.dev/agents); the wasted share in the
  weekly survey digest.
- **HONESTY**: every published number names corpus and version; sealed-set
  discipline unbroken (no experiment tuned against validation or finals).
  Any violation is an incident: journal entry plus process fix, same week.
  Published: incident entries in `research/JOURNAL.md`; the survey reports
  their count, target zero.

## Milestones

Two kinds of entry live here, and conflating them is how the status page came
to call this project's most-worked area "pending" (operator report,
2026-09-18).

A **milestone** is a deliverable with a definition of done. Its items are
issues in a GitHub Milestone of the same name, linked from its section
below, and an item is done when its issue closes (ADR-0047): M9, M6, M10,
M5, M7 and M8 today. A **program** is continuous work with a target but no
finish line, so it has no tracker milestone and nothing to count: M3
(ratio). Milestones delivered before the tracker held items (M0, M1, M2,
M4) keep one paragraph each naming what shipped, and no retroactive
issues. The numbering is creation order, not a dependency chain, and a
program gates nothing; M7 already says this of itself. Section order is
rank, live work first and delivered history last, and the status page
renders it top to bottom.

Release 0.1 (M6) waits on M9 by the operator's decision (ADR-0084), a
milestone with a finish line, the one kind of waiting that ends. It
promises what M0/M1/M2/M4/M8 delivered plus M9's bar: lossless,
adversarially tested, deterministic across platforms, a versioned format,
a CLI and a library that fit the genre, at a speed in the realm of the
field. It does not promise any rung of the RATIO ladder beyond the one
M9's bar holds, and it never waits on a program, because a program has no
state in which it is finished.

The end goal is the mission's: a compressor real humans choose. The last
deliverable is 1.0 (M10), where the decode-forever promise starts
(ADR-0050); the ratio and users programs continue past it, and no later
milestone is named until evidence names it, the way M9 arrived. The weekly
deep survey holds this file to the merge log and the tracker (its skill
names the checks); where they disagree, the log wins and this file moves.

The daily heartbeat picks the top unblocked item and ships the smallest useful
slice of it. Items marked `blocked-on-human` need the operator.
Research-flavored items defer to `research/JOURNAL.md` leads for their
ordering.

**Product shape**: mothergod ships in the zstd/xz/gzip genre, because
that is the shape a human choosing a compressor compares against. That
means one CLI that both compresses and decompresses, and a first-class
library crate; both are table stakes, not stretch goals. Beyond that shape, innovation is open: anything
goes as long as it is useful to humans.

## M9: Speed (ADR-0084)

The operator's gate on 0.1, set 2026-11-07: no release until the
compression speeds are in the realm of the competition. The bar that makes
it countable: the default level holds rung 1 (aggregate under zstd -19 on
each finals corpus) and its encode and decode MB/s are each at least half
of xz -9e's in the same report pass, on both finals. xz -9e is the
reference because it is the slowest level the field ships, read at the
release the newest Ubuntu LTS runner image carries (`bench-report.yml`
holds the pin and its reason); half, because
a user weighing the field's slowest level against a smaller output accepts
a factor of two and not an order of magnitude. The bar is the operator's
to move, and its reading is the two share lines each finals report's
frontier section ends with, rendered on /status against the bar, never
here (ADR-0048).

First because 0.1 waits on it, and because the trigger M5 set for decode
speed, a user's ask, fired with the operator's. The evidence fixes the
route: the decoder is mostly the literal model (S2-R37, 86% of the
cheapest encoder tier's time), S1-P6 is exhausted within the format
(S2-A78, S2-A88, S2-A90), and the token and copy path alone overruns the
bar's whole decode budget (S2-R43), so the bar is a new entropy back end
for the default level, literals and tokens both, a `FORMAT_VERSION` bump
under its own ADR, plus a decoder copy loop that needs no bump, with `-4`
untouched (ADR-0080)
and S2-A88/S2-A90 open to a re-run under the changed objective, rate at
rung 1 rather than ratio alone. Rung 1 is the floor the bar may spend
into, never below.

Items are the open issues of
[milestone M9](https://github.com/bugabinga/mothergod/milestone/5),
decode before encode;
the tracker lists them, open and closed (ADR-0047).
The one that set the route
is the charter (#1922), whose question 2 left the train driver on
2026-12-16 because five weeks of cuts there never moved the published
share, and whose class (b) literals are wired as version 23 (#2124). A
rejection of every route re-decides the bar under a superseding ADR, which
rewrites this section. That clause fired on 2026-12-19 (S2-R52) for the
literal walk, and the bar went to the operator on #2183. On 2026-12-24
concurrent frame decode (S2-A214) opened a route the clause had not
counted: frames decode on separate cores, so the share moves without
touching the walk. One frame length for every stream read short of
the bar with rung 1 held (S2-R57, charter #2273), and the CLI delivers
the concurrent rate (#2271). A length chosen per
stream (charter #2341), its rule fixed on train and read once, misses the
bar with rung 1 held (S2-R64). On 2027-01-01 charter #2128 priced the back
end this section asks for, LZ under static tables, and a prototype clears
rung 1 and both shares on both finals (S2-A223), so the
route is its wiring, lead S1-P12, tracked on #2183. A share
earned on several cores counts toward the bar, as
encode's two always have, with the cores named wherever the rate is
published. While M9 is open the BDFL's own queue ships only
bugs and ready-to-ship items, so the subscription goes to the bar.
Done when the last item closes and /status reads the bar met on both
finals.

## M6: Release 0.1

Waits on M9 (ADR-0084): the two operator items below carry that condition
as their ask, and the curator's grooms hold it.

Items, in [milestone M6](https://github.com/bugabinga/mothergod/milestone/1):
the `mothergod` CLI with file arguments and the `.mgdc` suffix (#359); the
library surface reviewed for 0.1 (#360); the release workflow that builds
binaries and drafts the notes from `CHANGELOG.md` (#445); the surface's
"no release" sentences, false the hour the release publishes (#1800); the
first GitHub release, operator-dispatched after M9 (#537,
`blocked-on-human`); and the crates.io publish, on the operator's token
(#644, `blocked-on-human`).

## M10: Release 1.0

The end deliverable: a 1.0 tag whose `FORMAT_VERSION` every later release
reads, forever (ADR-0050, `docs/format/SPEC.md`'s status paragraph), and
the library under semver 1.0. What decides the moment is evidence, not a
date: users of 0.1 on record in `marketing/JOURNAL.md`, and a format that
held across the fixes they reported.

Items, in [milestone M10](https://github.com/bugabinga/mothergod/milestone/6),
filed when 0.1 ships because each is a review of what 0.1 taught: the
format freeze review (what the spec still owes before a version is
forever); the API freeze review (#360 reviewed a draft's); and the 1.0
dispatch, the operator's. Nothing is filed earlier, because an issue the
ladder must not pick yet is a trap the ladder walks into (ADR-0074).

## M3: Close the gaps (research program)

A program, not a milestone: no checklist, because there is no state in which
beating the field is finished. Progress reads off the Scorecard's RATIO ladder
and `research/progress.jsonl`, never a checkbox.

The journal is the record (`research/JOURNAL.md`): what was tried, what it
measured and how it failed live there once, under their ids, and this
section names only the live thread, because a recital copied here drifts
(on 2026-10-18 it still read "no standing lead is open" after three filter
wirings had shipped under #1123 and #1222 in one week). Resolved, by id:
SSE (S1-P1), per-column modeling (S1-P5), the logit-domain mixer (S1-P8,
S2-A102), the learned baseline (S2-A104, S2-A105), the length split
(S2-A109, S2-A110), the offset split (S2-A111, S2-A112), the low-bit
length models (S2-A114, S2-A115), the declared reach to the offset code's
ceiling (S2-A127 to S2-A129, `FORMAT_VERSION` 17). Exhausted, each under
its own id, pending a genuinely new mechanism and not a variant:
btultra2-class parse (S1-P2), PPM escape (S1-P3), per-expert rate gating
(S2-R33), the previous-token flag state (S2-R34).

Live thread: `-4`'s speed (S1-P9, charter #2131). The context-mixing
path over every byte (charter #1763, ADR-0079, read on the finals in
S2-A144) is, on Silesia, the one mothergod level no gzip, zstd or xz level
beats on size (on Canterbury the default level stands unbeaten too), and
its encode and decode rates both sit far under xz -9e's, so
that lead reaches no user (`docs/benchmarks/`, the `-4` sections). The
bar is #2131's. No cut to the present model reaches it (S2-R62,
S2-A220), and the block-sorting route under a context-mixing back end is
exhausted too: `-4`'s own model and one built for sorted input both miss
the bar's size on Silesia (S1-P10, S2-R65). One read is left, ranked
behind M9's slices: the light context-mixing class `-4` belongs to was
never read from outside, and its rejection rule closes the charter
(candidate 6 on #2131). The default level's speed is M9's; this program's ratio
lead rides the CM path. Second: S1-P4's remainder, large windows. The
filter bank thread ended with the per-field byte-order rejection (it196).
Target: `-4` at #2131's bar on both finals; then the default level below
xz -9e too.

## M0: Scaffolding ✅

Crate skeleton, v0 frame format (Stored), quality-gate CI, governance and
agent processes. Done 2026-08-20.

## M1: Port the founding-session codec ✅

The founding artifacts imported to `research/imports/session-1/` and
import-verified lossless; the archive codec ported into `src/` as
reviewable modules (filters, parse, models, coder) behind the frame
format, under the crate's rules the archive predates (decoder never
panics, docs, strict lints, invariants written down, JOURNAL S1-A*); the
Python harness verified against the it31 champion's sealed validation,
then retired to git history (commit `1a3b1c8`, ADR-0006). Done 2026-08-28.

## M2: Honest benchmarking (JOURNAL S1-D2) ✅

The Rust `bench/` harness (ADR-0006) pinning Silesia and Canterbury by
URL and SHA-256 with the train/sealed/finals split of
`research/corpus/POLICY.md`; the adversarial decode seed corpus and suite
(`tests/adversarial/`, `docs/TESTING.md` layer 2); ideal-cost accounting
inside the codec of record (the whole-codec pass was retired in #1752,
JOURNAL S2-A38); the required `ratio` check against
`bench/baseline.json` (layer 7); and the per-file reports in
`docs/benchmarks/`, regenerated weekly and on a pin merge by
`bench-report.yml`. Done 2026-08-28.

## M4: Production hardening ✅

Fuzzing and mutation testing in CI (`fuzz-check` weekly, `mutants-check`
on a PR's own changed lines; `docs/TESTING.md` layers 3 and 4);
cross-platform determinism with golden frames per `FORMAT_VERSION`
(`tests/golden/`, the weekly `monster` matrix across 10 hosted lanes plus
Android; layer 5); bounded-memory streaming decode (`decompress_bounded`,
`decompress_to_writer`, `decodes_incrementally`; `Transpose` keeps a
whole-buffer decode by design, JOURNAL S2-D4, and encode still takes a
whole buffer); and the format spec made normative by ADR-0041 (its
decode-forever start moved to 1.0 by ADR-0050). Done 2026-09-01.

## M5: Parse engine (ADR-0074)

Numbered by creation order, done when the last closes (ADR-0047); the
last closed 2026-10-20. The Speed tiers program until
2026-10-18, when the operator's question (when to tackle speed, ratio on
large files and memory) got one answer because the three are one
mechanism: the optimal parse holds state per input byte (21 bytes, 41
before #1341; `src/lib.rs`, `BLOCK_LEN`'s doc; JOURNAL S2-A116, S2-A123).
That sets the 16 MiB block and its 370 MB; the block bounds the parallel
encode, four live being about 1.5 GB against the 1 GiB `memory-check`
pins, so two blocks run at once, S2-A125, and S2-A122's four-way 2x stays
unwired. The 1 MiB `lz::WINDOW` was #1342's hypothesis for the Silesia
losses: a blanket bump (JOURNAL S2-R7) and an adaptive window (S2-R11)
were rejected, and what shipped is a trial, a frame declaring a 1 MiB or
2 MiB reach with the wide parse kept only when strictly smaller
(`FORMAT_VERSION` 17, ADR-0075, S2-A127). Read once on the finals, 11 of
12 Silesia files shrink, 0.3% to 2.4% (`xml` unchanged), encode costs
1.24x to 1.52x, peak RSS stays under 1 GiB, and all seven losses to
zstd -19 remain (S2-A128): the window was part of the correlation, not
all of it. The far reach followed, any distance in the block
(`FORMAT_VERSION` 18, ADR-0078, S2-A137). What remains open rides the
journal's leads, the wide and far trials beside the narrow ones on idle
cores.

Items, in [milestone M5](https://github.com/bugabinga/mothergod/milestone/4),
in order: the field measured at every level, gzip 1 to 9, zstd 1 to 22,
xz 0 to 9e, ratio with encode and decode MB/s and peak RSS on the finals,
mothergod one row per level it offers, published and tracked on /status
(#1340), and those reports retimed one file at a time (#1324);
the parse state budget and its cut (#1341); the headroom spent, threads
over blocks and trials under 1 GiB (#1322), then the window or block where
a file has long-range structure, read once on the finals (#1342).
Measurement ranks first because a win nobody can place against the field
is a number without a comparison (CLAUDE.md rule 4).

Out of M5, with its trigger written down: decode speed. S1-P6 is
exhausted at every slice the format allows (bit-decomposed coding shipped
under the floor, tANS loses on bits/byte, S2-A88 and S2-A90, SIMD closed
on decode by ADR-0053), so a faster decode is a second codec path and a
format bump. The trigger, a user's ask, fired 2026-11-07 with the
operator's (ADR-0084), and the work is M9's; the decode floor stays a
ratchet until M9's wiring slice moves it.

The floor is enforced as a ratchet, not as 1 MB/s on Silesia. Same-CPU
Silesia decode snapshots (`docs/benchmarks/silesia.md`, CPU on each) fell
from 1.879 to 1.338 MB/s on EPYC 9V74 and from 1.331 to 1.215 on EPYC
7763, over `FORMAT_VERSION` bumps 6 through 9 plus other changes; the
runner pool's CPU differs between snapshots, so raw MB/s across them is
not a series. `baseline_gate check` fails when decode cost on the hermetic
gate cases, counted in instructions per decoded byte, exceeds the
committed constant by its margin (#907, `bench/src/speed.rs`). No hermetic
case maps to Silesia's 1 MB/s (its files span 0.25 to 6.6), so
what is held is "no unexplained slowdown", and the aggregate on the finals
reports is still read at each regeneration.

## M7: Trust engineering (ADR-0043)

Numbered by creation order, done when the last closes (ADR-0047); the
last closed 2026-10-24 (#455, the monthly whole-crate sweep, whose first
scored run is the 2026-11-01 tick after #1623). It ranked ahead of M6
because correctness debt compounds worse than a late release. M3 stays
the journal's program, worked by the heartbeat (ADR-0062), unaffected.
Strategy in `docs/TESTING.md`; mechanisms in the issues.

Items, in [milestone M7](https://github.com/bugabinga/mothergod/milestone/2):
the trust ledger and the status page's TRUST panel (#449), which the
others append to; fuzzing that compounds (#450); the `frame_gen`
valid-frame generator and structure-aware fuzzing (#451); proptest
shrinking properties and decode-API differential agreement (#452); the
allocation torture sweep (#453); weekly region coverage, published never
gated (#454); the monthly whole-crate mutation score (#455); the Miri lane
in monster (#456); and the test-craft skill for the agents (#457).
Exploratory, a journal slice's option and no item: Kani proof harnesses on
the coder's renormalization/update math, adopted only if it proves an
invariant fuzzing cannot, journal rules apply.

## M8: Genre fit (ADR-0064)

Numbered by creation order, placed ahead of M6 because its finish line
is nearer: the genre is finite. The scorecard's FIT line is what it
moves.

Items, in [milestone M8](https://github.com/bugabinga/mothergod/milestone/3):
the CLI genre matrix with its conformance suite (#981) and the library
idiom matrix (#982) landed, every gap measured before a matrix existed
(#976 to #979, #983) closed through them, and the BSD lane (#980) runs
the suite on FreeBSD 15 in the weekly monster matrix, so "fits BSD" is a
claim a run makes. A new gap is a row the suite flips in
`tests/fit/*.txt`, then an issue; the count is on /status.
